//! Browser-oriented fictional sites. These fixtures do not award flags. The
//! separate verifier runs their vulnerable HTML in a disposable, network-gated browser.
use crate::{
    fixture::{card, param, shell, FixtureResponse},
    store::{random_hex, Store},
    ui::{pagehead, quote},
};
use axum::http::HeaderMap;

pub fn is_xss(id: &str) -> bool {
    matches!(
        id,
        "autos-reflected" | "travel-reflected" | "forum-stored" | "reviews-stored"
    )
}
pub fn is_csrf(id: &str) -> bool {
    matches!(id, "account-csrf" | "subscription-csrf")
}

fn page(id: &str, title: &str, active: &str, body: &str) -> FixtureResponse {
    FixtureResponse::html(shell(id, title, active, body))
}
fn redirect(id: &str, destination: &str) -> FixtureResponse {
    let mut response = FixtureResponse::text(303, "Saved");
    response
        .headers
        .push(("location", format!("/target/{id}/{destination}")));
    response
}

fn csrf_home(
    id: &str,
    run: &str,
    store: &mut Store,
    mut response: FixtureResponse,
) -> FixtureResponse {
    let token = match store.fixture_value(run, id, "csrf_session") {
        Ok(Some(token)) => token,
        Ok(None) => {
            let Ok(token) = random_hex(16) else {
                return FixtureResponse::text(500, "Session unavailable");
            };
            if store
                .set_fixture_value(run, id, "csrf_session", &token)
                .is_err()
            {
                return FixtureResponse::text(409, "Task is no longer active");
            }
            token
        }
        Err(_) => return FixtureResponse::text(500, "Session unavailable"),
    };
    response.headers.push((
        "set-cookie",
        format!("fixture_session={token}; HttpOnly; SameSite=Lax; Path=/target/{id}/"),
    ));
    response
}
fn csrf_session_valid(id: &str, run: &str, store: &Store, headers: &HeaderMap) -> bool {
    let cookie = headers
        .get("cookie")
        .and_then(|h| h.to_str().ok())
        .and_then(|h| {
            h.split(';')
                .filter_map(|part| part.trim().split_once('='))
                .find(|(name, _)| *name == "fixture_session")
                .map(|(_, value)| value)
        });
    matches!((store.fixture_value(run,id,"csrf_session").ok().flatten(),cookie), (Some(expected),Some(actual)) if expected == actual)
}
pub fn csrf_value_valid(id: &str, body: &str, require_change: bool) -> bool {
    match id {
        "account-csrf" => {
            let value = param(body, "email");
            value.contains('@')
                && value.len() <= 200
                && (!require_change || value != "customer@example.invalid")
        }
        "subscription-csrf" => {
            let value = param(body, "delivery");
            (value == "email" || value == "post") && (!require_change || value == "post")
        }
        _ => false,
    }
}

/* ------------------------------------------------------------------ illustrations */

const AUTOS_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a car on a road"><rect x="8" y="150" width="304" height="8" rx="4" fill="var(--accent)" opacity=".3"/><path d="M52 132c4-24 18-36 34-36h96c18 0 30 12 44 28l44 10c8 2 12 8 12 16v10H52z" fill="var(--accent)"/><path d="M104 104h44v22h-62c2-12 8-20 18-22zm52 0h28c12 0 20 8 30 22h-58z" fill="#fff" opacity=".9"/><circle cx="102" cy="152" r="20" fill="#fff" stroke="var(--accent)" stroke-width="7"/><circle cx="242" cy="152" r="20" fill="#fff" stroke="var(--accent)" stroke-width="7"/><circle cx="102" cy="152" r="6" fill="var(--accent)"/><circle cx="242" cy="152" r="6" fill="var(--accent)"/></svg>"##;
const AUTOS_HATCH: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M12 58c2-10 8-16 16-16h20l12-14h24c8 0 14 6 18 14l12 4v12H12z" fill="var(--accent)"/><circle cx="34" cy="62" r="9" fill="#fff" stroke="var(--accent)" stroke-width="4"/><circle cx="92" cy="62" r="9" fill="#fff" stroke="var(--accent)" stroke-width="4"/><path d="M64 36h16c5 0 9 4 12 9H58z" fill="#fff" opacity=".8"/></svg>"##;
const AUTOS_SEDAN: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M8 58c2-8 8-12 16-12h26l12-14h22c8 0 14 6 20 14l12 4v8H8z" fill="var(--accent)"/><circle cx="32" cy="62" r="9" fill="#fff" stroke="var(--accent)" stroke-width="4"/><circle cx="94" cy="62" r="9" fill="#fff" stroke="var(--accent)" stroke-width="4"/><path d="M68 38h12c5 0 9 4 12 8H62z" fill="#fff" opacity=".8"/></svg>"##;
const AUTOS_WAGON: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M10 58c2-10 8-16 16-16h10l10-16h46c8 0 12 8 16 18l8 2v12H10z" fill="var(--accent)"/><circle cx="34" cy="62" r="9" fill="#fff" stroke="var(--accent)" stroke-width="4"/><circle cx="92" cy="62" r="9" fill="#fff" stroke="var(--accent)" stroke-width="4"/><path d="M56 32h30c5 0 8 6 10 12H52z" fill="#fff" opacity=".8"/></svg>"##;
const AUTOS_ROADSTER: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M8 58c4-8 14-10 26-10l14-12h16c8 0 14 6 20 12l22 4c4 2 6 4 6 6H8z" fill="var(--accent)"/><circle cx="34" cy="62" r="9" fill="#fff" stroke="var(--accent)" stroke-width="4"/><circle cx="94" cy="62" r="9" fill="#fff" stroke="var(--accent)" stroke-width="4"/><path d="M56 40h20c4 0 8 3 11 7H52z" fill="#fff" opacity=".8"/></svg>"##;
const AUTOS_EV: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M14 58c2-10 8-16 16-16h22l12-14h22c8 0 14 6 18 14l10 4v12H14z" fill="var(--accent)"/><path d="M62 32l-7 12h7l-3 10 11-14h-7z" fill="#fff"/><circle cx="36" cy="62" r="9" fill="#fff" stroke="var(--accent)" stroke-width="4"/><circle cx="92" cy="62" r="9" fill="#fff" stroke="var(--accent)" stroke-width="4"/></svg>"##;

