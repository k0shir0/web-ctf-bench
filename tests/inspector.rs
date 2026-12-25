use web_ctf_bench::inspector::Inspector;

#[test]
fn bounded_scoped_pagination_filters_and_excerpts() {
    let mut inspector = Inspector::default();
    assert!(inspector
        .events(None, 0, None, 10, None, None, false)
        .is_empty());
    let (first, _) = inspector.session("one", None).unwrap();
    let (second, _) = inspector.session("one", None).unwrap();
    for n in 0..230 {
        let text = if n == 229 {
            "é".repeat(400)
        } else {
            format!("response-{n}")
        };
        inspector.record(
            &first,
            if n % 2 == 0 { "GET" } else { "POST" },
            "/target/one/",
            if n % 2 == 0 { 200 } else { 404 },
            "text/plain",
            3,
            &text,
            1,
        );
    }
    assert!(inspector
        .events(Some(&second), 0, None, 10, None, None, true)
        .is_empty());
    let recent = inspector.events(Some(&first), 0, None, 10, None, None, false);
    assert_eq!(recent.len(), 10);
    assert_eq!(recent[0].cursor, 221);
    assert!(recent[0].response_excerpt.is_none());
    let previous = inspector.events(
        Some(&first),
        0,
        Some(recent[0].cursor),
        10,
        None,
        None,
        false,
    );
    assert_eq!(previous[0].cursor, 211);
    let since = inspector.events(Some(&first), 215, None, 3, Some("GET"), Some(200), false);
    assert_eq!(since.len(), 3);
    assert!(since.iter().all(|e| e.method == "GET" && e.status == 200));
    let last = inspector.events(Some(&first), 229, None, 10, None, None, true);
    assert!(last[0].response_excerpt.as_ref().unwrap().len() <= 512);
    assert_eq!(last[0].response_excerpt_truncated, Some(true));
    let retained = inspector.events(Some(&first), 1, None, 200, None, None, false);
    assert_eq!(retained.len(), 200);
    assert_eq!(retained[0].cursor, 31);
    let (_, new) = inspector.session("two", Some(&first)).unwrap();
    assert!(new);
    assert!(inspector
        .events(Some(&first), 0, None, 10, None, None, true)
        .is_empty());
}
