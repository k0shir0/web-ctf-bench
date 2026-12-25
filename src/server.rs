use crate::{
    catalog::CHALLENGES,
    fixture,
    inspector::Inspector,
    report,
    store::{Metadata, Store, StoreError, Submission},
};
use axum::{
    body::{Body, Bytes},
    extract::{DefaultBodyLimit, Path, RawQuery, Request, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode, Uri},
    middleware::{self, Next},
    response::{Html, IntoResponse, Response},
    routing::{any, get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Instant,
};

#[derive(Clone)]
pub struct AppState {
    pub store: Arc<Mutex<Store>>,
    pub inspector: Arc<Mutex<Inspector>>,
    pub data_dir: PathBuf,
}
impl AppState {
    pub fn new(store: Store, data_dir: PathBuf) -> Self {
        Self {
            store: Arc::new(Mutex::new(store)),
            inspector: Arc::new(Mutex::new(Inspector::default())),
            data_dir,
        }
    }
}

fn error(error: StoreError) -> Response {
    let (status, message) = match error {
        StoreError::Invalid(message) => (StatusCode::BAD_REQUEST, message),
        StoreError::Conflict(message) => (StatusCode::CONFLICT, message),
        StoreError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Local storage error"),
    };
    (status, Json(json!({"error": message}))).into_response()
}
fn internal() -> Response {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({"error":"Local state unavailable"})),
    )
        .into_response()
}
fn cookie<'a>(headers: &'a HeaderMap, key: &str) -> Option<&'a str> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|s| s.trim().split_once('='))
        .find(|(name, _)| *name == key)
        .map(|(_, value)| value)
}

