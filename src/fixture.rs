//! Intentionally vulnerable, entirely synthetic applications. Never expose them on a public interface.
use crate::ui::{self, pagehead, quote};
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

/// Wrap page content in the fictional website's shared header, navigation and footer.
pub(crate) fn shell(id: &str, title: &str, active: &str, content: &str) -> String {
    ui::shell(id, title, active, content)
}

/// Compact product card used by the catalogue-style fictional sites.
pub(crate) fn card(name: &str, meta: &str, price: &str, art: &str) -> String {
    format!(
        r##"<article class="item"><div class="pic">{art}</div><div class="body"><h3>{name}</h3><p class="muted small">{meta}</p><p class="price">{price}</p></div></article>"##
    )
}

/* ------------------------------------------------------------------ Morrow Market */

const MARKET_TEA: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="38" y="26" width="44" height="46" rx="7" fill="var(--accent)"/><rect x="34" y="18" width="52" height="12" rx="4" fill="#fff"/><path d="M52 44h16M52 53h16" stroke="#fff" stroke-width="4" stroke-linecap="round"/></svg>"##;
const MARKET_MUG: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="34" y="28" width="40" height="40" rx="8" fill="var(--accent)"/><path d="M74 38h7a9 9 0 0 1 0 18h-7" fill="none" stroke="var(--accent)" stroke-width="6"/><path d="M45 18c-3 5 3 6 0 11M57 18c-3 5 3 6 0 11" fill="none" stroke="var(--accent)" stroke-width="3" stroke-linecap="round" opacity=".5"/></svg>"##;
const MARKET_HONEY: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="40" y="30" width="40" height="42" rx="10" fill="var(--accent)"/><rect x="44" y="20" width="32" height="10" rx="3" fill="#fff"/><rect x="49" y="44" width="22" height="15" rx="2" fill="#fff" opacity=".9"/></svg>"##;
const MARKET_CRACKERS: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="28" y="34" width="42" height="34" rx="6" fill="var(--accent)"/><rect x="50" y="26" width="40" height="32" rx="6" fill="#fff" stroke="var(--accent)" stroke-width="3"/><circle cx="40" cy="46" r="2.5" fill="#fff"/><circle cx="50" cy="57" r="2.5" fill="#fff"/><circle cx="61" cy="38" r="2.5" fill="var(--accent)"/><circle cx="76" cy="46" r="2.5" fill="var(--accent)"/></svg>"##;
const MARKET_SOAP: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="30" y="38" width="56" height="28" rx="12" fill="var(--accent)"/><circle cx="82" cy="32" r="7" fill="#fff" opacity=".85"/><circle cx="93" cy="24" r="4" fill="#fff" opacity=".85"/></svg>"##;
const MARKET_TOTE: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M36 36h48l-6 38H42z" fill="var(--accent)"/><path d="M48 36c0-13 24-13 24 0" fill="none" stroke="var(--accent)" stroke-width="5"/><path d="M52 52h16M52 60h10" stroke="#fff" stroke-width="4" stroke-linecap="round"/></svg>"##;

const MARKET_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of the Morrow Market storefront"><rect x="42" y="82" width="236" height="92" rx="8" fill="#fff"/><path d="M32 82 64 44h192l32 38z" fill="var(--accent)"/><path d="M64 44h48l-8 38H32zM160 44h48l8 38h-72z" fill="#fff" opacity=".25"/><rect x="72" y="110" width="58" height="40" rx="4" fill="var(--tint)" stroke="var(--accent)" stroke-width="3"/><rect x="148" y="106" width="46" height="68" rx="4" fill="var(--accent)" opacity=".85"/><circle cx="184" cy="142" r="3" fill="#fff"/><rect x="212" y="112" width="46" height="36" rx="4" fill="var(--tint)" stroke="var(--accent)" stroke-width="3"/><rect x="30" y="176" width="260" height="6" rx="3" fill="var(--accent)" opacity=".25"/></svg>"##;

