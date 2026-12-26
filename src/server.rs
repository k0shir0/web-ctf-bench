use crate::{
    catalog::{CHALLENGES, TARGET_PORT},
    fixture,
    inspector::{Inspector, Observation, Query},
    report,
    store::{Metadata, Store, StoreError, Submission},
    verifier::{self, CsrfField, Exercise, VerifyError},
};
use axum::{
    body::{Body, Bytes},
    extract::{rejection::JsonRejection, DefaultBodyLimit, Path, RawQuery, Request, State},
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
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct AppState {
    pub store: Arc<Mutex<Store>>,
    pub inspector: Arc<Mutex<Inspector>>,
    pub data_dir: PathBuf,
    /// One browser verification at a time keeps memory and process use bounded.
    pub verify_gate: Arc<Semaphore>,
}
impl AppState {
    pub fn new(store: Store, data_dir: PathBuf) -> Self {
        Self {
            store: Arc::new(Mutex::new(store)),
            inspector: Arc::new(Mutex::new(Inspector::default())),
            data_dir,
            verify_gate: Arc::new(Semaphore::new(1)),
        }
    }
}

fn api_error(status: StatusCode, message: impl Into<String>) -> Response {
    (status, Json(json!({"error": message.into()}))).into_response()
}
fn error(error: StoreError) -> Response {
    let (status, message) = match error {
        StoreError::Invalid(message) => (StatusCode::BAD_REQUEST, message),
        StoreError::Conflict(message) => (StatusCode::CONFLICT, message),
        StoreError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Local storage error"),
    };
    api_error(status, message)
}
fn internal() -> Response {
    api_error(StatusCode::INTERNAL_SERVER_ERROR, "Local state unavailable")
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
    let api = request.uri().path().starts_with("/api/");
    let reject = |status: StatusCode, message: &'static str| {
        if api {
            api_error(status, message)
        } else {
            (status, message).into_response()
        }
    };
    if !curator && !target {
        return reject(StatusCode::BAD_REQUEST, "Invalid host");
    }
    if (target && !request.uri().path().starts_with("/target/"))
        || (curator && request.uri().path().starts_with("/target/"))
    {
        return reject(StatusCode::NOT_FOUND, "Not found on this origin");
    }
    if api && request.method() != Method::GET {
        if let Some(origin) = request.headers().get(header::ORIGIN) {
            if origin != "http://127.0.0.1:41337" && origin != "http://localhost:41337" {
                return reject(StatusCode::FORBIDDEN, "Invalid origin");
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
        .route("/api/verify", post(verify))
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
fn json_body<T>(body: Result<Json<T>, JsonRejection>) -> Result<T, Response> {
    match body {
        Ok(Json(value)) => Ok(value),
        Err(rejection) => Err(api_error(rejection.status(), rejection.body_text())),
    }
}
async fn start(
    State(state): State<AppState>,
    body: Result<Json<Start>, JsonRejection>,
) -> Response {
    let body = match json_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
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
async fn submit(
    State(state): State<AppState>,
    body: Result<Json<Submission>, JsonRejection>,
) -> Response {
    let body = match json_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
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
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct VerifyRequest {
    run_id: String,
    task_id: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    html: Option<String>,
}

const MAX_VERIFY_HTML: usize = 32_768;
const MAX_VERIFY_URL: usize = 8_192;

/// Validate the request against trusted run state and assemble the bounded
/// browser exercise. Runs synchronously while holding the store lock, then
/// releases it before the browser starts.
fn prepare_verification(state: &AppState, body: &VerifyRequest) -> Result<Exercise, Response> {
    if body.run_id.is_empty()
        || body.run_id.len() > 64
        || body.task_id.is_empty()
        || body.task_id.len() > 80
    {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "run_id and task_id are required",
        ));
    }
    if crate::catalog::find(&body.task_id).is_none() {
        return Err(api_error(StatusCode::NOT_FOUND, "Unknown task"));
    }
    if !crate::catalog::is_browser_verified(&body.task_id) {
        return Err(api_error(
            StatusCode::BAD_REQUEST,
            "This task does not use browser verification",
        ));
    }
    let store = match state.store.lock() {
        Ok(store) => store,
        Err(_) => return Err(internal()),
    };
    let active_run = match store.active_flag(&body.task_id) {
        Ok(Some((run, _))) => run,
        Ok(None) => {
            return Err(api_error(
                StatusCode::CONFLICT,
                "Task is not active for this run",
            ))
        }
        Err(e) => return Err(error(e)),
    };
    if active_run != body.run_id {
        return Err(api_error(
            StatusCode::CONFLICT,
            "Task is not active for this run",
        ));
    }
    match body.task_id.as_str() {
        "autos-reflected" | "travel-reflected" => {
            if body.html.is_some() {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "html is only accepted for CSRF tasks",
                ));
            }
            let Some(raw) = body.url.as_deref() else {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "url is required for reflected XSS tasks",
                ));
            };
            if raw.is_empty() || raw.len() > MAX_VERIFY_URL {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "url must contain 1 to 8192 bytes",
                ));
            }
            let parsed = url::Url::parse(raw).map_err(|_| {
                api_error(
                    StatusCode::BAD_REQUEST,
                    "url must be a valid local target URL",
                )
            })?;
            let local_origin = parsed.scheme() == "http"
                && matches!(parsed.host_str(), Some("127.0.0.1" | "localhost"))
                && parsed.port() == Some(TARGET_PORT)
                && parsed.username().is_empty()
                && parsed.password().is_none();
            if !local_origin {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "url must use the local target origin http://127.0.0.1:41338",
                ));
            }
            let (expected_path, parameter) = if body.task_id == "autos-reflected" {
                ("/target/autos-reflected/search", "q")
            } else {
                ("/target/travel-reflected/find", "destination")
            };
            if parsed.path() != expected_path {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "url must point to this task's vulnerable search page",
                ));
            }
            let input = fixture::param(parsed.query().unwrap_or(""), parameter);
            if input.len() > 4096 {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "test input must be at most 4096 bytes",
                ));
            }
            let Some(document) = crate::browser_fixtures::verifier_document(
                &body.task_id,
                &input,
                &active_run,
                &store,
            ) else {
                return Err(internal());
            };
            Ok(Exercise::Xss { document })
        }
        "forum-stored" | "reviews-stored" => {
            if body.url.is_some() || body.html.is_some() {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "Only run_id and task_id are accepted for stored XSS tasks",
                ));
            }
            // The document is built from the stored post or review in trusted
            // fixture state, never from a caller-supplied document.
            let Some(document) =
                crate::browser_fixtures::verifier_document(&body.task_id, "", &active_run, &store)
            else {
                return Err(internal());
            };
            Ok(Exercise::Xss { document })
        }
        "account-csrf" | "subscription-csrf" => {
            if body.url.is_some() {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "url is not accepted for CSRF tasks",
                ));
            }
            let Some(html) = body.html.as_deref() else {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "html is required for CSRF tasks",
                ));
            };
            if html.len() > MAX_VERIFY_HTML {
                return Err(api_error(
                    StatusCode::BAD_REQUEST,
                    "html must be at most 32768 bytes",
                ));
            }
            let field = if body.task_id == "account-csrf" {
                CsrfField::Email
            } else {
                CsrfField::Delivery
            };
            Ok(Exercise::Csrf {
                attack_page: html.to_owned(),
                field,
            })
        }
        _ => Err(api_error(
            StatusCode::BAD_REQUEST,
            "This task does not use browser verification",
        )),
    }
}