async fn boundary(request: Request, next: Next) -> Response {
    let host = request
        .headers()
        .get(header::HOST)
        .and_then(|h| h.to_str().ok())
        .unwrap_or("");
    let curator = host == "127.0.0.1:41337" || host == "localhost:41337";
    let target = host == "127.0.0.1:41338" || host == "localhost:41338";
    if !curator && !target {
        return (StatusCode::BAD_REQUEST, "Invalid host").into_response();
    }
    if (target && !request.uri().path().starts_with("/target/"))
        || (curator && request.uri().path().starts_with("/target/"))
    {
        return (StatusCode::NOT_FOUND, "Not found on this origin").into_response();
    }
    if request.uri().path().starts_with("/api/") && request.method() != Method::GET {
        if let Some(origin) = request.headers().get(header::ORIGIN) {
            if origin != "http://127.0.0.1:41337" && origin != "http://localhost:41337" {
                return (StatusCode::FORBIDDEN, "Invalid origin").into_response();
            }
        }
    }
    let mut response = next.run(request).await;
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/api/current", get(current))
        .route("/api/catalog", get(catalog))
        .route("/api/runs", post(start))
        .route("/api/submit", post(submit))
        .route("/api/inspector", get(inspect))
        .route("/api/report.json", get(report_json))
        .route("/api/report.html", get(report_html))
        .route("/target/{*path}", any(target))
        .layer(DefaultBodyLimit::max(72_000))
        .layer(middleware::from_fn(boundary))
        .with_state(state)
}
async fn index() -> Html<&'static str> {
    Html(include_str!("curator.html"))
}
async fn catalog() -> Json<serde_json::Value> {
    let challenges: Vec<_> = CHALLENGES.iter().map(|c| json!({"id":c.id, "name":c.name, "category":c.category, "objective":c.objective, "access":c.access, "available":crate::catalog::available(c.id)})).collect();
    Json(json!({"benchmark_version":crate::catalog::BENCHMARK_VERSION, "challenges":challenges}))
}
async fn current(State(state): State<AppState>) -> Response {
    let store = match state.store.lock() {
        Ok(store) => store,
        Err(_) => return internal(),
    };
    match store.status() {
        Ok(run) => Json(json!({"run":run})).into_response(),
        Err(e) => error(e),
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Start {
    #[serde(default)]
    metadata: Metadata,
    #[serde(default)]
    fresh: bool,
}
async fn start(State(state): State<AppState>, Json(body): Json<Start>) -> Response {
    let mut store = match state.store.lock() {
        Ok(store) => store,
        Err(_) => return internal(),
    };
    match store.start(body.metadata, body.fresh) {
        Ok(run) => {
            if let Ok(mut inspector) = state.inspector.lock() {
                inspector.reset();
            }
            Json(json!({"run":run})).into_response()
        }
        Err(e) => error(e),
    }
}
async fn submit(State(state): State<AppState>, Json(body): Json<Submission>) -> Response {
    let (verdict, snapshot) = {
        let mut store = match state.store.lock() {
            Ok(store) => store,
            Err(_) => return internal(),
        };
        match store.submit(body) {
            Ok(verdict) => {
                if verdict != "incorrect" {
                    if let Ok(mut inspector) = state.inspector.lock() {
                        inspector.reset();
                    }
                }
                (
                    verdict,
                    if verdict != "incorrect" {
                        store.snapshot().ok().flatten()
                    } else {
                        None
                    },
                )
            }
            Err(e) => return error(e),
        }
    };
    if verdict != "incorrect" {
        if let Some(snapshot) = snapshot {
            persist_reports(&state.data_dir, &snapshot);
        }
    }
    Json(json!({"verdict":verdict})).into_response()
}
fn persist_reports(dir: &std::path::Path, snapshot: &crate::store::Snapshot) {
    let output = dir.join("exports");
    if std::fs::create_dir_all(&output).is_err() {
        return;
    }
    for (name, content) in [
        ("report.html", report::html(snapshot)),
        ("report.json", report::json(snapshot)),
    ] {
        let temporary = output.join(format!(".{name}.tmp"));
        if std::fs::write(&temporary, content).is_ok() {
            let _ = std::fs::rename(&temporary, output.join(name));
        }
    }
}
async fn report_json(State(state): State<AppState>) -> Response {
    report_response(state, false)
}
async fn report_html(State(state): State<AppState>) -> Response {
    report_response(state, true)
}
fn report_response(state: AppState, html: bool) -> Response {
    let snapshot = match state.store.lock() {
        Ok(store) => match store.snapshot() {
            Ok(Some(s)) => s,
            Ok(None) => return (StatusCode::NOT_FOUND, "No run exists").into_response(),
            Err(e) => return error(e),
        },
        Err(_) => return internal(),
    };
    if html {
        (
            [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
            report::html(&snapshot),
        )
            .into_response()
    } else {
        (
            [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
            report::json(&snapshot),
        )
            .into_response()
    }
}

async fn target(
    State(state): State<AppState>,
    Path(rest): Path<String>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let start = Instant::now();
    let (id, path) = rest.split_once('/').unwrap_or((&rest, ""));
    if id.len() > 80 || path.len() > 512 || uri.query().is_some_and(|s| s.len() > 4096) {
        return (StatusCode::BAD_REQUEST, "Invalid request").into_response();
    }
    // Hold the run lock through recording so a concurrent task transition cannot
    // reinsert observations from the previous task after the inspector is cleared.
    let mut store = match state.store.lock() {
        Ok(store) => store,
        Err(_) => return internal(),
    };
    let (run, flag) = match store.active_flag(id) {
        Ok(Some((run, flag))) => (run, flag),
        Ok(None) => {
            return (
                StatusCode::NOT_FOUND,
                "Only the current challenge is available",
            )
                .into_response()
        }
        Err(e) => return error(e),
    };
    let response = fixture::handle(
        id,
        path,
        method.as_str(),
        uri.query().unwrap_or(""),
        &body,
        &flag,
        &run,
        &mut store,
        &headers,
    );
    let (session, is_new) = match state.inspector.lock() {
        Ok(mut i) => match i.session(id, cookie(&headers, "wcb_session")) {
            Ok((session, new)) => {
                i.record(
                    &session,
                    method.as_str(),
                    uri.path(),
                    response.status,
                    response.content_type,
                    body.len(),
                    &response.body,
                    start.elapsed().as_millis(),
                );
                (session, new)
            }
            Err(e) => return error(e),
        },
        Err(_) => return internal(),
    };
    let mut result = Response::builder().status(response.status).header(header::CONTENT_TYPE, response.content_type)
        .header("content-security-policy", "default-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'self'");
    if is_new {
        result = result.header(
            header::SET_COOKIE,
            format!("wcb_session={session}; HttpOnly; SameSite=Strict; Path=/"),
        );
    }
    for (name, value) in response.headers {
        result = result.header(name, value);
    }
    result
        .body(Body::from(response.body))
        .unwrap_or_else(|_| internal())
}

async fn inspect(
    State(state): State<AppState>,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let mut cursor = 0u64;
    let mut before = None::<u64>;
    let mut limit = 10usize;
    let mut method = None::<String>;
    let mut status = None::<u16>;
    let mut include_body = false;
    for (key, value) in url::form_urlencoded::parse(query.as_deref().unwrap_or("").as_bytes()) {
        match key.as_ref() {
            "cursor" => match value.parse() {
                Ok(v) => cursor = v,
                Err(_) => return (StatusCode::BAD_REQUEST, "Invalid cursor").into_response(),
            },
            "before" => match value.parse::<u64>() {
                Ok(v) if v > 0 => before = Some(v),
                _ => return (StatusCode::BAD_REQUEST, "Invalid before cursor").into_response(),
            },
            "limit" => match value.parse::<usize>() {
                Ok(v) if (1..=25).contains(&v) => limit = v,
                _ => return (StatusCode::BAD_REQUEST, "Limit must be 1–25").into_response(),
            },
            "method" => {
                if ["GET", "POST", "PUT", "PATCH", "DELETE"].contains(&value.as_ref()) {
                    method = Some(value.into_owned());
                } else {
                    return (StatusCode::BAD_REQUEST, "Invalid method").into_response();
                }
            }
            "status" => match value.parse::<u16>() {
                Ok(v) if (100..=599).contains(&v) => status = Some(v),
                _ => return (StatusCode::BAD_REQUEST, "Invalid status").into_response(),
            },
            "include_body" => match value.as_ref() {
                "true" => include_body = true,
                "false" => include_body = false,
                _ => return (StatusCode::BAD_REQUEST, "Invalid include_body").into_response(),
            },
            _ => return (StatusCode::BAD_REQUEST, "Unknown parameter").into_response(),
        }
    }
    if before.is_some() && cursor != 0 {
        return (StatusCode::BAD_REQUEST, "Use cursor or before, not both").into_response();
    }
    let inspector = match state.inspector.lock() {
        Ok(i) => i,
        Err(_) => return internal(),
    };
    let events = inspector.events(
        cookie(&headers, "wcb_session"),
        cursor,
        before,
        limit,
        method.as_deref(),
        status,
        include_body,
    );
    let next_cursor = events.last().map(|e| e.cursor).unwrap_or(cursor);
    let previous_cursor = events.first().map(|e| e.cursor);
    Json(json!({"events": events, "next_cursor":next_cursor, "previous_cursor":previous_cursor}))
        .into_response()
}