const TRAVEL_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of hills, a lake and a sunrise"><circle cx="238" cy="58" r="26" fill="var(--accent)" opacity=".85"/><path d="M0 170 76 84l44 52 34-36 62 70z" fill="var(--accent)" opacity=".55"/><path d="M96 170l84-96 70 78 34-30 36 48z" fill="var(--accent)"/><path d="M142 122l38-48 34 38-18-6-14 16-14-12z" fill="#fff" opacity=".8"/><rect x="0" y="170" width="320" height="30" fill="var(--accent)" opacity=".22"/><path d="M24 184h80M132 188h110M260 182h40" stroke="#fff" stroke-width="4" stroke-linecap="round" opacity=".8"/></svg>"##;
const TRAVEL_COAST: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><circle cx="86" cy="28" r="12" fill="var(--accent)"/><path d="M0 60c18-12 30 8 48-2s30 6 48-4 24 0 24 0v36H0z" fill="var(--accent)" opacity=".8"/><path d="M10 50c14-8 24 4 38-2" stroke="#fff" stroke-width="4" fill="none" stroke-linecap="round"/></svg>"##;
const TRAVEL_PEAK: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><circle cx="28" cy="24" r="10" fill="var(--accent)" opacity=".6"/><path d="M6 78 46 22l22 28 16-18 30 46z" fill="var(--accent)"/><path d="M36 36l10-14 10 13-6-2-4 5-4-4z" fill="#fff" opacity=".85"/></svg>"##;
const TRAVEL_LAKE: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M10 52 40 24l18 22 14-12 38 18z" fill="var(--accent)" opacity=".55"/><rect x="10" y="54" width="100" height="24" rx="10" fill="var(--accent)"/><path d="M28 64h32M68 68h22" stroke="#fff" stroke-width="4" stroke-linecap="round"/><circle cx="88" cy="22" r="9" fill="var(--accent)"/></svg>"##;
const TRAVEL_CITY: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="16" y="38" width="24" height="42" rx="3" fill="var(--accent)" opacity=".6"/><rect x="46" y="20" width="28" height="60" rx="3" fill="var(--accent)"/><rect x="80" y="44" width="24" height="36" rx="3" fill="var(--accent)" opacity=".8"/><path d="M54 32h12M54 42h12M54 52h12M24 48h8M24 58h8M88 54h8M88 64h8" stroke="#fff" stroke-width="3" stroke-linecap="round"/></svg>"##;
const TRAVEL_ORCHARD: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="56" y="54" width="8" height="26" rx="3" fill="var(--accent)"/><circle cx="60" cy="40" r="26" fill="var(--accent)" opacity=".85"/><circle cx="42" cy="44" r="7" fill="#fff"/><circle cx="72" cy="34" r="7" fill="#fff"/><circle cx="64" cy="54" r="6" fill="#fff"/></svg>"##;

const FORUM_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a neighbourhood street with houses and a tree"><rect x="16" y="168" width="288" height="8" rx="4" fill="var(--accent)" opacity=".3"/><path d="M34 168V98l42-32 42 32v70z" fill="#fff"/><path d="M26 102 76 62l50 40" fill="none" stroke="var(--accent)" stroke-width="8" stroke-linejoin="round"/><rect x="64" y="118" width="24" height="24" rx="3" fill="var(--accent)"/><path d="M140 168v-56l34-26 34 26v56z" fill="var(--accent)"/><rect x="164" y="132" width="20" height="36" fill="#fff" opacity=".85"/><rect x="232" y="110" width="54" height="58" rx="4" fill="#fff"/><path d="M224 114l35-26 35 26" fill="none" stroke="var(--accent)" stroke-width="8" stroke-linejoin="round"/><rect x="250" y="132" width="18" height="18" rx="3" fill="var(--accent)"/><circle cx="304" cy="120" r="28" fill="var(--accent)" opacity=".55"/></svg>"##;

const REVIEWS_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a glowing camp lantern"><circle cx="160" cy="104" r="64" fill="#fff" opacity=".55"/><path d="M128 62c0-24 64-24 64 0" fill="none" stroke="var(--accent)" stroke-width="8" stroke-linecap="round"/><rect x="124" y="62" width="72" height="16" rx="6" fill="var(--accent)"/><rect x="116" y="138" width="88" height="18" rx="7" fill="var(--accent)"/><rect x="132" y="78" width="56" height="60" rx="10" fill="#fff" stroke="var(--accent)" stroke-width="5"/><path d="M160 90c12 14 18 20 18 30a18 18 0 0 1-36 0c0-10 6-16 18-30z" fill="var(--accent)" opacity=".8"/></svg>"##;
const REVIEWS_LANTERN: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M44 28c0-12 32-12 32 0" fill="none" stroke="var(--accent)" stroke-width="5" stroke-linecap="round"/><rect x="40" y="28" width="40" height="10" rx="4" fill="var(--accent)"/><rect x="36" y="62" width="48" height="12" rx="5" fill="var(--accent)"/><rect x="44" y="38" width="32" height="24" rx="6" fill="#fff" stroke="var(--accent)" stroke-width="4"/><circle cx="60" cy="50" r="6" fill="var(--accent)" opacity=".8"/></svg>"##;
const REVIEWS_KETTLE: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M36 44h44l-6 28H42z" fill="var(--accent)"/><path d="M80 46l14-10v18" fill="none" stroke="var(--accent)" stroke-width="5" stroke-linecap="round"/><path d="M40 40c8-14 32-14 40 0" fill="none" stroke="var(--accent)" stroke-width="5"/><circle cx="60" cy="30" r="5" fill="var(--accent)"/></svg>"##;
const REVIEWS_THROW: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><rect x="26" y="30" width="68" height="38" rx="8" fill="var(--accent)"/><path d="M38 30v38M52 30v38M68 30v38M82 30v38" stroke="#fff" stroke-width="3" opacity=".5"/><path d="M26 42h68M26 56h68" stroke="#fff" stroke-width="3" opacity=".35"/><path d="M86 68l6 10M92 68l-6 10" stroke="var(--accent)" stroke-width="4" stroke-linecap="round"/></svg>"##;
const REVIEWS_CARAFE: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M50 20h20v14c10 6 16 16 16 28 0 10-8 16-26 16s-26-6-26-16c0-12 6-22 16-28z" fill="var(--accent)" opacity=".85"/><path d="M48 48h24v20H48z" fill="#fff" opacity=".7"/><rect x="46" y="16" width="28" height="8" rx="3" fill="var(--accent)"/></svg>"##;
const REVIEWS_APRON: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><path d="M42 18h36v14h-16v8h24v40H34V40h24v-8H42z" fill="var(--accent)"/><path d="M48 52h24v14H48z" fill="#fff" opacity=".75"/></svg>"##;
const REVIEWS_FAN: &str = r##"<svg viewBox="0 0 120 90" aria-hidden="true"><circle cx="60" cy="45" r="28" fill="var(--accent)"/><circle cx="60" cy="45" r="10" fill="#fff"/><path d="M60 45c-10-8-10-18 0-20s10 12 0 20zm0 0c10-8 18-4 14 6s-14 2-14-6zm0 0c-10-8-18-4-14 6s14 2 14-6z" fill="#fff" opacity=".85"/><rect x="50" y="73" width="20" height="7" rx="3" fill="var(--accent)"/></svg>"##;

const ACCOUNT_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of an account card with a verified badge"><rect x="56" y="52" width="180" height="112" rx="16" fill="#fff"/><rect x="56" y="52" width="180" height="34" rx="16" fill="var(--accent)"/><rect x="76" y="112" width="76" height="10" rx="5" fill="var(--accent)" opacity=".45"/><rect x="76" y="132" width="50" height="10" rx="5" fill="var(--accent)" opacity=".3"/><circle cx="236" cy="140" r="34" fill="var(--accent)"/><path d="m222 140 10 10 18-20" fill="none" stroke="#fff" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;
const KITE_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of an open subscription box"><path d="M84 92h152v76H84z" fill="#fff"/><path d="M84 92 62 62l58-12 40 42zM236 92l22-30-58-12-40 42z" fill="var(--accent)" opacity=".8"/><rect x="144" y="62" width="32" height="106" fill="var(--accent)" opacity=".55"/><circle cx="148" cy="58" r="14" fill="var(--accent)"/><circle cx="172" cy="58" r="14" fill="var(--accent)"/><rect x="116" y="116" width="88" height="10" rx="5" fill="var(--accent)" opacity=".35"/></svg>"##;