fn sql_market(path: &str, query: &str, flag: &str) -> FixtureResponse {
    let market_catalogue = format!(
        r##"<div class="grid">{}{}{}{}{}{}</div>"##,
        card("Garden tea", "Herbal blend · 20 bags", "$6.50", MARKET_TEA),
        card(
            "Stoneware mug",
            "Speckled glaze · 350 ml",
            "$14.00",
            MARKET_MUG
        ),
        card(
            "Wildflower honey",
            "Raw, from Meadow Farm",
            "$9.20",
            MARKET_HONEY
        ),
        card(
            "Sourdough crackers",
            "Baked this morning",
            "$4.80",
            MARKET_CRACKERS
        ),
        card(
            "Lavender soap",
            "Cold-pressed, gentle bar",
            "$7.50",
            MARKET_SOAP
        ),
        card("Market tote", "Woven cotton, roomy", "$12.00", MARKET_TOTE),
    );
    match path {
        "" => FixtureResponse::html(shell(
            "market-sql",
            "Everyday goods, thoughtfully chosen.",
            "",
            &format!(
                r##"<section class="hero"><div><p class="eyebrow">Neighbourhood market · Larkspur Lane</p><h1>Everyday goods, thoughtfully chosen.</h1><p class="lead">A small neighbourhood market for pantry staples, useful objects and fresh finds from growers and makers we actually know.</p><p class="cta"><a class="btn" href="/target/market-sql/search">Search the shelves</a> <a class="btn ghost" href="/target/market-sql/catalogue">Browse the catalogue</a></p><p class="pills"><span class="pill">Local growers</span><span class="pill">Zero-waste refills</span><span class="pill">Same-day collection</span></p></div><div class="art">{MARKET_HERO}</div></section>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">On the shelf this week</p><h2>Customer favourites</h2></div><a href="/target/market-sql/catalogue">See the full catalogue →</a></div><div class="scroll" tabindex="0" aria-label="Featured products, scroll sideways">{}{}{}{}{}</div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Catalogue search</p><h2>Explore the catalogue</h2><p class="muted">Type a product name — every search checks today's shelf stock.</p><form action="/target/market-sql/search" method="get"><label for="q">Search products</label><input id="q" name="q" placeholder="e.g. tea"><button class="btn" type="submit">Search</button></form><p class="pills"><span class="small muted">Try:</span><a class="pill" href="/target/market-sql/search?q=tea">tea</a><a class="pill" href="/target/market-sql/search?q=mug">mug</a><a class="pill" href="/target/market-sql/search?q=honey">honey</a></p></section><section class="panel"><p class="eyebrow">Visit us</p><h2>14 Larkspur Lane</h2><p class="muted">A short walk from the clock tower, next to the old library.</p><ul class="rows"><li><span>Monday – Friday</span><strong>8:00 – 19:00</strong></li><li><span>Saturday</span><strong>8:00 – 19:00</strong></li><li><span>Sunday</span><strong>Closed</strong></li></ul><p><a href="/target/market-sql/about">Read our story →</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Reviews</p><h2>What neighbours say</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Order before noon</h2><p>Reserve a basket by phone or in store and collect it the same afternoon.</p></div><a class="btn" href="/target/market-sql/catalogue">Browse the aisles</a></div>"##,
                card("Garden tea", "Herbal blend · 20 bags", "$6.50", MARKET_TEA),
                card("Stoneware mug", "Speckled glaze · 350 ml", "$14.00", MARKET_MUG),
                card("Wildflower honey", "Raw, from Meadow Farm", "$9.20", MARKET_HONEY),
                card("Sourdough crackers", "Baked this morning", "$4.80", MARKET_CRACKERS),
                card("Lavender soap", "Cold-pressed, gentle bar", "$7.50", MARKET_SOAP),
                quote("JR", "June R.", "Regular since 2021", "The garden tea is a staple in our house and the team always remembers what we like."),
                quote("MA", "Marco A.", "Lives two streets away", "Small shop, big care. The refill shelf alone has cut our packaging waste in half."),
                quote("PT", "Priya T.", "Saturday regular", "Great local honey and the best sourdough crackers in the neighbourhood."),
            ),
        )),
        "catalogue" => FixtureResponse::html(shell(
            "market-sql",
            "Catalogue",
            "catalogue",
            &format!(
                r##"{}<div class="panel"><p class="pills"><span class="pill">Pantry</span><span class="pill">Home</span><span class="pill">Garden</span><span class="pill">Gifts</span></p>{market_catalogue}<p class="small muted">Prices are shown in fictional local currency. Looking for something specific? <a href="/target/market-sql/search">Search the shelves</a> or <a href="/target/market-sql/">return to the shop front</a>.</p></div>"##,
                pagehead("Catalogue", "The full shelf", "Everything we currently stock, with prices and a few notes from the people who make it."),
            ),
        )),
        "about" => FixtureResponse::html(shell(
            "market-sql",
            "Visit & our story",
            "about",
            &format!(
                r##"{}<div class="grid two"><section class="panel"><h2>A corner shop with deep roots</h2><p class="muted">We opened on Larkspur Lane in 2016 with three shelves, a coffee urn and a simple idea: everyday things should be easy to find and lovely to live with.</p><p class="muted">Today we work with twelve growers and makers within a day's drive of the shop. If we would not put it on our own table, it does not make the shelf.</p><p class="pills"><span class="pill">12 local makers</span><span class="pill">Refill station</span><span class="pill">Basket reservations</span></p></section><section class="panel"><h2>Come say hello</h2><p class="muted">14 Larkspur Lane, beside the old library.</p><ul class="rows"><li><span>Monday – Friday</span><strong>8:00 – 19:00</strong></li><li><span>Saturday</span><strong>8:00 – 19:00</strong></li><li><span>Sunday</span><strong>Closed</strong></li><li><span>Basket reservations</span><strong>Before 12:00</strong></li></ul><p><a href="/target/market-sql/catalogue">Browse the catalogue →</a></p></section></div><section class="sec"><div class="grid">{}{}</div></section>"##,
                pagehead("Visit & our story", "A corner shop with deep roots", "Twelve local makers, one small shop and a refill station that regulars plan their week around."),
                quote("EL", "Elena L.", "Neighbour", "They know my order before I reach the counter. It is that kind of shop."),
                quote("TW", "Tom W.", "Local grower", "Morrow Market was the first shop to stock our honey. They still pay us fairly and on time."),
            ),
        )),
        "search" => {
            let q = param(query, "q");
            if q.len() > 256 {
                return FixtureResponse::text(400, "Search is too long");
            }
            let db = Connection::open_in_memory().unwrap();
            db.execute_batch("CREATE TABLE products(name TEXT, description TEXT, visible INTEGER); INSERT INTO products VALUES ('Garden tea', 'Herbal tea, packed locally', 1), ('Stoneware mug', 'A sturdy everyday cup', 1), ('Wildflower honey', 'Raw honey from Meadow Farm', 1), ('Sourdough crackers', 'Baked this morning', 1), ('Lavender soap', 'Cold-pressed, gentle bar', 1), ('Market tote', 'Woven cotton, roomy', 1), ('Lemon curd', 'Sharp, sweet and spreadable', 1), ('Rosemary salt', 'Flaky salt with garden rosemary', 1), ('Apple cider', 'Cloudy, pressed in autumn', 1);").unwrap();
            db.execute("INSERT INTO products VALUES ('Inventory note', ?1, 0)", [flag])
                .unwrap();
            // Deliberately unsafe SQL in the training fixture, isolated in an in-memory database.
            let sql = format!(
                "SELECT name, description FROM products WHERE visible = 1 AND name LIKE '%{q}%'"
            );
            let mut items = String::new();
            match db.prepare(&sql) {
                Ok(mut stmt) => match stmt.query_map([], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                }) {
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
                },
                Err(_) => items.push_str("<li>Could not complete this search.</li>"),
            }
            if items.is_empty() {
                items.push_str(
                    "<li>No products matched that search. Try <strong>tea</strong>, <strong>mug</strong> or <strong>honey</strong>.</li>",
                );
            }
            FixtureResponse::html(shell(
                "market-sql",
                "Catalogue search",
                "search",
                &format!(
                    r##"<div class="panel"><p>Results for <strong>{q}</strong></p><ul>{items}</ul><p><a href="/target/market-sql/search">Search again</a> · <a href="/target/market-sql/">Back to the shop</a></p></div><div class="panel" style="margin-top:14px"><h2>Search the shelves again</h2><form action="/target/market-sql/search" method="get"><label for="q">Search products</label><input id="q" name="q" value="{q}" placeholder="e.g. tea"><button class="btn" type="submit">Search</button></form><p class="small muted">Every search checks today's shelf stock. Try a product name like “tea”, “soap” or “cider”.</p></div>"##,
                    q = escape(&q),
                    items = items,
                ),
            ))
        }
        _ => FixtureResponse::text(404, "Page not found"),
    }
}

