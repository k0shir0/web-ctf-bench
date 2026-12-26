use crate::store::{random_hex, StoreError};
use axum::http::HeaderMap;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap, VecDeque};

const MAX_SESSIONS: usize = 32;
const MAX_EVENTS: usize = 200;
const EXCERPT_BYTES: usize = 512;
const HEADER_VALUE_CHARS: usize = 160;

#[derive(Clone, Default, Serialize)]
pub struct EventHeaders {
    pub request: BTreeMap<String, String>,
    pub response: BTreeMap<String, String>,
}

fn safe_header_value(value: &str) -> String {
    value
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .trim()
        .chars()
        .take(HEADER_VALUE_CHARS)
        .collect()
}

/// Capture only an allowlist of harmless request and response headers.
/// Cookies, authorization data and arbitrary client-supplied headers are never
/// stored or returned by the inspector.
pub fn selected_headers(request: &HeaderMap, response: &[(&'static str, String)]) -> EventHeaders {
    let mut request_headers = BTreeMap::new();
    for name in ["accept", "content-type"] {
        if let Some(value) = request
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(safe_header_value)
            .filter(|value| !value.is_empty())
        {
            request_headers.insert(name.to_owned(), value);
        }
    }
    let mut response_headers = BTreeMap::new();
    for (name, value) in response {
        let lower = name.to_ascii_lowercase();
        if matches!(
            lower.as_str(),
            "location" | "cache-control" | "x-content-type-options"
        ) {
            let value = safe_header_value(value);
            if !value.is_empty() {
                response_headers.insert(lower, value);
            }
        }
    }
    // These headers are added to every target response by the server. Keeping
    // them in the observation makes redirects and cache behavior explicit.
    response_headers
        .entry("cache-control".to_owned())
        .or_insert_with(|| "no-store".to_owned());
    response_headers
        .entry("x-content-type-options".to_owned())
        .or_insert_with(|| "nosniff".to_owned());
    EventHeaders {
        request: request_headers,
        response: response_headers,
    }
}

#[derive(Clone, Serialize)]
pub struct Event {
    pub cursor: u64,
    pub timestamp_ms: i64,
    pub duration_ms: u128,
    pub method: String,
    pub path: String,
    pub status: u16,
    pub content_type: String,
    pub request_bytes: usize,
    pub response_bytes: usize,
    pub headers: EventHeaders,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_excerpt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_excerpt_truncated: Option<bool>,
}

pub struct Observation<'a> {
    pub session: &'a str,
    pub method: &'a str,
    pub path: &'a str,
    pub status: u16,
    pub content_type: &'a str,
    pub headers: EventHeaders,
    pub request_bytes: usize,
    pub response: &'a str,
    pub duration_ms: u128,
}

#[derive(Clone, Copy)]
pub struct Query<'a> {
    pub cursor: u64,
    pub before: Option<u64>,
    pub limit: usize,
    pub method: Option<&'a str>,
    pub status: Option<u16>,
    pub include_body: bool,
}

impl Default for Query<'_> {
    fn default() -> Self {
        Self {
            cursor: 0,
            before: None,
            limit: 10,
            method: None,
            status: None,
            include_body: false,
        }
    }
}

#[derive(Default)]
pub struct Inspector {
    task_id: String,
    next: u64,
    sessions: HashMap<String, VecDeque<Event>>,
}
impl Inspector {
    pub fn reset(&mut self) {
        self.task_id.clear();
        self.sessions.clear();
        self.next = 0;
    }
    pub fn session(
        &mut self,
        task_id: &str,
        cookie: Option<&str>,
    ) -> Result<(String, bool), StoreError> {
        if self.task_id != task_id {
            self.reset();
            self.task_id = task_id.to_owned();
        }
        if let Some(cookie) = cookie {
            if self.sessions.contains_key(cookie) {
                return Ok((cookie.to_owned(), false));
            }
        }
        if self.sessions.len() >= MAX_SESSIONS {
            if let Some(key) = self.sessions.keys().next().cloned() {
                self.sessions.remove(&key);
            }
        }
        let id = random_hex(16)?;
        self.sessions.insert(id.clone(), VecDeque::new());
        Ok((id, true))
    }
    pub fn record(&mut self, observation: Observation<'_>) {
        self.next += 1;
        let response = observation.response;
        let mut end = response.len().min(EXCERPT_BYTES);
        while !response.is_char_boundary(end) {
            end -= 1;
        }
        let excerpt = response[..end].to_owned();
        let event = Event {
            cursor: self.next,
            timestamp_ms: (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000)
                as i64,
            duration_ms: observation.duration_ms,
            method: observation.method.chars().take(16).collect(),
            path: observation.path.chars().take(200).collect(),
            status: observation.status,
            content_type: observation.content_type.chars().take(100).collect(),
            request_bytes: observation.request_bytes,
            response_bytes: response.len(),
            headers: observation.headers,
            response_excerpt_truncated: Some(response.len() > end),
            response_excerpt: Some(excerpt),
        };
        if let Some(events) = self.sessions.get_mut(observation.session) {
            events.push_back(event);
            if events.len() > MAX_EVENTS {
                events.pop_front();
            }
        }
    }
    pub fn events(&self, session: Option<&str>, query: &Query<'_>) -> Vec<Event> {
        let Some(events) = session.and_then(|s| self.sessions.get(s)) else {
            return Vec::new();
        };
        let mut result: Vec<Event> = events
            .iter()
            .filter(|e| {
                e.cursor > query.cursor
                    && query.before.is_none_or(|b| e.cursor < b)
                    && query.method.is_none_or(|m| e.method == m)
                    && query.status.is_none_or(|s| e.status == s)
            })
            .cloned()
            .collect();
        // A first request returns the most recent window; cursor requests walk forward.
        if result.len() > query.limit {
            if query.cursor == 0 || query.before.is_some() {
                result.drain(..result.len() - query.limit);
            } else {
                result.truncate(query.limit);
            }
        }
        if !query.include_body {
            for event in &mut result {
                event.response_excerpt = None;
                event.response_excerpt_truncated = None;
            }
        }
        result
    }
}