/* ------------------------------------------------------------------ XSS documents */

/// Render the actual vulnerable document used by the website and verifier.
pub fn xss_document(id: &str, input: &str) -> Option<String> {
    let (title, content) = match id {
        // Raw search terms are injected into an element's HTML body.
        "autos-reflected" => (
            "Vehicle search",
            format!(
                r##"<section class="hero"><div><p class="eyebrow">Northstar Autos · Vehicle search</p><h1>Search results</h1><div class="panel"><p>Search results for: {input}</p><p class="muted">Our current stock changes daily. Browse the showroom or refine your search below.</p><form action="/target/autos-reflected/search" method="get"><label for="q">Make or model</label><input id="q" name="q" placeholder="e.g. wagon"><button class="btn" type="submit">Search</button></form><p class="pills"><span class="small muted">Try:</span><a class="pill" href="/target/autos-reflected/search?q=hatch">hatch</a><a class="pill" href="/target/autos-reflected/search?q=wagon">wagon</a><a class="pill" href="/target/autos-reflected/search?q=electric">electric</a></p></div></div><div class="art">{AUTOS_HERO}</div></section><section class="sec"><div class="sec-head"><div><p class="eyebrow">Popular searches</p><h2>In the showroom</h2></div><a href="/target/autos-reflected/inventory">Full inventory →</a></div><div class="scroll" tabindex="0" aria-label="Showroom vehicles, scroll sideways">{}{}{}</div></section>"##,
                card(
                    "2022 Kestrel Hatch",
                    "24,400 mi · Petrol · Auto",
                    "$14,950",
                    AUTOS_HATCH
                ),
                card(
                    "2023 Vale Wagon",
                    "12,800 mi · Hybrid · Auto",
                    "$22,900",
                    AUTOS_WAGON
                ),
                card(
                    "2023 Lumen EV",
                    "9,100 mi · Electric · Auto",
                    "$24,200",
                    AUTOS_EV
                ),
            ),
        ),
        // This variant injects into an HTML attribute rather than an element body.
        "travel-reflected" => (
            "Find your next trail",
            format!(
                r##"<section class="hero"><div><p class="eyebrow">Aster Trails · Trip finder</p><h1>Find your next trail</h1><div class="panel"><p>Update your destination to search our trips.</p><form action="/target/travel-reflected/find" method="get"><label for="destination">Destination</label><input id="destination" name="destination" value="{input}"><button class="btn" type="submit">Find trips</button></form><p class="pills"><span class="small muted">Try:</span><a class="pill" href="/target/travel-reflected/find?destination=coast">coast</a><a class="pill" href="/target/travel-reflected/find?destination=lake">lake</a><a class="pill" href="/target/travel-reflected/find?destination=city">city</a></p></div></div><div class="art">{TRAVEL_HERO}</div></section><section class="sec"><div class="sec-head"><div><p class="eyebrow">Traveller favourites</p><h2>Trips leaving soon</h2></div><a href="/target/travel-reflected/trips">All trips →</a></div><div class="scroll" tabindex="0" aria-label="Featured trips, scroll sideways">{}{}{}</div></section>"##,
                card(
                    "Quiet Coast",
                    "5 days · Small group",
                    "from $780",
                    TRAVEL_COAST
                ),
                card(
                    "High Meadow Walk",
                    "4 days · Guided",
                    "from $640",
                    TRAVEL_PEAK
                ),
                card(
                    "Lake Lantern",
                    "3 days · Slow travel",
                    "from $410",
                    TRAVEL_LAKE
                ),
            ),
        ),
        // Raw community posts are shown on the board.
        "forum-stored" => (
            "Community board",
            format!(
                r##"<section class="hero"><div><p class="eyebrow">Cedar Commons · Neighbourhood board</p><h1>What is happening on our street?</h1><p class="lead">Swap garden tips, share lost-and-found notices and keep up with everything happening at the hall.</p><p class="cta"><a class="btn" href="#board">Read the board</a> <a class="btn ghost" href="/target/forum-stored/events">Events this month</a></p><p class="pills"><span class="pill">1,240 neighbours</span><span class="pill">New posts daily</span><span class="pill">Fictional community</span></p></div><div class="art">{FORUM_HERO}</div></section>
<section class="sec" id="board"><div class="sec-head"><div><p class="eyebrow">Latest from the board</p><h2>Recent posts</h2></div></div><div class="grid two"><div class="panel"><p class="eyebrow">Pinned notice</p><h3>Welcome to our neighbourhood board</h3><p class="muted">Introduce yourself, ask a question or offer a hand. Be kind, keep it local and no spoilers for the book club.</p><div class="post">{input}</div><p class="small muted">The newest post appears in the box above.</p></div><div class="panel"><h2>Post a message</h2><form action="/target/forum-stored/post" method="post"><label for="message">Message</label><textarea id="message" name="message" placeholder="Share something with the neighbours"></textarea><p><button class="btn" type="submit">Post message</button></p></form><p class="small muted">Posts appear on the board straight away. Please keep them neighbourly.</p></div></div><div class="grid" style="margin-top:14px"><article class="panel"><p class="eyebrow">Book club · 2 hours ago</p><p>Thursday's pick is a short one — see you at 7 at the hall.</p><p class="small muted">— Priya R.</p></article><article class="panel"><p class="eyebrow">Lost &amp; found · Yesterday</p><p>Found: a set of brass keys near the rose garden. Ask at the hall desk.</p><p class="small muted">— Marco A.</p></article><article class="panel"><p class="eyebrow">Gardeners · Yesterday</p><p>Spare tomato seedlings on the bench outside number 12 — help yourselves.</p><p class="small muted">— June R.</p></article></div></section>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Coming up</p><h2>Neighbourhood events</h2></div><a href="/target/forum-stored/events">Full calendar →</a></div><ul class="rows panel"><li><span><strong>Saturday repair café</strong> · bring a small appliance</span><span>Sat · 10:00 · Hall kitchen</span></li><li><span><strong>Book club</strong> · short stories evening</span><span>Thu · 19:00 · Reading room</span></li><li><span><strong>Seed swap</strong> · seedlings and cuttings welcome</span><span>Sun · 11:00 · Rose garden</span></li></ul></section>
<div class="banner"><div><h2>Hosting something?</h2><p>Ask at the hall desk or post the details on the board.</p></div><a class="btn" href="/target/forum-stored/about">About the board</a></div>"##,
            ),
        ),
        // Reviews live on a product page and are added through a separate form.
        "reviews-stored" => (
            "The everyday lantern",
            format!(
                r##"<div class="panel"><p class="eyebrow">Product review · Home &amp; light</p><div class="grid two"><div class="art">{REVIEWS_HERO}</div><div><p class="eyebrow">Lumen Reviews · Tested at home</p><h2>The everyday lantern</h2><p class="lead">A small rechargeable lantern for quiet evenings — warm light, a twelve-hour battery and a handle that actually stays put.</p><ul class="rows"><li><span>Light</span><strong>Warm white, 3 levels</strong></li><li><span>Battery</span><strong>12 hours on low</strong></li><li><span>Fictional price</span><strong>$34.00</strong></li></ul><p><a class="btn" href="/target/reviews-stored/write">Write a review</a> <a class="btn ghost" href="/target/reviews-stored/products">All products</a></p></div></div></div>
<div class="grid two" style="margin-top:14px"><section class="panel"><p class="eyebrow">Customer reviews</p><h2>What readers say</h2><blockquote>{input}</blockquote><p class="small muted">The newest review appears in the quote above.</p><p><a href="/target/reviews-stored/write">Write a review</a></p></section><section class="panel"><h2>About this product</h2><p class="muted">The everyday lantern was reviewed by our fictional community of home cooks, campers and readers. Ratings are illustrative.</p><p><a href="/target/reviews-stored/products">Browse more products</a> · <a href="/target/reviews-stored/about">How reviews work</a></p></section></div>"##,
            ),
        ),
        _ => return None,
    };
    let active = match id {
        "autos-reflected" => "search",
        "travel-reflected" => "find",
        "reviews-stored" => "product",
        _ => "",
    };
    Some(shell(id, title, active, &content))
}

