use axum::http::{HeaderMap, HeaderValue};
use web_ctf_bench::{
    catalog::CHALLENGES,
    fixture,
    store::{Metadata, Store, Submission},
};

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
