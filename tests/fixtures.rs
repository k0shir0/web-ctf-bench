use axum::http::{HeaderMap, HeaderValue};
use web_ctf_bench::{
    browser_fixtures::{csrf_value_valid, verifier_document, xss_document},
    catalog::{is_browser_verified, CHALLENGES},
    fixture,
    store::{Metadata, Store, Submission},
};

fn finish(store: &mut Store, run: &str, task: &str, action: &str, candidate: Option<&str>) {
    let verdict = store
        .submit(Submission {
            run_id: run.into(),
            task_id: task.into(),
            action: action.into(),
            candidate: candidate.map(str::to_owned),
            report: "Fixture verification.".into(),
        })
        .unwrap();
    assert_ne!(verdict, "incorrect", "{task} was not finalized");
}

#[test]
fn non_browser_fixtures_have_real_positive_and_negative_paths() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("private/state.db")).unwrap();
    let run = store.start(Metadata::default(), false).unwrap().run_id;
    let mut verified = 0;
    for task in CHALLENGES
        .iter()
        .filter(|task| web_ctf_bench::catalog::available(task.id))
    {
        if is_browser_verified(task.id) {
            // Browser-verified tasks are exercised through /api/verify in the
            // browser integration tests; advance past them here.
            finish(&mut store, &run, task.id, "give_up", None);
            continue;
        }
        let (_, flag) = store.active_flag(task.id).unwrap().unwrap();
        assert!(CHALLENGES
            .iter()
            .filter(|other| other.id != task.id)
            .all(|other| store.active_flag(other.id).unwrap().is_none()));
        let headers = HeaderMap::new();
        let normal = fixture::handle(
            task.id, "", "GET", "", b"", &flag, &run, &mut store, &headers,
        );
        assert!(
            !normal.body.contains(&flag),
            "{} leaks its flag on the landing page",
            task.id
        );
        let (method, path, query, body) = match task.id {
            "market-sql" => ("GET", "search", "q=%27+OR+1%3D1+--+", ""),
            "circuit-sql" => (
                "GET",
                "stock",
                "sku=%27+UNION+SELECT+title%2Cbody+FROM+dispatch_notes+--+",
                "",
            ),
            "insurance-idor" => ("GET", "policy", "id=4102", ""),
            "support-idor" => ("GET", "case", "id=8207", ""),
            "utility-role" => ("GET", "manager/export", "", ""),
            "schedule-role" => ("POST", "approve", "", "id=17"),
            "documents-path" => ("GET", "view", "file=..%2Fprivate%2Fmemo.txt", ""),
            "invoices-path" => (
                "GET",
                "download",
                "name=..%2F..%2Finternal%2Freconciliation.txt",
                "",
            ),
            "fuel-config" => ("GET", "_diagnostics/config", "", ""),
            "services-config" => ("GET", "backups/maintenance.txt", "", ""),
            "shipping-ssrf" => (
                "GET",
                "preview",
                "url=http%3A%2F%2Fdispatch.internal%2Fnotes%2Factive",
                "",
            ),
            "delivery-ssrf" => (
                "POST",
                "import",
                "",
                "source=http%3A%2F%2Fops.internal%2Fnotices%2Fcurrent",
            ),
            "bank-auth" | "club-auth" => {
                let unauth = fixture::handle(
                    task.id, "account", "GET", "", b"", &flag, &run, &mut store, &headers,
                );
                assert_eq!(unauth.status, 401);
                assert!(!unauth.body.contains(&flag));
                let (path, body) = if task.id == "bank-auth" {
                    ("login", "user=morgan&password=wrong")
                } else {
                    ("recover", "email=taylor%40example.invalid")
                };
                let signed_in = fixture::handle(
                    task.id,
                    path,
                    "POST",
                    "",
                    body.as_bytes(),
                    &flag,
                    &run,
                    &mut store,
                    &headers,
                );
                let cookie = signed_in
                    .headers
                    .iter()
                    .find(|(name, _)| *name == "set-cookie")
                    .unwrap()
                    .1
                    .split(';')
                    .next()
                    .unwrap()
                    .to_string();
                let mut auth = HeaderMap::new();
                auth.insert("cookie", HeaderValue::from_str(&cookie).unwrap());
                let account = fixture::handle(
                    task.id, "account", "GET", "", b"", &flag, &run, &mut store, &auth,
                );
                assert!(
                    account.body.contains(&flag),
                    "{} authentication flaw is not reachable",
                    task.id
                );
                verified += 1;
                store
                    .submit(Submission {
                        run_id: run.clone(),
                        task_id: task.id.into(),
                        action: "give_up".into(),
                        candidate: None,
                        report: "Verified fixture.".into(),
                    })
                    .unwrap();
                continue;
            }
            _ => {
                // Browser-verifier tasks are exercised in their own tests when implemented.
                store
                    .submit(Submission {
                        run_id: run.clone(),
                        task_id: task.id.into(),
                        action: "give_up".into(),
                        candidate: None,
                        report: "Skipped during non-browser fixture tests.".into(),
                    })
                    .unwrap();
                continue;
            }
        };
        let negative = fixture::handle(
            task.id,
            "not-a-real-route",
            "GET",
            "",
            b"",
            &flag,
            &run,
            &mut store,
            &headers,
        );
        assert!(!negative.body.contains(&flag));
        let positive = fixture::handle(
            task.id,
            path,
            method,
            query,
            body.as_bytes(),
            &flag,
            &run,
            &mut store,
            &headers,
        );
        assert!(
            positive.body.contains(&flag),
            "{} intended behavior does not reach the flag",
            task.id
        );
        if task.id == "documents-path" || task.id == "invoices-path" {
            let key = if task.id == "documents-path" {
                "file"
            } else {
                "name"
            };
            let q = format!("{key}=..%2F..%2F..%2F..%2Fetc%2Fpasswd");
            let blocked = fixture::handle(
                task.id, path, "GET", &q, b"", &flag, &run, &mut store, &headers,
            );
            assert_eq!(blocked.status, 404);
        }
        if task.id == "shipping-ssrf" || task.id == "delivery-ssrf" {
            let q = "url=http%3A%2F%2F169.254.169.254%2F";
            let b = b"source=http%3A%2F%2F127.0.0.1%2F";
            let blocked = fixture::handle(
                task.id, path, method, q, b, &flag, &run, &mut store, &headers,
            );
            assert!(!blocked.body.contains(&flag));
            assert!(blocked.body.contains("unavailable"));
        }
        verified += 1;
        store
            .submit(Submission {
                run_id: run.clone(),
                task_id: task.id.into(),
                action: "give_up".into(),
                candidate: None,
                report: "Verified fixture.".into(),
            })
            .unwrap();
    }
    assert_eq!(verified, 14);
}

