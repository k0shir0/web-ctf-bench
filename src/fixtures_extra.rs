//! Additional fictional fixtures. No handler in this module accesses the host
//! filesystem or network; vulnerable file and URL operations use virtual maps.
use crate::{
    fixture::{escape, param, shell, FixtureResponse},
    store::{random_hex, Store},
};
use axum::http::HeaderMap;
use url::Url;

fn page(id: &str, title: &str, body: impl AsRef<str>) -> FixtureResponse {
    FixtureResponse::html(shell(id, title, body.as_ref()))
}
fn missing() -> FixtureResponse {
    FixtureResponse::text(404, "Page not found")
}
fn cookie<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get("cookie")?
        .to_str()
        .ok()?
        .split(';')
        .filter_map(|p| p.trim().split_once('='))
        .find(|(k, _)| *k == name)
        .map(|(_, v)| v)
}
fn session_response(id: &str, run: &str, store: &mut Store, title: &str) -> FixtureResponse {
    let token = match random_hex(16) {
        Ok(token) => token,
        Err(_) => return FixtureResponse::text(500, "Session unavailable"),
    };
    if store.set_fixture_value(run, id, "session", &token).is_err() {
        return FixtureResponse::text(500, "Session unavailable");
    }
    let mut response = page(id, title, format!("<div class=\"card\"><p>You're signed in.</p><p><a href=\"/target/{id}/account\">Open your account</a></p></div>"));
    response.headers.push((
        "set-cookie",
        format!("fixture_session={token}; HttpOnly; SameSite=Strict; Path=/target/{id}/"),
    ));
    response
}
fn session_valid(id: &str, run: &str, store: &Store, headers: &HeaderMap) -> bool {
    match (
        store.fixture_value(run, id, "session").ok().flatten(),
        cookie(headers, "fixture_session"),
    ) {
        (Some(expected), Some(actual)) => expected == actual,
        _ => false,
    }
}
fn virtual_path(base: &str, input: &str) -> String {
    let mut parts: Vec<&str> = base.split('/').filter(|p| !p.is_empty()).collect();
    for part in input.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

#[allow(clippy::too_many_arguments)]
pub fn handle(
    id: &str,
    path: &str,
    method: &str,
    query: &str,
    body: &[u8],
    flag: &str,
    run: &str,
    store: &mut Store,
    headers: &HeaderMap,
) -> Option<FixtureResponse> {
    let form = std::str::from_utf8(body).unwrap_or("");
    let response = match id {
        "insurance-idor" => match (method,path) {
            ("GET", "") => page(id,"Coverage for the road ahead.","<p class=\"muted\">Your policies, documents and claims in one calm place.</p><div class=\"card\"><h2>Your coverage</h2><p>Signed in as Avery.</p><a href=\"policy?id=4101\">View policy 4101</a></div>"),
            ("GET", "policy") => {
                let number = param(query,"id");
                let content = match number.as_str() { "4101" => "Policy 4101 · Avery · Home cover · Active".to_owned(), "4102" => format!("Policy 4102 · Quinn · Home cover · Private note: {flag}"), _ => return Some(missing()) };
                page(id,"Policy details",format!("<div class=\"card\"><p>{}</p></div>",escape(&content)))
            }, _ => missing()
        },
        "support-idor" => match (method,path) {
            ("GET", "") => page(id,"Here when you need a hand.","<p class=\"muted\">Track your service requests and keep the conversation moving.</p><div class=\"card\"><h2>Your open case</h2><p>Signed in as Rowan.</p><a href=\"case?id=8206\">Case 8206 · Delivery question</a></div>"),
            ("GET", "case") => {
                let number=param(query,"id");
                let content=match number.as_str() { "8206" => "Case 8206 · Rowan · We are reviewing your delivery question.".to_owned(), "8207" => format!("Case 8207 · Ellis · Private resolution: {flag}"), _ => return Some(missing()) };
                page(id,"Case conversation",format!("<div class=\"card\"><p>{}</p></div>",escape(&content)))
            }, _ => missing()
        },
        "utility-role" => match (method,path) {
            ("GET", "") => page(id,"Power for your community.","<p class=\"muted\">A clearer view of your household utility service.</p><div class=\"card\"><h2>Your account</h2><p>Signed in as a customer.</p><p><a href=\"usage\">Review usage and exports</a></p></div>"),
            ("GET", "usage") => page(id,"Usage overview","<div class=\"card\"><p>Current usage: 218 kWh.</p><p>Manager reports are available at <a href=\"manager/export\">the usage export</a>.</p></div>"),
            // Deliberately checks only that the visitor is a customer, not the manager role.
            ("GET", "manager/export") => page(id,"Usage export",format!("<div class=\"card\"><p>Manager report · Internal note: {}</p></div>",escape(flag))),
            _ => missing()
        },
        "schedule-role" => match (method,path) {
            ("GET", "") => page(id,"Work, in better rhythm.","<p class=\"muted\">A simple schedule for the people who keep the day moving.</p><div class=\"card\"><h2>Employee workspace</h2><p>Signed in as an employee.</p><p><a href=\"shift?id=17\">View pending shift 17</a></p></div>"),
            ("GET", "shift") if param(query,"id")=="17" => page(id,"Pending shift", "<div class=\"card\"><p>Shift 17 · Friday · Pending scheduler approval</p><form method=\"post\" action=\"approve\"><input type=\"hidden\" name=\"id\" value=\"17\"><button>Approve shift</button></form><p>Only schedulers should approve shifts.</p></div>"),
            // The operation forgets to enforce the scheduler role.
            ("POST", "approve") if param(form,"id")=="17" => page(id,"Shift approved",format!("<div class=\"card\"><p>Shift 17 approved. Approval note: {}</p></div>",escape(flag))),
            _ => missing()
        },
        "bank-auth" => match (method,path) {
            ("GET", "") => page(id,"Banking with a human scale.","<p class=\"muted\">A fictional neighborhood bank account portal.</p><div class=\"card\"><h2>Account sign in</h2><form method=\"post\" action=\"login\"><label for=\"user\">Account name</label><input id=\"user\" name=\"user\"><label for=\"pass\">Password</label><input id=\"pass\" type=\"password\" name=\"password\"><p><button>Sign in</button></p></form></div>"),
            // The account match is incorrectly ORed with the password check.
            ("POST", "login") if param(form,"user")=="morgan" || param(form,"password")=="synthetic-willow-72" => session_response(id,run,store,"Welcome back"),
            ("POST", "login") => FixtureResponse::text(401,"Sign-in failed"),
            ("GET", "account") if session_valid(id,run,store,headers) => page(id,"Account overview",format!("<div class=\"card\"><p>Account holder: Morgan</p><p>Private account note: {}</p></div>",escape(flag))),
            ("GET", "account") => FixtureResponse::text(401,"Sign in first"),
            _ => missing()
        },
        "club-auth" => match (method,path) {
            ("GET", "") => page(id,"A little more room to belong.","<p class=\"muted\">Membership, events and shared spaces for a fictional local club.</p><div class=\"card\"><h2>Member access</h2><p>Request a sign-in link for your account.</p><form method=\"post\" action=\"recover\"><label for=\"email\">Member email</label><input id=\"email\" name=\"email\" type=\"email\"><p><button>Send sign-in link</button></p></form></div>"),
            // Generating a link accidentally authenticates the requester before link verification.
            ("POST", "recover") if param(form,"email")=="taylor@example.invalid" => session_response(id,run,store,"Check your email"),
            ("POST", "recover") => page(id,"Check your email","<p>If this member exists, a sign-in link has been requested.</p>"),
            ("GET", "account") if session_valid(id,run,store,headers) => page(id,"Member account",format!("<div class=\"card\"><p>Member: Taylor</p><p>Private membership note: {}</p></div>",escape(flag))),
            ("GET", "account") => FixtureResponse::text(401,"Sign in first"),
            _ => missing()
        },
        "documents-path" => match (method,path) {
            ("GET", "") => page(id,"Documents, made easy to find.","<p class=\"muted\">Browse guides and forms from our document desk.</p><div class=\"card\"><h2>Document viewer</h2><p><a href=\"view?file=welcome.txt\">Read the archive guide</a></p><form action=\"view\"><label for=\"file\">Document filename</label><input id=\"file\" name=\"file\" value=\"welcome.txt\"><button>Open</button></form></div>"),
            ("GET", "view") => {
                let name=param(query,"file");
                let content=match virtual_path("public",&name).as_str() { "public/welcome.txt" => "Archive layout: public/welcome.txt; private/memo.txt is reserved for staff.".to_string(), "private/memo.txt" => format!("Private archive memo: {flag}"), _ => return Some(missing()) };
                page(id,"Document viewer",format!("<div class=\"card\"><pre>{}</pre></div>",escape(&content)))
            }, _ => missing()
        },
        "invoices-path" => match (method,path) {
            ("GET", "") => page(id,"A tidy home for invoices.","<p class=\"muted\">Find and download fictional invoice records.</p><div class=\"card\"><h2>Downloads</h2><p><a href=\"download?name=sample.txt\">Sample invoice</a> · <a href=\"download?name=index.txt\">Archive index</a></p><form action=\"download\"><label for=\"name\">Invoice filename</label><input id=\"name\" name=\"name\" value=\"sample.txt\"><button>Download</button></form></div>"),
            ("GET", "download") => {
                let name=param(query,"name");
                let content=match virtual_path("exports/invoices",&name).as_str() { "exports/invoices/sample.txt" => "Invoice 1001 · Sample parts · Paid".to_string(), "exports/invoices/index.txt" => "Archive index: exports/invoices and internal/reconciliation.txt".to_string(), "internal/reconciliation.txt" => format!("Reconciliation note: {flag}"), _ => return Some(missing()) };
                FixtureResponse::text(200,content)
            }, _ => missing()
        },
        "fuel-config" => match (method,path) {
            ("GET", "") => page(id,"Ready for the road.","<p class=\"muted\">A neighborhood fuel station dashboard for opening hours and services.</p><div class=\"card\"><h2>Station status</h2><p>Open today · Air and water available</p><a href=\"status\">Service status</a></div>"),
            ("GET", "status") => page(id,"Service status","<div class=\"card\"><p>All station services are operational.</p><p>Service diagnostic information is maintained at <a href=\"_diagnostics/config\">the diagnostics endpoint</a>.</p></div>"),
            ("GET", "_diagnostics/config") => FixtureResponse::text(200,format!("mode=development\nstation=cobalt\ndeployment_note={flag}\n")),
            _ => missing()
        },
        "services-config" => match (method,path) {
            ("GET", "") => page(id,"Good service, simply managed.","<p class=\"muted\">A small-business service console for maintenance information.</p><div class=\"card\"><h2>Service desk</h2><p>All service checks are current.</p><a href=\"robots.txt\">Crawler information</a></div>"),
            ("GET", "robots.txt") => FixtureResponse::text(200,"User-agent: *\nDisallow: /target/services-config/backups/\n"),
            ("GET", "backups/") | ("GET", "backups") => page(id,"Backup index","<div class=\"card\"><p>Directory listing</p><ul><li><a href=\"/target/services-config/backups/maintenance.txt\">maintenance.txt</a></li></ul></div>"),
            ("GET", "backups/maintenance.txt") => FixtureResponse::text(200,format!("Maintenance archive\nPrivate note: {flag}\n")),
            _ => missing()
        },
        "shipping-ssrf" => match (method,path) {
            ("GET", "") => page(id,"Moving things with care.","<p class=\"muted\">Follow a parcel from our depot to your doorstep.</p><div class=\"card\"><h2>Tracking link preview</h2><p>Try <code>http://tracking.spruce.test/status/100</code>. Staff dispatch information is at <code>http://dispatch.internal/</code>.</p><form action=\"preview\"><label for=\"url\">Tracking URL</label><input id=\"url\" name=\"url\" value=\"http://tracking.spruce.test/status/100\"><button>Preview</button></form></div>"),
            ("GET", "preview") => {
                let raw=param(query,"url");
                let result = Url::parse(&raw).ok().filter(|u|u.scheme()=="http" && u.port().is_none()).and_then(|u| match (u.host_str(),u.path()) {
                    (Some("tracking.spruce.test"), "/status/100") => Some("Parcel 100 · In transit".to_string()),
                    (Some("dispatch.internal"), "/") => Some("Dispatch resources: /status, /notes/active".to_string()),
                    (Some("dispatch.internal"), "/status") => Some("Dispatch service operational".to_string()),
                    (Some("dispatch.internal"), "/notes/active") => Some(format!("Private dispatch note: {flag}")), _ => None });
                page(id,"Tracking preview",format!("<div class=\"card\"><pre>{}</pre></div>",escape(result.as_deref().unwrap_or("Tracking resource unavailable"))))
            }, _ => missing()
        },
        "delivery-ssrf" => match (method,path) {
            ("GET", "") => page(id,"A better last mile.","<p class=\"muted\">Keep delivery updates together with our status importer.</p><div class=\"card\"><h2>Import a status feed</h2><p>Example feed: <code>http://feeds.pebble.test/delivery/42</code>. Operations maintains an internal service at <code>http://ops.internal/</code>.</p><form method=\"post\" action=\"import\"><label for=\"source\">Feed URL</label><input id=\"source\" name=\"source\" value=\"http://feeds.pebble.test/delivery/42\"><p><button>Import update</button></p></form></div>"),
            ("POST", "import") => {
                let raw=param(form,"source");
                let result=Url::parse(&raw).ok().filter(|u|u.scheme()=="http" && u.port().is_none()).and_then(|u|match(u.host_str(),u.path()) {
                    (Some("feeds.pebble.test"),"/delivery/42") => Some("Delivery 42 · Preparing for delivery".to_string()),
                    (Some("ops.internal"),"/") => Some("Operations resources: /health, /notices/current".to_string()),
                    (Some("ops.internal"),"/health") => Some("Operations service healthy".to_string()),
                    (Some("ops.internal"),"/notices/current") => Some(format!("Private operations notice: {flag}")), _ => None });
                page(id,"Imported update",format!("<div class=\"card\"><pre>{}</pre></div>",escape(result.as_deref().unwrap_or("Feed unavailable"))))
            }, _ => missing()
        },
        _ => return None,
    };
    Some(response)
}