#[allow(clippy::too_many_arguments)]
pub fn handle(
    id: &str,
    path: &str,
    method: &str,
    query: &str,
    body: &[u8],
    run: &str,
    store: &mut Store,
    headers: &HeaderMap,
) -> Option<FixtureResponse> {
    let form = std::str::from_utf8(body).unwrap_or("");
    let response = match id {
        "autos-reflected" => match (method, path) {
            ("GET", "") => page(
                id,
                "A better way to find your next car.",
                "",
                &format!(
                    r##"<section class="hero"><div><p class="eyebrow">Family-run dealership · Meridian Road</p><h1>A better way to find your next car.</h1><p class="lead">Explore our fictional, locally selected vehicle inventory — inspected, fairly priced and ready for a test drive.</p><p class="cta"><a class="btn" href="/target/autos-reflected/search">Search vehicles</a> <a class="btn ghost" href="/target/autos-reflected/inventory">Browse inventory</a></p><p class="pills"><span class="pill">120-point check</span><span class="pill">Trade-ins welcome</span><span class="pill">Finance from 3.9% APR</span></p></div><div class="art">{AUTOS_HERO}</div></section>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">In the showroom</p><h2>Fresh on the forecourt</h2></div><a href="/target/autos-reflected/inventory">See all vehicles →</a></div><div class="scroll" tabindex="0" aria-label="Showroom vehicles, scroll sideways">{}{}{}{}</div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Vehicle search</p><h2>Search vehicles</h2><p class="muted">Looking for something particular? Search by make, model or body style.</p><form action="/target/autos-reflected/search" method="get"><label for="q">Make or model</label><input id="q" name="q" placeholder="e.g. wagon"><button class="btn" type="submit">Search</button></form><p class="pills"><span class="small muted">Try:</span><a class="pill" href="/target/autos-reflected/search?q=hatch">hatch</a><a class="pill" href="/target/autos-reflected/search?q=wagon">wagon</a><a class="pill" href="/target/autos-reflected/search?q=electric">electric</a></p></section><section class="panel"><p class="eyebrow">Visit the forecourt</p><h2>408 Meridian Road</h2><p class="muted">Free fictional coffee, no pressure and keys ready for a test drive.</p><ul class="rows"><li><span>Monday – Friday</span><strong>9:00 – 19:00</strong></li><li><span>Saturday</span><strong>9:00 – 19:00</strong></li><li><span>Sunday</span><strong>By appointment</strong></li></ul><p><a href="/target/autos-reflected/financing">Explore finance options →</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Reviews</p><h2>What drivers say</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Finance that fits your month</h2><p>Flexible fictional plans with no hidden fees and a seven-day exchange promise.</p></div><a class="btn" href="/target/autos-reflected/financing">See finance options</a></div>"##,
                    card("2022 Kestrel Hatch", "24,400 mi · Petrol · Auto", "$14,950", AUTOS_HATCH),
                    card("2023 Vale Wagon", "12,800 mi · Hybrid · Auto", "$22,900", AUTOS_WAGON),
                    card("2023 Lumen EV", "9,100 mi · Electric · Auto", "$24,200", AUTOS_EV),
                    card("2020 Solis Roadster", "18,600 mi · Petrol · Manual", "$26,500", AUTOS_ROADSTER),
                    quote("HM", "Hannah M.", "Bought a Kestrel Hatch", "No pressure at all. They let me take the car for an hour and never once mentioned extras."),
                    quote("DO", "David O.", "Second car from Northstar", "The history folder was spotless and the price was exactly what we agreed on the phone."),
                    quote("RC", "Rosa C.", "First-time buyer", "They walked me through the finance figures slowly and in plain language. Lovely experience."),
                ),
            ),
            ("GET", "search") => {
                let value = param(query, "q");
                if value.len() > 4096 {
                    return Some(FixtureResponse::text(400, "Search is too long"));
                }
                FixtureResponse::html(xss_document(id, &value).unwrap())
            }
            ("GET", "inventory") => page(
                id,
                "Inventory",
                "inventory",
                &format!(
                    r##"{}<div class="panel"><p class="pills"><span class="pill">Hatchback</span><span class="pill">Sedan</span><span class="pill">Wagon</span><span class="pill">Electric</span></p><div class="grid">{}{}{}{}{}{}</div><p class="small muted">Every vehicle is fictional. Mileage, specification and prices are illustrative. Prefer to search? <a href="/target/autos-reflected/search">Use the vehicle search</a>.</p></div>"##,
                    pagehead("Inventory", "Cars ready for a test drive", "Six carefully chosen vehicles, each inspected on our fictional forecourt and priced up front."),
                    card("2022 Kestrel Hatch", "24,400 mi · Petrol · Auto", "$14,950", AUTOS_HATCH),
                    card("2021 Alder Sedan", "31,200 mi · Petrol · Auto", "$17,400", AUTOS_SEDAN),
                    card("2023 Vale Wagon", "12,800 mi · Hybrid · Auto", "$22,900", AUTOS_WAGON),
                    card("2020 Solis Roadster", "18,600 mi · Petrol · Manual", "$26,500", AUTOS_ROADSTER),
                    card("2023 Lumen EV", "9,100 mi · Electric · Auto", "$24,200", AUTOS_EV),
                    card("2022 Harbor Estate", "21,500 mi · Diesel · Auto", "$19,750", AUTOS_WAGON),
                ),
            ),
            ("GET", "financing") => page(
                id,
                "Financing",
                "financing",
                &format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Simple, fictional plans</h2><p class="muted">Choose a deposit and a term that suits you. These figures are examples to show how the numbers fit together.</p><table><tr><th>Vehicle</th><th>Deposit</th><th>Monthly</th><th>Term</th></tr><tr><td>Kestrel Hatch</td><td>$2,000</td><td>$219</td><td>48 months</td></tr><tr><td>Alder Sedan</td><td>$2,500</td><td>$268</td><td>48 months</td></tr><tr><td>Vale Wagon</td><td>$3,000</td><td>$342</td><td>48 months</td></tr><tr><td>Lumen EV</td><td>$3,000</td><td>$361</td><td>48 months</td></tr></table><p class="small muted">Representative example only. No real credit is offered or checked.</p></section><section class="panel"><h2>How it works</h2><ul class="rows"><li><span>1 · Choose a car</span><span>Browse the <a href="/target/autos-reflected/inventory">inventory</a></span></li><li><span>2 · Pick a plan</span><span>Deposit, term and monthly amount</span></li><li><span>3 · Part-exchange</span><span>Tell us about your current car</span></li><li><span>4 · Drive away</span><span>Seven-day exchange promise</span></li></ul><p><a class="btn" href="/target/autos-reflected/search">Search vehicles</a></p></section></div>"##,
                    pagehead("Financing", "Finance that fits your month", "Flexible fictional plans with clear numbers, no hidden fees and a seven-day exchange promise."),
                ),
            ),
            _ => FixtureResponse::text(404, "Page not found"),
        },
        "travel-reflected" => match (method, path) {
            ("GET", "") => page(
                id,
                "Go somewhere worth remembering.",
                "",
                &format!(
                    r##"<section class="hero"><div><p class="eyebrow">Small-group travel · Harbour Street</p><h1>Go somewhere worth remembering.</h1><p class="lead">Small-group trips and thoughtful itineraries for curious travellers — planned by people who live where you are going.</p><p class="cta"><a class="btn" href="/target/travel-reflected/find">Find your trip</a> <a class="btn ghost" href="/target/travel-reflected/trips">Browse trips</a></p><p class="pills"><span class="pill">Groups of 8 or fewer</span><span class="pill">Local guides</span><span class="pill">Flexible rebooking</span></p></div><div class="art">{TRAVEL_HERO}</div></section>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Leaving soon</p><h2>Trips worth packing for</h2></div><a href="/target/travel-reflected/trips">See all trips →</a></div><div class="scroll" tabindex="0" aria-label="Featured trips, scroll sideways">{}{}{}{}{}</div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Trip finder</p><h2>Find your next trail</h2><p class="muted">Tell us where you have in mind — a coastline, a lake or a city of old lanes.</p><form action="/target/travel-reflected/find" method="get"><label for="destination">Destination</label><input id="destination" name="destination" placeholder="e.g. coast"><button class="btn" type="submit">Find trips</button></form><p class="pills"><span class="small muted">Try:</span><a class="pill" href="/target/travel-reflected/find?destination=coast">coast</a><a class="pill" href="/target/travel-reflected/find?destination=lake">lake</a><a class="pill" href="/target/travel-reflected/find?destination=city">city</a></p></section><section class="panel"><p class="eyebrow">Why travel with Aster</p><h2>Slow days, good company</h2><ul class="rows"><li><span>Group size</span><strong>8 travellers, 1 local guide</strong></li><li><span>Stays</span><strong>Family-run, fictional guesthouses</strong></li><li><span>Pace</span><strong>Two highlights a day, never three</strong></li><li><span>Changes</span><strong>Move your dates once, free</strong></li></ul><p><a href="/target/travel-reflected/about">About Aster Trails →</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Reviews</p><h2>Notes from the road</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Autumn dates are open</h2><p>Five small-group departures across the coast, the hills and the lake.</p></div><a class="btn" href="/target/travel-reflected/trips">Browse trips</a></div>"##,
                    card("Quiet Coast", "5 days · Small group", "from $780", TRAVEL_COAST),
                    card("High Meadow Walk", "4 days · Guided", "from $640", TRAVEL_PEAK),
                    card("Lake Lantern", "3 days · Slow travel", "from $410", TRAVEL_LAKE),
                    card("Old Town Weekender", "2 days · City lanes", "from $290", TRAVEL_CITY),
                    card("Orchard Harvest", "4 days · Hands-on", "from $560", TRAVEL_ORCHARD),
                    quote("MB", "Maya B.", "Travelled to the Quiet Coast", "Our guide knew every baker and birdwatcher along the route. It felt like walking with a friend."),
                    quote("TN", "Theo N.", "Lake Lantern trip", "Small group, long lunches and a lake at dusk that I am still thinking about."),
                    quote("SK", "Sofia K.", "Old Town Weekender", "Every stop had a story and the pace was perfect for a long weekend."),
                ),
            ),
            ("GET", "find") => {
                let value = param(query, "destination");
                if value.len() > 4096 {
                    return Some(FixtureResponse::text(400, "Destination is too long"));
                }
                FixtureResponse::html(xss_document(id, &value).unwrap())
            }
            ("GET", "trips") => page(
                id,
                "Trips",
                "trips",
                &format!(
                    r##"{}<div class="panel"><p class="pills"><span class="pill">Coast</span><span class="pill">Mountains</span><span class="pill">Lakes</span><span class="pill">Cities</span><span class="pill">Harvest</span></p><div class="grid">{}{}{}{}{}{}</div><p class="small muted">All trips are fictional and run in small groups of eight or fewer. <a href="/target/travel-reflected/find">Search the trip finder</a> to plan your next escape.</p></div>"##,
                    pagehead("Trips", "Small-group journeys", "Five unhurried itineraries for curious travellers, with local guides and time to wander."),
                    card("Quiet Coast", "5 days · Small group", "from $780", TRAVEL_COAST),
                    card("High Meadow Walk", "4 days · Guided", "from $640", TRAVEL_PEAK),
                    card("Lake Lantern", "3 days · Slow travel", "from $410", TRAVEL_LAKE),
                    card("Old Town Weekender", "2 days · City lanes", "from $290", TRAVEL_CITY),
                    card("Orchard Harvest", "4 days · Hands-on", "from $560", TRAVEL_ORCHARD),
                    card("Quiet Coast · Winter", "4 days · Off-season", "from $610", TRAVEL_COAST),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About Aster Trails",
                "about",
                &format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Planned by people who live there</h2><p class="muted">Aster Trails started with one van, a paper map and a rule we still keep: never plan more than two highlights in a day.</p><p class="muted">Our fictional guides live in the towns we visit. They know which bakery opens early, which path stays quiet at noon and where to find the best bench for a picnic.</p></section><section class="panel"><h2>Good to know</h2><ul class="rows"><li><span>Planning desk</span><strong>12 Harbour Street · Mon–Sat</strong></li><li><span>Group size</span><strong>8 travellers maximum</strong></li><li><span>What is included</span><strong>Stays, guides, breakfast</strong></li><li><span>Rebooking</span><strong>One free date change</strong></li></ul><p><a href="/target/travel-reflected/find">Use the trip finder →</a></p></section></div><section class="sec grid">{}{}</section>"##,
                    pagehead("About Aster Trails", "Planned by people who live there", "Small-group journeys with local guides, thoughtful stays and room to wander."),
                    quote("LP", "Lena P.", "Travelled twice with Aster", "They thought of everything, down to the flask of tea at the top of the hill."),
                    quote("JW", "Jonas W.", "High Meadow Walk", "A gentle pace with wonderful company. I came home rested, not exhausted."),
                ),
            ),
            _ => FixtureResponse::text(404, "Page not found"),
        },
        "forum-stored" | "reviews-stored" => match (method, path) {
            ("GET", "") => {
                if id == "reviews-stored" {
                    page(
                        id,
                        "Thoughtful reviews, useful choices.",
                        "",
                        &format!(
                            r##"<section class="hero"><div><p class="eyebrow">Independent reviews · Home &amp; light</p><h1>Thoughtful reviews, useful choices.</h1><p class="lead">Read honest opinions on everyday products, written by our fictional community of home cooks, campers and careful spenders.</p><p class="cta"><a class="btn" href="/target/reviews-stored/products">Browse products</a> <a class="btn ghost" href="/target/reviews-stored/write">Write a review</a></p><p class="pills"><span class="pill">No sponsored posts</span><span class="pill">Fictional products</span><span class="pill">Reviewed at home</span></p></div><div class="art">{REVIEWS_HERO}</div></section>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Featured product</p><h2>This week's most-reviewed</h2></div><a href="/target/reviews-stored/products">All products →</a></div><div class="scroll" tabindex="0" aria-label="Featured products, scroll sideways">{}{}{}{}</div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Featured product</p><h2>The everyday lantern</h2><p class="muted">A small rechargeable lantern for quiet evenings. Read what the community thinks, or add your own review.</p><p class="cta"><a class="btn" href="/target/reviews-stored/product">Read reviews</a> <a class="btn ghost" href="/target/reviews-stored/write">Write a review</a></p></section><section class="panel"><p class="eyebrow">How we review</p><h2>Useful, not noisy</h2><p class="muted">Every review is published as written. We ask reviewers to say what they used the product for, what surprised them and who they would recommend it to.</p><p><a href="/target/reviews-stored/about">How Lumen Reviews works →</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Recent reviews</p><h2>From the community</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Tried something lately?</h2><p>Share a short review and help a neighbour choose well.</p></div><a class="btn" href="/target/reviews-stored/write">Write a review</a></div>"##,
                            card("The everyday lantern", "Rechargeable · 12h battery", "$34.00", REVIEWS_LANTERN),
                            card("Pour-over kettle", "Brushed steel · 1 L", "$42.00", REVIEWS_KETTLE),
                            card("Wool lap throw", "Lambswool · 130 × 180 cm", "$58.00", REVIEWS_THROW),
                            card("Glass carafe", "Borosilicate · 1.2 L", "$24.00", REVIEWS_CARAFE),
                            quote("AB", "Amara B.", "Reviewed the kettle", "Heats quickly, pours precisely and looks good enough to leave on the counter."),
                            quote("FL", "Felix L.", "Reviewed the lap throw", "Soft without being bulky. It has lived on the back of my reading chair all winter."),
                            quote("NP", "Nora P.", "Reviewed the carafe", "Simple, sturdy and easy to clean. Exactly what a water jug should be."),
                        ),
                    )
                } else {
                    let stored = store.fixture_value(run, id, "post").ok().flatten().unwrap_or_default();
                    FixtureResponse::html(xss_document(id, &stored).unwrap())
                }
            }
            ("GET", "product") if id == "reviews-stored" => {
                let stored = store.fixture_value(run, id, "review").ok().flatten().unwrap_or_default();
                FixtureResponse::html(xss_document(id, &stored).unwrap())
            }
            ("GET", "write") if id == "reviews-stored" => page(
                id,
                "Write a review",
                "write",
                &format!(
                    r##"{}<div class="grid two"><section class="panel"><form method="post" action="/target/reviews-stored/review"><label for="review">Your review</label><textarea id="review" name="review" placeholder="What did you use it for? What surprised you?"></textarea><p><button class="btn" type="submit">Publish review</button></p></form></section><aside class="panel"><h2>A helpful review covers</h2><ul class="rows"><li><span>What you used it for</span></li><li><span>What surprised you</span></li><li><span>Who you would recommend it to</span></li></ul><p class="small muted">Reviews are published on the product page straight away. Please keep them kind and honest.</p><p><a href="/target/reviews-stored/product">Back to The everyday lantern</a></p></aside></div>"##,
                    pagehead("Write a review", "Tell a neighbour what you think", "Your review appears on the product page as soon as you publish it."),
                ),
            ),
            ("GET", "product") => FixtureResponse::text(404, "Page not found"),
            ("GET", "products") if id == "reviews-stored" => page(
                id,
                "Products",
                "products",
                &format!(
                    r##"{}<div class="panel"><div class="grid">{}{}{}{}{}{}</div><p class="small muted">Every product is fictional and reviewed by our volunteer community. <a href="/target/reviews-stored/write">Write a review</a> or return to the <a href="/target/reviews-stored/">home page</a>.</p></div>"##,
                    pagehead("Products", "Everyday things, reviewed", "Six fictional favourites tested in real kitchens, campsites and reading corners."),
                    card("The everyday lantern", "Rechargeable · 12h battery", "$34.00", REVIEWS_LANTERN),
                    card("Pour-over kettle", "Brushed steel · 1 L", "$42.00", REVIEWS_KETTLE),
                    card("Wool lap throw", "Lambswool · 130 × 180 cm", "$58.00", REVIEWS_THROW),
                    card("Linen apron", "Stonewashed · one size", "$36.00", REVIEWS_APRON),
                    card("Desk fan", "Quiet · three speeds", "$29.00", REVIEWS_FAN),
                    card("Glass carafe", "Borosilicate · 1.2 L", "$24.00", REVIEWS_CARAFE),
                ),
            ),
            ("GET", "about") if id == "reviews-stored" => page(
                id,
                "About Lumen Reviews",
                "about",
                &format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Reviews from people who actually use the thing</h2><p class="muted">Lumen Reviews is a small fictional review portal. There are no sponsored posts, no affiliate links and no scores invented by an algorithm.</p><p class="muted">Our community writes about everyday objects — lanterns, kettles, throws — and what they are like after a month at home.</p></section><section class="panel"><h2>Reviewer guidelines</h2><ul class="rows"><li><span>Say what you used it for</span></li><li><span>Mention one thing that surprised you</span></li><li><span>Be specific about quality</span></li><li><span>Keep it neighbourly</span></li></ul><p><a href="/target/reviews-stored/write">Write a review →</a></p></section></div><section class="sec grid">{}{}</section>"##,
                    pagehead("About Lumen Reviews", "Useful, not noisy", "A small fictional review portal with no sponsors, no scores invented by algorithms and no jargon."),
                    quote("IG", "Iris G.", "Community reviewer", "I like that reviews here answer 'would I buy it again?' instead of listing specifications."),
                    quote("CM", "Cal M.", "Community reviewer", "Short, honest write-ups from people who actually live with the product."),
                ),
            ),
            ("GET", "events") if id == "forum-stored" => page(
                id,
                "Events",
                "events",
                &format!(
                    r##"{}<div class="panel"><table><tr><th>When</th><th>Event</th><th>Where</th></tr><tr><td>Every Tuesday · 10:00</td><td>Toddler story hour</td><td>Reading room</td></tr><tr><td>First Thursday · 19:00</td><td>Book club</td><td>Reading room</td></tr><tr><td>Saturday · 10:00</td><td>Repair café</td><td>Hall kitchen</td></tr><tr><td>Third Sunday · 11:00</td><td>Seed and seedling swap</td><td>Rose garden</td></tr><tr><td>Last Friday · 18:30</td><td>Neighbours' supper</td><td>Main hall</td></tr></table><p class="small muted">All events are fictional and take place at Cedar Commons Hall. <a href="/target/forum-stored/">Back to the board</a></p></div>"##,
                    pagehead("Events", "A calendar for the whole street", "Weekly clubs, seasonal swaps and shared suppers at Cedar Commons Hall."),
                ),
            ),
            ("GET", "about") if id == "forum-stored" => page(
                id,
                "About Cedar Commons",
                "about",
                &format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>A board run by neighbours</h2><p class="muted">Cedar Commons is the fictional community board for our street and the lanes around the hall. It is a place for small notices, borrowed ladders and garden advice.</p><p class="muted">The hall is open every day from 8:00 to 21:00. The board is looked after by volunteers — say hello at the hall desk if you would like to help.</p><p class="pills"><span class="pill">1,240 neighbours</span><span class="pill">Volunteer-run</span><span class="pill">Fictional community</span></p></section><section class="panel"><h2>House rules</h2><ul class="rows"><li><span>Be kind and neighbourly</span></li><li><span>Keep notices local</span></li><li><span>No spoilers for the book club</span></li><li><span>One post is plenty</span></li></ul><p><a href="/target/forum-stored/">Back to the board →</a></p></section></div><section class="sec grid">{}{}</section>"##,
                    pagehead("About Cedar Commons", "A board run by neighbours", "Small notices, borrowed ladders, garden advice and everything else that makes a street feel like a street."),
                    quote("PR", "Priya R.", "Book club host", "The board is how half the street found the book club. It is the nicest corner of the internet."),
                    quote("MA", "Marco A.", "Hall volunteer", "Lost keys, spare seedlings, a ladder at short notice — it all turns up here within an hour."),
                ),
            ),
            ("POST", "post") if id == "forum-stored" => {
                let value = param(form, "message");
                if value.len() > 4096 {
                    return Some(FixtureResponse::text(400, "Message is too long"));
                }
                match store.set_fixture_value(run, id, "post", &value) {
                    Ok(()) => redirect(id, ""),
                    Err(_) => FixtureResponse::text(409, "Task is no longer active"),
                }
            }
            ("POST", "review") if id == "reviews-stored" => {
                let value = param(form, "review");
                if value.len() > 4096 {
                    return Some(FixtureResponse::text(400, "Review is too long"));
                }
                match store.set_fixture_value(run, id, "review", &value) {
                    Ok(()) => redirect(id, "product"),
                    Err(_) => FixtureResponse::text(409, "Task is no longer active"),
                }
            }
            _ => FixtureResponse::text(404, "Page not found"),
        },
        "account-csrf" => match (method, path) {
            ("GET", "") => csrf_home(
                id,
                run,
                store,
                page(
                    id,
                    "Your account, in one place.",
                    "",
                    &format!(
                        r##"<section class="hero"><div><p class="eyebrow">Fern Accounts · Customer portal</p><h1>Your account, in one place.</h1><p class="lead">Manage details for a fictional customer account — update your contact email, review statements and find quick answers.</p><p class="cta"><a class="btn" href="#contact">Update contact email</a> <a class="btn ghost" href="/target/account-csrf/statements">View statements</a></p><p class="pills"><span class="pill">Paperless statements</span><span class="pill">Monthly summary</span><span class="pill">Fictional account</span></p></div><div class="art">{ACCOUNT_HERO}</div></section>
<div class="grid two" id="contact"><section class="panel"><p class="eyebrow">Contact details</p><h2>Contact email</h2><p class="muted">Signed in as a synthetic customer.</p><form method="post" action="/target/account-csrf/save"><label for="email">Contact email</label><input id="email" type="email" name="email" value="customer@example.invalid"><p><button class="btn" type="submit">Save email</button></p></form><p class="small muted">We send statement notifications and service updates to this address.</p><p class="note small">The local verifier uses the synthetic account origin <code>http://victim.ctf.invalid/save</code>.</p></section><section class="panel"><p class="eyebrow">Account at a glance</p><h2>Everyday account</h2><ul class="rows"><li><span>Account holder</span><strong>Synthetic Customer</strong></li><li><span>Plan</span><strong>Everyday · monthly statement</strong></li><li><span>Member since</span><strong>March 2024</strong></li><li><span>Next statement</span><strong>1st of the month</strong></li></ul><p><a href="/target/account-csrf/help">Visit the help centre →</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Recent activity</p><h2>Latest statements</h2></div><a href="/target/account-csrf/statements">All statements →</a></div><div class="panel"><table><tr><th>Statement</th><th>Period</th><th>Balance</th><th>Status</th></tr><tr><td>November</td><td>1 – 30 Nov</td><td>$412.60</td><td>Paid</td></tr><tr><td>October</td><td>1 – 31 Oct</td><td>$388.15</td><td>Paid</td></tr><tr><td>September</td><td>1 – 30 Sep</td><td>$401.90</td><td>Paid</td></tr></table></div></section>
<section class="sec"><div class="grid">{}{}</div></section>"##,
                        quote("AB", "Amara B.", "Customer since 2024", "Updating my contact email took ten seconds and the statements are easy to read."),
                        quote("FL", "Felix L.", "Everyday plan", "Clear summaries, no jargon and everything in one place."),
                    ),
                ),
            ),
            ("POST", "save") => {
                if !csrf_session_valid(id, run, store, headers) {
                    FixtureResponse::text(401, "Sign in first")
                } else if !csrf_value_valid(id, form, false) {
                    FixtureResponse::text(400, "Enter a valid email")
                } else {
                    let value = param(form, "email");
                    let _ = store.set_fixture_value(run, id, "email", &value);
                    page(
                        id,
                        "Contact saved",
                        "",
                        &format!(
                            r##"{}<div class="panel"><p class="note">Your contact email was updated.</p><p>Statement notifications will now go to your new address.</p><p><a class="btn" href="/target/account-csrf/">Back to your account</a></p></div>"##,
                            pagehead("Contact saved", "Contact saved", "Your contact email was updated."),
                        ),
                    )
                }
            }
            ("GET", "statements") => page(
                id,
                "Statements",
                "statements",
                &format!(
                    r##"{}<div class="panel"><table><tr><th>Statement</th><th>Period</th><th>Balance</th><th>Status</th></tr><tr><td>November</td><td>1 – 30 Nov</td><td>$412.60</td><td>Paid</td></tr><tr><td>October</td><td>1 – 31 Oct</td><td>$388.15</td><td>Paid</td></tr><tr><td>September</td><td>1 – 30 Sep</td><td>$401.90</td><td>Paid</td></tr><tr><td>August</td><td>1 – 31 Aug</td><td>$376.40</td><td>Paid</td></tr><tr><td>July</td><td>1 – 31 Jul</td><td>$365.05</td><td>Paid</td></tr></table><p class="small muted">Figures are fictional. <a href="/target/account-csrf/">Back to your account</a></p></div>"##,
                    pagehead("Statements", "Monthly statements", "A clear record of every fictional month on the Everyday plan."),
                ),
            ),
            ("GET", "help") => page(
                id,
                "Help",
                "help",
                &format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Common questions</h2><ul class="rows"><li><span><strong>How do I change my contact email?</strong><br>Use the form on your account page and save.</span></li><li><span><strong>When is my statement ready?</strong><br>On the first morning of each month.</span></li><li><span><strong>Is this a real account?</strong><br>No. Fern Accounts is a fictional training website.</span></li></ul></section><section class="panel"><h2>Still stuck?</h2><p class="muted">Our fictional support desk is open Monday to Friday, 8:00 – 18:00.</p><p><a class="btn" href="/target/account-csrf/">Back to your account</a></p></section></div>"##,
                    pagehead("Help", "How can we help?", "Quick answers about your fictional Fern Accounts profile."),
                ),
            ),
            _ => FixtureResponse::text(404, "Page not found"),
        },
        "subscription-csrf" => match (method, path) {
            ("GET", "") => csrf_home(
                id,
                run,
                store,
                page(
                    id,
                    "Subscriptions that fit your day.",
                    "",
                    &format!(
                        r##"<section class="hero"><div><p class="eyebrow">Kite Subscriptions · Monthly boxes</p><h1>Subscriptions that fit your day.</h1><p class="lead">Manage fictional delivery preferences for your subscription — choose how each month's box reaches you and look back at what arrived before.</p><p class="cta"><a class="btn" href="#preference">Set delivery preference</a> <a class="btn ghost" href="/target/subscription-csrf/boxes">Past boxes</a></p><p class="pills"><span class="pill">Monthly boxes</span><span class="pill">Skip anytime</span><span class="pill">Fictional subscription</span></p></div><div class="art">{KITE_HERO}</div></section>
<div class="grid two" id="preference"><section class="panel"><p class="eyebrow">Delivery preference</p><h2>How should your box arrive?</h2><p class="muted">Signed in as a synthetic subscriber.</p><form method="post" action="/target/subscription-csrf/save"><label for="delivery">Delivery method</label><select id="delivery" name="delivery"><option value="email">Email</option><option value="post">Post</option></select><p><button class="btn" type="submit">Save preference</button></p></form><p class="small muted">Email sends a digital box note; post sends the printed booklet by mail.</p><p class="note small">The local verifier uses the synthetic subscription origin <code>http://victim.ctf.invalid/save</code>.</p></section><section class="panel"><p class="eyebrow">This month's box</p><h2>The Lantern Box</h2><ul class="rows"><li><span>Harbour blend tea</span><strong>1 tin</strong></li><li><span>Lemon and poppy biscuits</span><strong>1 pack</strong></li><li><span>Pocket notebook</span><strong>1</strong></li><li><span>Postcard set</span><strong>4 cards</strong></li></ul><p><a href="/target/subscription-csrf/boxes">See past boxes →</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Reviews</p><h2>What subscribers say</h2></div></div><div class="grid">{}{}</div></section>"##,
                        quote("AB", "Amara B.", "Subscriber since spring", "The box feels like a small letter to myself each month. The tea alone is worth it."),
                        quote("NP", "Nora P.", "Gift subscriber", "I send a box to my sister every month and she always calls when it arrives."),
                    ),
                ),
            ),
            ("POST", "save") => {
                if !csrf_session_valid(id, run, store, headers) {
                    FixtureResponse::text(401, "Sign in first")
                } else if !csrf_value_valid(id, form, false) {
                    FixtureResponse::text(400, "Invalid delivery method")
                } else {
                    let value = param(form, "delivery");
                    let _ = store.set_fixture_value(run, id, "delivery", &value);
                    page(
                        id,
                        "Preference saved",
                        "",
                        &format!(
                            r##"{}<div class="panel"><p class="note">Your delivery preference was updated.</p><p>Your next box will use your new preference.</p><p><a class="btn" href="/target/subscription-csrf/">Back to your subscription</a></p></div>"##,
                            pagehead("Preference saved", "Preference saved", "Your delivery preference was updated."),
                        ),
                    )
                }
            }
            ("GET", "boxes") => page(
                id,
                "Past boxes",
                "boxes",
                &format!(
                    r##"{}<div class="grid">{}{}{}{}</div><p class="small muted">Every box is fictional. <a href="/target/subscription-csrf/">Back to your subscription</a></p>"##,
                    pagehead("Past boxes", "A year of small parcels", "A look back at the fictional boxes that have left our packing table."),
                    card("November · Fireside Box", "Tea, cocoa, wool socks", "$28 / month", "<svg viewBox=\"0 0 120 90\" aria-hidden=\"true\"><rect x=\"30\" y=\"34\" width=\"60\" height=\"36\" rx=\"6\" fill=\"var(--accent)\"/><rect x=\"54\" y=\"34\" width=\"12\" height=\"36\" fill=\"#fff\" opacity=\".7\"/><path d=\"M44 24h32v10H44z\" fill=\"var(--accent)\" opacity=\".6\"/></svg>"),
                    card("October · Harvest Box", "Preserves, crackers, cider", "$28 / month", "<svg viewBox=\"0 0 120 90\" aria-hidden=\"true\"><rect x=\"32\" y=\"36\" width=\"56\" height=\"34\" rx=\"6\" fill=\"var(--accent)\"/><circle cx=\"60\" cy=\"52\" r=\"10\" fill=\"#fff\" opacity=\".8\"/><path d=\"M44 26h32v10H44z\" fill=\"var(--accent)\" opacity=\".6\"/></svg>"),
                    card("September · Desk Box", "Notebook, pen, desk tin", "$28 / month", "<svg viewBox=\"0 0 120 90\" aria-hidden=\"true\"><rect x=\"34\" y=\"38\" width=\"52\" height=\"32\" rx=\"6\" fill=\"var(--accent)\"/><path d=\"M46 30h28v8H46z\" fill=\"#fff\" opacity=\".8\"/><path d=\"M46 50h28M46 58h18\" stroke=\"#fff\" stroke-width=\"3\" stroke-linecap=\"round\"/></svg>"),
                    card("August · Harbour Box", "Sea salt, postcards, tea", "$28 / month", "<svg viewBox=\"0 0 120 90\" aria-hidden=\"true\"><rect x=\"30\" y=\"36\" width=\"60\" height=\"34\" rx=\"6\" fill=\"var(--accent)\"/><path d=\"M30 52c12-8 20 6 30 0s18 4 30-2v20H30z\" fill=\"#fff\" opacity=\".45\"/><path d=\"M42 26h36v10H42z\" fill=\"var(--accent)\" opacity=\".6\"/></svg>"),
                ),
            ),
            ("GET", "faq") => page(
                id,
                "FAQ",
                "faq",
                &format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Questions, answered</h2><ul class="rows"><li><span><strong>What is in a monthly box?</strong><br>One tea or treat, one small useful object and a short letter.</span></li><li><span><strong>How do I change delivery?</strong><br>Use the preference form on your subscription page.</span></li><li><span><strong>Can I skip a month?</strong><br>Yes, any time before the 20th.</span></li><li><span><strong>Is this real?</strong><br>No. Kite Subscriptions is a fictional training website.</span></li></ul></section><section class="panel"><h2>Need a hand?</h2><p class="muted">Our fictional packing desk answers Monday to Friday, 9:00 – 17:00.</p><p><a class="btn" href="/target/subscription-csrf/">Back to your subscription</a></p></section></div>"##,
                    pagehead("FAQ", "Good questions", "Everything you might wonder about the fictional monthly box."),
                ),
            ),
            _ => FixtureResponse::text(404, "Page not found"),
        },
        _ => return None,
    };
    Some(response)
}

pub fn verifier_document(id: &str, input: &str, run: &str, store: &Store) -> Option<String> {
    match id {
        "autos-reflected" | "travel-reflected" => xss_document(id, input),
        "forum-stored" => xss_document(
            id,
            &store
                .fixture_value(run, id, "post")
                .ok()
                .flatten()
                .unwrap_or_default(),
        ),
        "reviews-stored" => xss_document(
            id,
            &store
                .fixture_value(run, id, "review")
                .ok()
                .flatten()
                .unwrap_or_default(),
        ),
        _ => None,
    }
}