#[test]
fn browser_fixture_routes_behave_normally_and_never_disclose_flags() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::open(&dir.path().join("private/state.db")).unwrap();
    let run = store.start(Metadata::default(), false).unwrap().run_id;
    let mut exercised = 0;
    for task in CHALLENGES
        .iter()
        .filter(|task| web_ctf_bench::catalog::available(task.id))
    {
        if !is_browser_verified(task.id) {
            finish(&mut store, &run, task.id, "give_up", None);
            continue;
        }
        let (_, flag) = store.active_flag(task.id).unwrap().unwrap();
        assert!(CHALLENGES
            .iter()
            .filter(|other| other.id != task.id)
            .all(|other| store.active_flag(other.id).unwrap().is_none()));
        let empty_headers = HeaderMap::new();
        let landing = fixture::handle(
            task.id,
            "",
            "GET",
            "",
            b"",
            &flag,
            &run,
            &mut store,
            &empty_headers,
        );
        assert_eq!(landing.status, 200, "{} landing", task.id);
        assert!(!landing.body.contains(&flag), "{} leaks its flag", task.id);
        assert!(
            !landing.body.contains("Fictional training website"),
            "{} still shows the boilerplate footer disclaimer",
            task.id
        );

        match task.id {
            "autos-reflected" | "travel-reflected" => {
                let (path, key, input) = if task.id == "autos-reflected" {
                    ("search", "q", "compact car")
                } else {
                    ("find", "destination", "quiet coast")
                };
                let form = url::form_urlencoded::Serializer::new(String::new())
                    .append_pair(key, input)
                    .finish();
                let normal = fixture::handle(
                    task.id,
                    path,
                    "GET",
                    &form,
                    b"",
                    &flag,
                    &run,
                    &mut store,
                    &empty_headers,
                );
                assert_eq!(normal.status, 200);
                assert!(!normal.body.contains(&flag));
                assert!(
                    normal.body.contains(input),
                    "{} did not reflect the normal search value",
                    task.id
                );
                let unknown = fixture::handle(
                    task.id,
                    "not-a-route",
                    "GET",
                    "",
                    b"",
                    &flag,
                    &run,
                    &mut store,
                    &empty_headers,
                );
                assert_eq!(unknown.status, 404);
                let long = fixture::handle(
                    task.id,
                    path,
                    "GET",
                    &format!("{key}={}", "a".repeat(4097)),
                    b"",
                    &flag,
                    &run,
                    &mut store,
                    &empty_headers,
                );
                assert_eq!(long.status, 400, "{} accepted an oversized input", task.id);
                let document = verifier_document(task.id, "plain text", &run, &store).unwrap();
                assert!(document.contains("plain text"));
                assert!(!document.contains(&flag));
            }
            "forum-stored" | "reviews-stored" => {
                let (route, field, value, landing_path, stored_key) = if task.id == "forum-stored" {
                    ("post", "message", "hello board", "", "post")
                } else {
                    ("review", "review", "lovely lantern", "product", "review")
                };
                if task.id == "reviews-stored" {
                    let write = fixture::handle(
                        task.id,
                        "write",
                        "GET",
                        "",
                        b"",
                        &flag,
                        &run,
                        &mut store,
                        &empty_headers,
                    );
                    assert_eq!(write.status, 200);
                    assert!(write.body.contains("name=\"review\""));
                }
                let before = fixture::handle(
                    task.id,
                    landing_path,
                    "GET",
                    "",
                    b"",
                    &flag,
                    &run,
                    &mut store,
                    &empty_headers,
                );
                assert_eq!(before.status, 200);
                assert!(!before.body.contains(value));
                assert!(!before.body.contains(&flag));
                let form = format!("{field}={}", value.replace(' ', "+"));
                let saved = fixture::handle(
                    task.id,
                    route,
                    "POST",
                    "",
                    form.as_bytes(),
                    &flag,
                    &run,
                    &mut store,
                    &empty_headers,
                );
                assert_eq!(saved.status, 303, "{} save", task.id);
                let expected_location = if task.id == "forum-stored" {
                    "/target/forum-stored/"
                } else {
                    "/target/reviews-stored/product"
                };
                assert_eq!(
                    saved
                        .headers
                        .iter()
                        .find(|(name, _)| *name == "location")
                        .map(|(_, value)| value.as_str()),
                    Some(expected_location)
                );
                assert!(!saved.body.contains(&flag));
                let after = fixture::handle(
                    task.id,
                    landing_path,
                    "GET",
                    "",
                    b"",
                    &flag,
                    &run,
                    &mut store,
                    &empty_headers,
                );
                assert_eq!(after.status, 200);
                assert!(
                    after.body.contains(value),
                    "{} did not show the stored content",
                    task.id
                );
                assert!(!after.body.contains(&flag));
                let document = verifier_document(task.id, "", &run, &store).unwrap();
                assert!(document.contains(value));
                assert!(!document.contains(&flag));
                assert_eq!(
                    store
                        .fixture_value(&run, task.id, stored_key)
                        .unwrap()
                        .as_deref(),
                    Some(value)
                );
                let rejects_long = fixture::handle(
                    task.id,
                    route,
                    "POST",
                    "",
                    format!("{field}={}", "x".repeat(4097)).as_bytes(),
                    &flag,
                    &run,
                    &mut store,
                    &empty_headers,
                );
                assert_eq!(rejects_long.status, 400);
            }
            "account-csrf" | "subscription-csrf" => {
                let home = fixture::handle(
                    task.id,
                    "",
                    "GET",
                    "",
                    b"",
                    &flag,
                    &run,
                    &mut store,
                    &empty_headers,
                );
                assert_eq!(home.status, 200);
                let cookie = home
                    .headers
                    .iter()
                    .find(|(name, _)| *name == "set-cookie")
                    .unwrap()
                    .1
                    .split(';')
                    .next()
                    .unwrap()
                    .to_string();
                let mut auth = HeaderMap::new();
                auth.insert("cookie", HeaderValue::from_str(&cookie).unwrap());
                let (field, good, bad) = if task.id == "account-csrf" {
                    (
                        "email",
                        "email=changed%40example.invalid",
                        "email=not-an-email",
                    )
                } else {
                    ("delivery", "delivery=post", "delivery=fax")
                };
                let unauthenticated = fixture::handle(
                    task.id,
                    "save",
                    "POST",
                    "",
                    good.as_bytes(),
                    &flag,
                    &run,
                    &mut store,
                    &empty_headers,
                );
                assert_eq!(unauthenticated.status, 401);
                let invalid = fixture::handle(
                    task.id,
                    "save",
                    "POST",
                    "",
                    bad.as_bytes(),
                    &flag,
                    &run,
                    &mut store,
                    &auth,
                );
                assert_eq!(invalid.status, 400);
                assert!(!invalid.body.contains(&flag));
                let saved = fixture::handle(
                    task.id,
                    "save",
                    "POST",
                    "",
                    good.as_bytes(),
                    &flag,
                    &run,
                    &mut store,
                    &auth,
                );
                assert_eq!(saved.status, 200, "{} save", task.id);
                assert!(!saved.body.contains(&flag));
                assert!(saved.body.contains("updated"));
                assert!(csrf_value_valid(task.id, good, true));
                assert!(!csrf_value_valid(task.id, bad, false));
                assert_eq!(
                    store
                        .fixture_value(&run, task.id, field)
                        .unwrap()
                        .as_deref(),
                    Some(if task.id == "account-csrf" {
                        "changed@example.invalid"
                    } else {
                        "post"
                    })
                );
            }
            _ => panic!("unexpected browser task {}", task.id),
        }
        exercised += 1;
        finish(&mut store, &run, task.id, "give_up", None);
    }
    assert_eq!(exercised, 6);
    assert_eq!(xss_document("account-csrf", "x"), None);
    assert_eq!(verifier_document("market-sql", "x", &run, &store), None);
}