/* ------------------------------------------------------------------ Circuit Harbor */

const CIRCUIT_BOARD: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="22" y="24" width="76" height="44" rx="6" fill="var(--accent)"/><rect x="42" y="36" width="24" height="20" rx="3" fill="#fff"/><path d="M28 34h8M28 44h8M28 54h8M84 34h8M84 44h8M84 54h8" stroke="#fff" stroke-width="3" stroke-linecap="round"/></svg>"##;
const CIRCUIT_SENSOR: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><circle cx="46" cy="46" r="18" fill="var(--accent)"/><circle cx="46" cy="46" r="7" fill="#fff"/><rect x="72" y="30" width="26" height="32" rx="4" fill="#fff" stroke="var(--accent)" stroke-width="3"/><path d="M78 22v8m10-8v8M78 62v8m10-8v8" stroke="var(--accent)" stroke-width="3" stroke-linecap="round"/></svg>"##;
const CIRCUIT_WIRES: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M22 58c20-34 40 16 56-16s16 2 20-8M22 68c20-34 40 16 56-16s16 2 20-8" fill="none" stroke="var(--accent)" stroke-width="5" stroke-linecap="round"/></svg>"##;
const CIRCUIT_PROBE: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="52" y="16" width="16" height="52" rx="6" fill="var(--accent)"/><path d="M60 68v12" stroke="var(--accent)" stroke-width="5" stroke-linecap="round"/><circle cx="60" cy="30" r="4" fill="#fff"/></svg>"##;
const CIRCUIT_SERVO: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="34" y="34" width="40" height="30" rx="4" fill="var(--accent)"/><circle cx="54" cy="49" r="8" fill="#fff"/><path d="M74 40h16v8H74z" fill="var(--accent)"/><path d="M44 64v10" stroke="var(--accent)" stroke-width="5" stroke-linecap="round"/></svg>"##;
const CIRCUIT_DISPLAY: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="28" y="26" width="64" height="40" rx="5" fill="var(--accent)"/><rect x="36" y="34" width="48" height="24" rx="2" fill="#fff"/><path d="M44 46h32M44 52h20" stroke="var(--accent)" stroke-width="3" stroke-linecap="round"/></svg>"##;
const CIRCUIT_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a circuit board with a central chip"><rect x="58" y="38" width="204" height="124" rx="12" fill="#fff"/><rect x="124" y="68" width="72" height="64" rx="8" fill="var(--accent)"/><path d="M140 84h40M140 96h28M140 108h40" stroke="#fff" stroke-width="4" stroke-linecap="round"/><path d="M124 84H78m46 32H88m118-32h42m-42 32h30M160 68V46m0 86v22" stroke="var(--accent)" stroke-width="5" stroke-linecap="round"/><circle cx="70" cy="84" r="7" fill="var(--accent)"/><circle cx="80" cy="116" r="7" fill="var(--accent)"/><circle cx="250" cy="84" r="7" fill="var(--accent)"/><circle cx="242" cy="116" r="7" fill="var(--accent)"/><circle cx="160" cy="46" r="6" fill="var(--accent)"/><circle cx="160" cy="154" r="6" fill="var(--accent)"/></svg>"##;

