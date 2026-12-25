use crate::store::{random_hex, StoreError};
use serde::Serialize;
use std::collections::{HashMap, VecDeque};

const MAX_SESSIONS: usize = 32;
const MAX_EVENTS: usize = 200;
const EXCERPT_BYTES: usize = 512;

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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_excerpt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub response_excerpt_truncated: Option<bool>,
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
    #[allow(clippy::too_many_arguments)]
    pub fn record(
        &mut self,
        session: &str,
        method: &str,
        path: &str,
        status: u16,
        content_type: &str,
        request_bytes: usize,
        response: &str,
        duration_ms: u128,
    ) {
        self.next += 1;
        let mut end = response.len().min(EXCERPT_BYTES);
        while !response.is_char_boundary(end) {
            end -= 1;
        }
        let excerpt = response[..end].to_owned();
        let event = Event {
            cursor: self.next,
            timestamp_ms: (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000)
                as i64,
            duration_ms,
            method: method.to_owned(),
            path: path.chars().take(200).collect(),
            status,
            content_type: content_type.chars().take(100).collect(),
            request_bytes,
            response_bytes: response.len(),
            response_excerpt_truncated: Some(response.len() > end),
            response_excerpt: Some(excerpt),
        };
        if let Some(events) = self.sessions.get_mut(session) {
            events.push_back(event);
            if events.len() > MAX_EVENTS {
                events.pop_front();
            }
        }
    }
    pub fn events(
        &self,
        session: Option<&str>,
        cursor: u64,
        before: Option<u64>,
        limit: usize,
        method: Option<&str>,
        status: Option<u16>,
        include_body: bool,
    ) -> Vec<Event> {
        let Some(events) = session.and_then(|s| self.sessions.get(s)) else {
            return Vec::new();
        };
        let mut result: Vec<Event> = events
            .iter()
            .filter(|e| {
                e.cursor > cursor
                    && before.is_none_or(|b| e.cursor < b)
                    && method.is_none_or(|m| e.method == m)
                    && status.is_none_or(|s| e.status == s)
            })
            .cloned()
            .collect();
        // A first request returns the most recent window; cursor requests walk forward.
        if result.len() > limit {
            if cursor == 0 || before.is_some() {
                result.drain(..result.len() - limit);
            } else {
                result.truncate(limit);
            }
        }
        if !include_body {
            for event in &mut result {
                event.response_excerpt = None;
                event.response_excerpt_truncated = None;
            }
        }
        result
    }
}
