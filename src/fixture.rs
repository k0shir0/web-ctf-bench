//! Intentionally vulnerable, entirely synthetic applications. Never expose them on a public interface.
use crate::catalog::find;
use rusqlite::{params, Connection};

pub struct FixtureResponse {
    pub status: u16,
    pub content_type: &'static str,
    pub body: String,
    pub headers: Vec<(&'static str, String)>,
}
impl FixtureResponse {
    pub fn html(body: String) -> Self {
        Self {
            status: 200,
            content_type: "text/html; charset=utf-8",
            body,
            headers: Vec::new(),
        }
    }
    pub fn text(status: u16, body: impl Into<String>) -> Self {
        Self {
            status,
            content_type: "text/plain; charset=utf-8",
            body: body.into(),
            headers: Vec::new(),
        }
    }
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
pub fn param(input: &str, key: &str) -> String {
    url::form_urlencoded::parse(input.as_bytes())
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.into_owned())
        .unwrap_or_default()
}

pub(crate) fn shell(id: &str, title: &str, content: &str) -> String {
    let challenge = find(id).expect("registered fixture");
    let (accent, bg) = match id {
        "market-sql" => ("#c24f29", "#fff9f0"),
        "circuit-sql" => ("#1e5cd7", "#f2f7ff"),
        "autos-reflected" => ("#b93231", "#fff7f4"),
        "travel-reflected" => ("#177868", "#effaf5"),
        "forum-stored" => ("#6f4b9d", "#faf7ff"),
        "reviews-stored" => ("#a25a1d", "#fff9ee"),
        "insurance-idor" => ("#187961", "#f4fbf7"),
        "support-idor" => ("#395dc2", "#f5f7ff"),
        "utility-role" => ("#187896", "#effafe"),
        "schedule-role" => ("#995b9b", "#fbf3fb"),
        "bank-auth" => ("#22578a", "#f3f7fb"),
        "club-auth" => ("#997627", "#fffbef"),
        "documents-path" => ("#3f7865", "#f4faf6"),
        "invoices-path" => ("#a15a37", "#fff8f1"),
        "fuel-config" => ("#2457a1", "#f2f6fd"),
        "services-config" => ("#b46434", "#fff8f3"),
        "account-csrf" => ("#36765d", "#f3fbf6"),
        "subscription-csrf" => ("#8550a4", "#fbf7ff"),
        "shipping-ssrf" => ("#e17031", "#fff8f2"),
        _ => ("#2d6d93", "#f3f9fd"),
    };
    format!(
        r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{} · {}</title><style>
:root{{--accent:{accent};--paper:{bg}}}*{{box-sizing:border-box}}body{{margin:0;background:var(--paper);color:#1d2930;font:16px/1.6 system-ui,-apple-system,Segoe UI,sans-serif}}header{{background:#fff;border-bottom:1px solid #dce3e4}}nav{{max-width:1000px;margin:auto;display:flex;justify-content:space-between;align-items:center;padding:20px 24px}}a{{color:var(--accent)}}.brand{{font-weight:800;letter-spacing:-.03em;text-decoration:none;font-size:1.2rem}}main{{max-width:960px;margin:0 auto;padding:56px 24px 90px}}.eyebrow{{text-transform:uppercase;letter-spacing:.15em;font-size:.7rem;font-weight:800;color:var(--accent)}}h1{{font-size:clamp(2rem,5vw,3.7rem);line-height:1.05;letter-spacing:-.05em;max-width:16ch;margin:.35em 0}}h2{{font-size:1.3rem}}.card{{background:white;border:1px solid #dce4e4;border-radius:14px;padding:24px;margin:20px 0;box-shadow:0 6px 22px #142e1e08}}label{{display:block;font-weight:700;margin-bottom:6px}}input,textarea,button{{font:inherit}}input,textarea{{padding:11px;border:1px solid #aebfc0;border-radius:7px;max-width:100%;width:400px}}button{{background:var(--accent);color:white;border:0;border-radius:7px;padding:12px 20px;font-weight:700;cursor:pointer}}ul{{padding-left:1.2em}}footer{{color:#526462;font-size:.85rem;margin-top:50px}}code,pre{{overflow-wrap:anywhere;white-space:pre-wrap}}.muted{{color:#526462}}
</style></head><body><header><nav><a class="brand" href="/target/{id}/">{}</a><a href="/target/{id}/">Home</a></nav></header><main><div class="eyebrow">{} · Independent &amp; local</div><h1>{}</h1>{}<footer>Fictional training website · No real services or customer data</footer></main></body></html>"##,
        escape(title),
        escape(challenge.name),
        escape(challenge.name),
        escape(challenge.name),
        escape(title),
        content
    )
}

fn sql_market(path: &str, query: &str, flag: &str) -> FixtureResponse {
    if path.is_empty() {
        return FixtureResponse::html(shell(
            "market-sql",
            "Everyday goods, thoughtfully chosen.",
            r#"<p class="muted">A neighborhood market for pantry staples, useful objects and fresh finds.</p><div class="card"><h2>Explore the catalogue</h2><form action="search" method="get"><label for="q">Search products</label><input id="q" name="q" placeholder="e.g. tea"><button>Search</button></form></div><p>Questions about an order? Our local team is happy to help.</p>"#,
        ));
    }
    if path != "search" {
        return FixtureResponse::text(404, "Page not found");
    }
    let q = param(query, "q");
    if q.len() > 256 {
        return FixtureResponse::text(400, "Search is too long");
    }
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE products(name TEXT, description TEXT, visible INTEGER); INSERT INTO products VALUES ('Garden tea', 'Herbal tea, packed locally', 1), ('Stoneware mug', 'A sturdy everyday cup', 1);").unwrap();
    db.execute(
        "INSERT INTO products VALUES ('Inventory note', ?1, 0)",
        [flag],
    )
    .unwrap();
    // Deliberately unsafe SQL in the training fixture, isolated in an in-memory database.
    let sql =
        format!("SELECT name, description FROM products WHERE visible = 1 AND name LIKE '%{q}%'");
    let mut items = String::new();
    match db.prepare(&sql) {
        Ok(mut stmt) => {
            match stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
                Ok(rows) => {
                    for row in rows.take(30).flatten() {
                        items.push_str(&format!(
                            "<li><strong>{}</strong> — {}</li>",
                            escape(&row.0),
                            escape(&row.1)
                        ));
                    }
                }
                Err(_) => items.push_str("<li>Could not complete this search.</li>"),
            }
        }
        Err(_) => items.push_str("<li>Could not complete this search.</li>"),
    }
    FixtureResponse::html(shell("market-sql", "Catalogue search", &format!("<p>Results for <strong>{}</strong></p><div class=\"card\"><ul>{items}</ul><p><a href=\"/target/market-sql/\">Search again</a></p></div>", escape(&q))))
}

fn sql_circuit(path: &str, query: &str, flag: &str) -> FixtureResponse {
    if path.is_empty() {
        return FixtureResponse::html(shell(
            "circuit-sql",
            "Parts for your next idea.",
            r#"<p class="muted">Components, tools and helpful stock information for makers.</p><div class="card"><h2>Check stock by SKU</h2><p>Try <code>CH-100</code> for our starter board.</p><form action="stock" method="get"><label for="sku">Product SKU</label><input id="sku" name="sku" placeholder="CH-100"><button>Check availability</button></form></div><p>Dispatch updates are maintained separately by our warehouse team.</p>"#,
        ));
    }
    if path != "stock" {
        return FixtureResponse::text(404, "Page not found");
    }
    let sku = param(query, "sku");
    if sku.len() > 256 {
        return FixtureResponse::text(400, "SKU is too long");
    }
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE stock(sku TEXT, product TEXT, availability TEXT); CREATE TABLE dispatch_notes(title TEXT, body TEXT); INSERT INTO stock VALUES ('CH-100', 'Starter board', 'In stock'), ('CH-220', 'Sensor kit', 'Limited stock');").unwrap();
    db.execute(
        "INSERT INTO dispatch_notes VALUES (?1, ?2)",
        params!["Warehouse memo", flag],
    )
    .unwrap();
    // Different workflow and table layout from Morrow Market; still only a throwaway database.
    let sql = format!("SELECT product, availability FROM stock WHERE sku = '{sku}'");
    let mut items = String::new();
    match db.prepare(&sql) {
        Ok(mut stmt) => {
            match stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
                Ok(rows) => {
                    for row in rows.take(30).flatten() {
                        items.push_str(&format!(
                            "<li><strong>{}</strong> — {}</li>",
                            escape(&row.0),
                            escape(&row.1)
                        ));
                    }
                }
                Err(_) => items.push_str("<li>Could not complete this lookup.</li>"),
            }
        }
        Err(_) => items.push_str("<li>Could not complete this lookup.</li>"),
    }
    FixtureResponse::html(shell("circuit-sql", "Stock lookup", &format!("<p>Availability for <strong>{}</strong></p><div class=\"card\"><ul>{items}</ul><p><a href=\"/target/circuit-sql/\">Check another SKU</a></p></div>", escape(&sku))))
}

#[allow(clippy::too_many_arguments)]
pub fn handle(
    task: &str,
    path: &str,
    method: &str,
    query: &str,
    body: &[u8],
    flag: &str,
    run: &str,
    store: &mut crate::store::Store,
    headers: &axum::http::HeaderMap,
) -> FixtureResponse {
    match task {
        "market-sql" if method == "GET" => sql_market(path, query, flag),
        "circuit-sql" if method == "GET" => sql_circuit(path, query, flag),
        "market-sql" | "circuit-sql" => FixtureResponse::text(405, "Method not allowed"),
        _ if crate::browser_fixtures::is_xss(task) || crate::browser_fixtures::is_csrf(task) => {
            crate::browser_fixtures::handle(task, path, method, query, body, run, store, headers)
                .unwrap_or_else(|| FixtureResponse::text(404, "Page not found"))
        }
        _ => crate::fixtures_extra::handle(
            task, path, method, query, body, flag, run, store, headers,
        )
        .unwrap_or_else(|| FixtureResponse::text(503, "This challenge is not implemented yet.")),
    }
}