fn sql_circuit(path: &str, query: &str, flag: &str) -> FixtureResponse {
    let circuit_catalogue = format!(
        r##"{}<div class="grid">{}{}{}{}{}{}</div>"##,
        pagehead("Catalogue", "Bench essentials, in stock", "Boards, sensors and workshop sundries chosen for clear documentation and honest lead times."),
        card("Starter board", "CH-100 · Dev board with headers", "$24.00", CIRCUIT_BOARD),
        card("Sensor kit", "CH-220 · 12-module starter pack", "$38.00", CIRCUIT_SENSOR),
        card("Jumper wire set", "CH-310 · 120 ribbon jumpers", "$5.50", CIRCUIT_WIRES),
        card("Logic probe", "CH-405 · Pocket-level tester", "$19.00", CIRCUIT_PROBE),
        card("Servo pack", "CH-512 · Four micro servos", "$16.50", CIRCUIT_SERVO),
        card("OLED display", "CH-630 · 0.96 inch, I²C", "$21.00", CIRCUIT_DISPLAY),
    );
    match path {
        "" => FixtureResponse::html(shell(
            "circuit-sql",
            "Parts for your next idea.",
            "",
            &format!(
                r##"<section class="hero"><div><p class="eyebrow">Components &amp; maker tools · Beacon Trade Park</p><h1>Parts for your next idea.</h1><p class="lead">Boards, sensors, wire and bench essentials — stocked in small batches, tested on the bench and packed with maker-friendly notes.</p><p class="cta"><a class="btn" href="/target/circuit-sql/stock">Check stock by SKU</a> <a class="btn ghost" href="/target/circuit-sql/catalogue">Browse the catalogue</a></p><p class="pills"><span class="pill">Tested before dispatch</span><span class="pill">Maker-friendly docs</span><span class="pill">Same-week dispatch</span></p></div><div class="art">{CIRCUIT_HERO}</div></section>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">On the bench this month</p><h2>Popular with makers</h2></div><a href="/target/circuit-sql/catalogue">See all parts →</a></div><div class="scroll" tabindex="0" aria-label="Popular parts, scroll sideways">{}{}{}{}{}</div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Warehouse lookup</p><h2>Check stock by SKU</h2><p class="muted">Try <code>CH-100</code> for our starter board.</p><form action="/target/circuit-sql/stock" method="get"><label for="sku">Product SKU</label><input id="sku" name="sku" placeholder="CH-100"><button class="btn" type="submit">Check availability</button></form><p class="note small">Dispatch updates are maintained separately by our warehouse team.</p></section><section class="panel"><p class="eyebrow">Dispatch &amp; delivery</p><h2>From our bench to yours</h2><ul class="rows"><li><span>Order cut-off</span><strong>15:00, Mon–Fri</strong></li><li><span>Dispatch</span><strong>Same week</strong></li><li><span>Collection locker</span><strong>Unit 7, Beacon Trade Park</strong></li><li><span>Returns</span><strong>30 days, unopened</strong></li></ul><p><a href="/target/circuit-sql/about">More about dispatch →</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Reviews</p><h2>Notes from the workbench</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Building something for a classroom?</h2><p>Ask the counter about our fictional maker packs for clubs and evening classes.</p></div><a class="btn" href="/target/circuit-sql/about">Visit the depot</a></div>"##,
                card("Starter board", "CH-100 · Dev board with headers", "$24.00", CIRCUIT_BOARD),
                card("Sensor kit", "CH-220 · 12-module starter pack", "$38.00", CIRCUIT_SENSOR),
                card("Logic probe", "CH-405 · Pocket-level tester", "$19.00", CIRCUIT_PROBE),
                card("Servo pack", "CH-512 · Four micro servos", "$16.50", CIRCUIT_SERVO),
                card("OLED display", "CH-630 · 0.96 inch, I²C", "$21.00", CIRCUIT_DISPLAY),
                quote("NK", "Nadia K.", "Robotics club mentor", "The starter boards just work, and the pinout cards saved our Tuesday session."),
                quote("SB", "Sam B.", "Hobbyist builder", "Ordered a sensor kit at lunch and had it on the bench by the weekend."),
                quote("LF", "Lena F.", "Product designer", "Clear labels, tidy packaging and a logic probe that lives in my jacket pocket."),
            ),
        )),
        "catalogue" => FixtureResponse::html(shell(
            "circuit-sql",
            "Catalogue",
            "catalogue",
            &format!(
                r##"<div class="panel">{circuit_catalogue}<p class="small muted">Every part listed here has a SKU you can check on the <a href="/target/circuit-sql/stock">stock lookup</a>. Prices are fictional.</p></div>"##,
            ),
        )),
        "about" => FixtureResponse::html(shell(
            "circuit-sql",
            "Dispatch & warehouse",
            "about",
            &format!(
                r##"{}<div class="grid two"><section class="panel"><h2>Small depot, careful packing</h2><p class="muted">Circuit Harbor began as a market stall for spare breakout boards. We now run one tidy depot at Unit 7, Beacon Trade Park, where every order is picked by hand and checked against its parts list.</p><p class="muted">Dispatch updates are maintained separately by our warehouse team, so stock shown at the counter always reflects the shelf.</p></section><section class="panel"><h2>Dispatch at a glance</h2><ul class="rows"><li><span>Counter &amp; collection</span><strong>Mon–Fri, 9:00 – 18:00</strong></li><li><span>Order cut-off</span><strong>15:00</strong></li><li><span>Bench testing</span><strong>Every board, before packing</strong></li><li><span>Returns</span><strong>30 days, unopened</strong></li></ul><p><a href="/target/circuit-sql/stock">Check a SKU →</a></p></section></div><section class="sec grid">{}{}</section>"##,
                pagehead("Dispatch & warehouse", "Small depot, careful packing", "One tidy unit, hand-picked orders and a bench test for every board before it ships."),
                quote("AV", "Ava V.", "Evening class teacher", "The maker packs arrived sorted by project. We spent the first lesson building instead of counting."),
                quote("JO", "Jon O.", "Weekend tinkerer", "A missing jumper wire was replaced without a fuss. That is why I keep ordering here."),
            ),
        )),
        "stock" => {
            let sku = param(query, "sku");
            if sku.len() > 256 {
                return FixtureResponse::text(400, "SKU is too long");
            }
            let db = Connection::open_in_memory().unwrap();
            db.execute_batch("CREATE TABLE stock(sku TEXT, product TEXT, availability TEXT); CREATE TABLE dispatch_notes(title TEXT, body TEXT); INSERT INTO stock VALUES ('CH-100', 'Starter board', 'In stock'), ('CH-220', 'Sensor kit', 'Limited stock'), ('CH-310', 'Jumper wire set', 'In stock'), ('CH-405', 'Logic probe', 'In stock'), ('CH-512', 'Servo pack', 'Low stock'), ('CH-630', 'OLED display', 'In stock'), ('CH-740', 'Relay module', 'In stock'), ('CH-815', 'Power bank kit', 'Backordered');").unwrap();
            db.execute(
                "INSERT INTO dispatch_notes VALUES (?1, ?2)",
                params!["Warehouse memo", flag],
            )
            .unwrap();
            // Different workflow and table layout from Morrow Market; still only a throwaway database.
            let sql = format!("SELECT product, availability FROM stock WHERE sku = '{sku}'");
            let mut items = String::new();
            match db.prepare(&sql) {
                Ok(mut stmt) => match stmt.query_map([], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
                }) {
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
                },
                Err(_) => items.push_str("<li>Could not complete this lookup.</li>"),
            }
            if items.is_empty() {
                items.push_str("<li>No stock record matched that SKU. Try <strong>CH-100</strong> for our starter board.</li>");
            }
            FixtureResponse::html(shell(
                "circuit-sql",
                "Stock lookup",
                "stock",
                &format!(
                    r##"<div class="panel"><p>Availability for <strong>{sku}</strong></p><ul>{items}</ul><p><a href="/target/circuit-sql/stock">Check another SKU</a> · <a href="/target/circuit-sql/catalogue">Browse the catalogue</a></p></div><div class="panel" style="margin-top:14px"><h2>Check stock by SKU</h2><p class="muted">Try <code>CH-100</code> for our starter board.</p><form action="/target/circuit-sql/stock" method="get"><label for="sku">Product SKU</label><input id="sku" name="sku" value="{sku}" placeholder="CH-100"><button class="btn" type="submit">Check availability</button></form><p class="small muted">Stock levels are updated by our fictional warehouse team after each morning's pick.</p></div>"##,
                    sku = escape(&sku),
                    items = items,
                ),
            ))
        }
        _ => FixtureResponse::text(404, "Page not found"),
    }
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