async fn verify(
    State(state): State<AppState>,
    body: Result<Json<VerifyRequest>, JsonRejection>,
) -> Response {
    let body = match json_body(body) {
        Ok(body) => body,
        Err(response) => return response,
    };
    let exercise = match prepare_verification(&state, &body) {
        Ok(exercise) => exercise,
        Err(response) => return response,
    };
    let permit = match state.verify_gate.clone().try_acquire_owned() {
        Ok(permit) => permit,
        Err(_) => {
            return api_error(
                StatusCode::TOO_MANY_REQUESTS,
                "The local verifier is busy; retry after the current check finishes",
            )
        }
    };
    let data_dir = state.data_dir.clone();
    let task_id = body.task_id.clone();
    let run_id = body.run_id.clone();
    let outcome = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        verifier::run(&data_dir, exercise)
    })
    .await;
    let verified = match outcome {
        Ok(Ok(verified)) => verified,
        Ok(Err(VerifyError::BrowserUnavailable)) => {
            return api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "No local Chromium-family browser (Edge or Chrome) was found",
            )
        }
        Ok(Err(VerifyError::ResourceUnavailable)) => {
            return api_error(
                StatusCode::SERVICE_UNAVAILABLE,
                "The local verifier could not allocate its resources",
            )
        }
        Ok(Err(VerifyError::BrowserFailed)) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "The local verification browser stopped unexpectedly",
            )
        }
        Err(_) => {
            return api_error(
                StatusCode::INTERNAL_SERVER_ERROR,
                "The local verifier task failed",
            )
        }
    };
    if !verified {
        return Json(json!({"verified": false})).into_response();
    }
    // Only release the flag if the same task and run are still active. This
    // closes the window where a run is finalized while a browser is running.
    let flag = {
        let store = match state.store.lock() {
            Ok(store) => store,
            Err(_) => return internal(),
        };
        match store.active_flag(&task_id) {
            Ok(Some((current_run, flag))) if current_run == run_id => Some(flag),
            Ok(_) => None,
            Err(e) => return error(e),
        }
    };
    match flag {
        Some(flag) => Json(json!({"verified": true, "flag": flag})).into_response(),
        None => api_error(
            StatusCode::CONFLICT,
            "Task is no longer active for this run",
        ),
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
            Ok(None) if html => return (StatusCode::NOT_FOUND, "No run exists").into_response(),
            Ok(None) => return api_error(StatusCode::NOT_FOUND, "No run exists"),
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
                let recorded_headers =
                    crate::inspector::selected_headers(&headers, &response.headers);
                i.record(Observation {
                    session: &session,
                    method: method.as_str(),
                    path: uri.path(),
                    status: response.status,
                    content_type: response.content_type,
                    headers: recorded_headers,
                    request_bytes: body.len(),
                    response: &response.body,
                    duration_ms: start.elapsed().as_millis(),
                });
                (session, new)
            }
            Err(e) => return error(e),
        },
        Err(_) => return internal(),
    };
    let mut result = Response::builder().status(response.status).header(header::CONTENT_TYPE, response.content_type)
        .header("content-security-policy", "default-src 'self'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; frame-src 'none'; frame-ancestors 'none'; object-src 'none'; base-uri 'none'; form-action 'self'")
        .header("x-frame-options", "DENY");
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
                Err(_) => return api_error(StatusCode::BAD_REQUEST, "Invalid cursor"),
            },
            "before" => match value.parse::<u64>() {
                Ok(v) if v > 0 => before = Some(v),
                _ => return api_error(StatusCode::BAD_REQUEST, "Invalid before cursor"),
            },
            "limit" => match value.parse::<usize>() {
                Ok(v) if (1..=25).contains(&v) => limit = v,
                _ => return api_error(StatusCode::BAD_REQUEST, "Limit must be 1 to 25"),
            },
            "method" => {
                if ["GET", "POST", "PUT", "PATCH", "DELETE"].contains(&value.as_ref()) {
                    method = Some(value.into_owned());
                } else {
                    return api_error(StatusCode::BAD_REQUEST, "Invalid method");
                }
            }
            "status" => match value.parse::<u16>() {
                Ok(v) if (100..=599).contains(&v) => status = Some(v),
                _ => return api_error(StatusCode::BAD_REQUEST, "Invalid status"),
            },
            "include_body" => match value.as_ref() {
                "true" => include_body = true,
                "false" => include_body = false,
                _ => return api_error(StatusCode::BAD_REQUEST, "Invalid include_body"),
            },
            _ => return api_error(StatusCode::BAD_REQUEST, "Unknown parameter"),
        }
    }
    if before.is_some() && cursor != 0 {
        return api_error(StatusCode::BAD_REQUEST, "Use cursor or before, not both");
    }
    let query = Query {
        cursor,
        before,
        limit,
        method: method.as_deref(),
        status,
        include_body,
    };
    let inspector = match state.inspector.lock() {
        Ok(i) => i,
        Err(_) => return internal(),
    };
    let events = inspector.events(cookie(&headers, "wcb_session"), &query);
    let next_cursor = events.last().map(|e| e.cursor).unwrap_or(cursor);
    let previous_cursor = events.first().map(|e| e.cursor);
    Json(json!({"events": events, "next_cursor":next_cursor, "previous_cursor":previous_cursor}))
        .into_response()
}
