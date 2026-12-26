use axum::http::{HeaderMap, HeaderValue};
use web_ctf_bench::inspector::{selected_headers, EventHeaders, Inspector, Observation, Query};

fn observation<'a>(
    session: &'a str,
    method: &'a str,
    path: &'a str,
    status: u16,
    response: &'a str,
) -> Observation<'a> {
    Observation {
        session,
        method,
        path,
        status,
        content_type: "text/plain",
        headers: EventHeaders::default(),
        request_bytes: 3,
        response,
        duration_ms: 1,
    }
}

#[test]
fn bounded_scoped_pagination_filters_and_excerpts() {
    let mut inspector = Inspector::default();
    assert!(inspector.events(None, &Query::default()).is_empty());
    let (first, new) = inspector.session("one", None).unwrap();
    assert!(new);
    let (second, new) = inspector.session("one", None).unwrap();
    assert!(new);
    assert_ne!(first, second);
    let (again, new) = inspector.session("one", Some(&first)).unwrap();
    assert!(!new);
    assert_eq!(again, first);
    for n in 0..230 {
        let text = if n == 229 {
            "é".repeat(400)
        } else {
            format!("response-{n}")
        };
        inspector.record(observation(
            &first,
            if n % 2 == 0 { "GET" } else { "POST" },
            "/target/one/",
            if n % 2 == 0 { 200 } else { 404 },
            &text,
        ));
    }
    assert!(inspector
        .events(
            Some(&second),
            &Query {
                include_body: true,
                ..Query::default()
            }
        )
        .is_empty());
    let recent = inspector.events(Some(&first), &Query::default());
    assert_eq!(recent.len(), 10);
    assert_eq!(recent[0].cursor, 221);
    assert!(recent[0].response_excerpt.is_none());
    let previous = inspector.events(
        Some(&first),
        &Query {
            before: Some(recent[0].cursor),
            ..Query::default()
        },
    );
    assert_eq!(previous[0].cursor, 211);
    let since = inspector.events(
        Some(&first),
        &Query {
            cursor: 215,
            limit: 3,
            method: Some("GET"),
            status: Some(200),
            ..Query::default()
        },
    );
    assert_eq!(since.len(), 3);
    assert!(since.iter().all(|e| e.method == "GET" && e.status == 200));
    let last = inspector.events(
        Some(&first),
        &Query {
            cursor: 229,
            include_body: true,
            ..Query::default()
        },
    );
    assert!(last[0].response_excerpt.as_ref().unwrap().len() <= 512);
    assert_eq!(last[0].response_excerpt_truncated, Some(true));
    let retained = inspector.events(
        Some(&first),
        &Query {
            cursor: 1,
            limit: 200,
            ..Query::default()
        },
    );
    assert_eq!(retained.len(), 200);
    assert_eq!(retained[0].cursor, 31);
    // Switching task partitions and discards the previous task's log.
    let (_, new) = inspector.session("two", Some(&first)).unwrap();
    assert!(new);
    assert!(inspector
        .events(
            Some(&first),
            &Query {
                include_body: true,
                ..Query::default()
            }
        )
        .is_empty());
    assert!(inspector
        .events(Some(&second), &Query::default())
        .is_empty());
}

#[test]
fn selected_headers_only_expose_allowlisted_values() {
    let mut request = HeaderMap::new();
    request.insert("accept", HeaderValue::from_static("text/html"));
    request.insert("content-type", HeaderValue::from_static("application/json"));
    request.insert(
        "cookie",
        HeaderValue::from_static("wcb_session=secret-cookie"),
    );
    request.insert(
        "authorization",
        HeaderValue::from_static("Bearer secret-token"),
    );
    request.insert("x-custom", HeaderValue::from_static("hidden-value"));
    let response = vec![
        ("location", "/target/forum-stored/".to_owned()),
        ("set-cookie", "fixture_session=secret-session".to_owned()),
        ("authorization", "Bearer hidden".to_owned()),
        ("cache-control", "no-store".to_owned()),
        ("x-content-type-options", "nosniff".to_owned()),
    ];
    let headers = selected_headers(&request, &response);
    assert_eq!(headers.request.len(), 2);
    assert_eq!(
        headers.request.get("accept").map(String::as_str),
        Some("text/html")
    );
    assert_eq!(
        headers.request.get("content-type").map(String::as_str),
        Some("application/json")
    );
    assert_eq!(
        headers.response.get("location").map(String::as_str),
        Some("/target/forum-stored/")
    );
    assert_eq!(
        headers.response.get("cache-control").map(String::as_str),
        Some("no-store")
    );
    assert_eq!(
        headers
            .response
            .get("x-content-type-options")
            .map(String::as_str),
        Some("nosniff")
    );
    assert_eq!(headers.response.len(), 3);
    let json = serde_json::to_string(&headers).unwrap();
    for secret in [
        "secret-cookie",
        "secret-token",
        "secret-session",
        "hidden-value",
        "authorization",
        "set-cookie",
        "cookie",
    ] {
        assert!(!json.contains(secret), "inspector headers leaked {secret}");
    }
}

#[test]
fn header_values_are_sanitized_and_bounded() {
    let mut request = HeaderMap::new();
    request.insert(
        "accept",
        HeaderValue::from_str(&format!("text/html\t{}", "a".repeat(400))).unwrap(),
    );
    let response = vec![("location", format!("bad\r\nvalue{}", "b".repeat(400)))];
    let headers = selected_headers(&request, &response);
    let accept = headers.request.get("accept").unwrap();
    let location = headers.response.get("location").unwrap();
    assert!(!accept.contains('\t'));
    assert!(!location.contains('\r'));
    assert!(!location.contains('\n'));
    assert!(accept.chars().count() <= 160);
    assert!(location.chars().count() <= 160);
    assert!(accept.starts_with("text/html a"));
    assert!(location.starts_with("bad  value"));
}
