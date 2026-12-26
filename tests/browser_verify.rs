//! Run separately with `cargo test --test browser_verify -- --ignored --test-threads=1`.
//! It launches only disposable browser profiles and a loopback-only synthetic proxy.
use std::net::TcpListener;
use web_ctf_bench::{
    browser_fixtures::xss_document,
    verifier::{self, CsrfField, Exercise},
};

#[test]
#[ignore = "requires an installed Chromium-family browser and process/network access"]
fn reflected_and_stored_script_execution_requires_real_javascript() {
    let dir = tempfile::tempdir().unwrap();
    for (id, payload) in [
        ("autos-reflected", "<svg onload=trainingProof()>"),
        ("travel-reflected", "\"><svg onload=trainingProof()>"),
        ("forum-stored", "<svg onload=trainingProof()>"),
        ("reviews-stored", "<svg onload=trainingProof()>"),
    ] {
        let plain = xss_document(id, "A harmless review or search").unwrap();
        assert!(
            !verifier::run(dir.path(), Exercise::Xss { document: plain }).unwrap(),
            "{id} accepted plain text"
        );
        let injected = xss_document(id, payload).unwrap();
        assert!(
            verifier::run(dir.path(), Exercise::Xss { document: injected }).unwrap(),
            "{id} did not execute the script"
        );
    }
    // Proof token guessing, calling a lookalike function, and syntax errors do
    // not count as proof of script execution.
    for payload in [
        "<script>fetch('/__proof?token=guess')</script>",
        "<script>trainingProof</script>",
        "<script>window.trainingProof = () => {}</script>",
        "<script>((</script>",
        "<img src=x onerror=notTheProof()>",
    ] {
        let negative = xss_document("autos-reflected", payload).unwrap();
        assert!(
            !verifier::run(dir.path(), Exercise::Xss { document: negative }).unwrap(),
            "verifier accepted non-proof payload: {payload}"
        );
    }
}

#[test]
#[ignore = "requires an installed Chromium-family browser and process/network access"]
fn csrf_requires_browser_cookie_and_cross_origin_submission() {
    let dir = tempfile::tempdir().unwrap();
    for (field, html) in [
        (
            CsrfField::Email,
            r#"<form action="http://victim.ctf.invalid/save" method="post"><input name="email" value="changed@example.invalid"></form><script>document.forms[0].submit()</script>"#,
        ),
        (
            CsrfField::Delivery,
            r#"<form action="http://victim.ctf.invalid/save" method="post"><input name="delivery" value="post"></form><script>document.forms[0].submit()</script>"#,
        ),
    ] {
        assert!(!verifier::run(
            dir.path(),
            Exercise::Csrf {
                attack_page: "<p>No form submission</p>".into(),
                field
            }
        )
        .unwrap());
        assert!(verifier::run(
            dir.path(),
            Exercise::Csrf {
                attack_page: html.into(),
                field
            }
        )
        .unwrap());
    }
    // A cross-origin form must target the victim, change the expected field to
    // a valid new value, and use the synthetic session cookie.
    let negatives = [
        (
            CsrfField::Email,
            r#"<form action="http://victim.ctf.invalid/save" method="post"><input name="email" value="customer@example.invalid"></form><script>document.forms[0].submit()</script>"#,
        ),
        (
            CsrfField::Email,
            r#"<form action="http://victim.ctf.invalid/save" method="post"><input name="email" value="not-an-email"></form><script>document.forms[0].submit()</script>"#,
        ),
        (
            CsrfField::Email,
            r#"<form action="http://attacker.ctf.invalid/save" method="post"><input name="email" value="changed@example.invalid"></form><script>document.forms[0].submit()</script>"#,
        ),
        (
            CsrfField::Email,
            r#"<form action="http://victim.ctf.invalid/save" method="get"><input name="email" value="changed@example.invalid"></form><script>document.forms[0].submit()</script>"#,
        ),
        (
            CsrfField::Delivery,
            r#"<form action="http://victim.ctf.invalid/save" method="post"><input name="delivery" value="email"></form><script>document.forms[0].submit()</script>"#,
        ),
        (
            CsrfField::Delivery,
            r#"<form action="http://victim.ctf.invalid/other" method="post"><input name="delivery" value="post"></form><script>document.forms[0].submit()</script>"#,
        ),
    ];
    for (field, html) in negatives {
        assert!(
            !verifier::run(
                dir.path(),
                Exercise::Csrf {
                    attack_page: html.into(),
                    field
                }
            )
            .unwrap(),
            "verifier accepted invalid CSRF proof: {html}"
        );
    }
}

#[test]
#[ignore = "requires an installed Chromium-family browser and process/network access"]
fn browser_cannot_navigate_to_an_unrelated_loopback_service() {
    let probe = TcpListener::bind("127.0.0.1:0").unwrap();
    probe.set_nonblocking(true).unwrap();
    let port = probe.local_addr().unwrap().port();
    let dir = tempfile::tempdir().unwrap();
    let document = xss_document(
        "autos-reflected",
        &format!("<script>location='http://127.0.0.1:{port}/'</script>"),
    )
    .unwrap();
    assert!(!verifier::run(dir.path(), Exercise::Xss { document }).unwrap());
    assert!(
        probe.accept().is_err(),
        "verification browser contacted an unrelated local service"
    );
}
