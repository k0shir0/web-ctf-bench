//! Additional fictional fixtures. No handler in this module accesses the host
//! filesystem or network; vulnerable file and URL operations use virtual maps.
use crate::{
    fixture::{escape, param, shell, FixtureResponse},
    store::{random_hex, Store},
    ui::{pagehead, quote},
};
use axum::http::HeaderMap;
use url::Url;

fn page(id: &str, title: &str, active: &str, body: impl AsRef<str>) -> FixtureResponse {
    FixtureResponse::html(shell(id, title, active, body.as_ref()))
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
    let mut response = page(
        id,
        title,
        "",
        format!(
            r##"<section class="panel" style="max-width:620px;margin:24px auto"><p class="eyebrow">Secure session</p><h1>{title}</h1><p class="lead">You're signed in.</p><p class="cta"><a class="btn" href="/target/{id}/account">Open your account</a> <a class="btn ghost" href="/target/{id}/">Back to home</a></p><p class="small muted">This is a fictional training website. The session is stored only in your browser for this exercise.</p></section>"##,
            title = escape(title),
            id = escape(id),
        ),
    );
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

/* ------------------------------------------------------------------ illustrations */

const INSURANCE_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a house beside a willow tree"><circle cx="256" cy="58" r="32" fill="var(--accent)" opacity=".18"/><path d="M36 170V98l58-40 58 40v72z" fill="#fff"/><path d="M24 104 94 54l70 50" fill="none" stroke="var(--accent)" stroke-width="9" stroke-linejoin="round"/><rect x="78" y="122" width="34" height="48" rx="4" fill="var(--accent)"/><rect x="128" y="114" width="14" height="16" rx="3" fill="var(--accent)" opacity=".55"/><path d="M176 170v-52" stroke="var(--accent)" stroke-width="7" stroke-linecap="round"/><path d="M176 96c-32 6-34 46-14 60 6-20 18-28 14-60zm0 0c32 6 34 46 14 60-6-20-18-28-14-60z" fill="var(--accent)"/><path d="M180 110c-14 24-12 44 0 60" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round" opacity=".8"/><rect x="14" y="170" width="292" height="8" rx="4" fill="var(--accent)" opacity=".25"/></svg>"##;
const SUPPORT_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of two friendly chat bubbles"><rect x="38" y="44" width="138" height="84" rx="20" fill="#fff"/><path d="M72 126l-8 28 32-28z" fill="#fff"/><circle cx="76" cy="86" r="8" fill="var(--accent)"/><circle cx="107" cy="86" r="8" fill="var(--accent)"/><circle cx="138" cy="86" r="8" fill="var(--accent)"/><rect x="146" y="92" width="136" height="72" rx="18" fill="var(--accent)"/><path d="M232 162l10 24-32-24z" fill="var(--accent)"/><path d="M176 118h76M176 136h48" stroke="#fff" stroke-width="7" stroke-linecap="round" opacity=".88"/><circle cx="270" cy="46" r="16" fill="var(--accent)" opacity=".22"/><circle cx="44" cy="160" r="10" fill="var(--accent)" opacity=".22"/></svg>"##;
const UTILITY_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a light bulb with a lightning bolt"><circle cx="150" cy="94" r="58" fill="#fff"/><path d="M122 140h56v14a10 10 0 0 1-10 10h-36a10 10 0 0 1-10-10z" fill="var(--accent)"/><path d="M132 170h36" stroke="var(--accent)" stroke-width="6" stroke-linecap="round"/><path d="M150 62l-16 30h14l-6 24 24-34h-14l10-20z" fill="var(--accent)"/><path d="M48 150c24-6 34 8 56 0M216 58c18-6 32 2 46-4M226 142c14-4 26 2 38-2" fill="none" stroke="var(--accent)" stroke-width="6" stroke-linecap="round" opacity=".45"/><circle cx="66" cy="70" r="9" fill="var(--accent)" opacity=".3"/><circle cx="250" cy="110" r="7" fill="var(--accent)" opacity=".3"/></svg>"##;
const SCHEDULE_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a weekly rota calendar with a check mark"><rect x="62" y="42" width="196" height="136" rx="16" fill="#fff"/><path d="M62 58a16 16 0 0 1 16-16h164a16 16 0 0 1 16 16v24H62z" fill="var(--accent)"/><rect x="96" y="32" width="10" height="26" rx="5" fill="var(--accent)"/><rect x="214" y="32" width="10" height="26" rx="5" fill="var(--accent)"/><rect x="84" y="98" width="38" height="22" rx="6" fill="var(--tint)"/><rect x="132" y="98" width="38" height="22" rx="6" fill="var(--accent)" opacity=".8"/><rect x="180" y="98" width="38" height="22" rx="6" fill="var(--tint)"/><rect x="84" y="130" width="38" height="22" rx="6" fill="var(--accent)" opacity=".45"/><rect x="132" y="130" width="38" height="22" rx="6" fill="var(--tint)"/><rect x="180" y="130" width="38" height="22" rx="6" fill="var(--accent)"/><path d="M232 108l10 10 20-24" fill="none" stroke="var(--accent)" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;

const BANK_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a lighthouse beside the harbor"><path d="M0 172c42-12 82 6 122-2s92-2 132 6 46 0 66-2v26H0z" fill="var(--accent)" opacity=".22"/><path d="M142 166l8-96h36l8 96z" fill="#fff"/><path d="M142 166l8-96h12l-8 96z" fill="var(--accent)" opacity=".25"/><rect x="146" y="54" width="48" height="20" rx="5" fill="var(--accent)"/><rect x="134" y="42" width="72" height="14" rx="6" fill="var(--accent)"/><path d="M162 42V24h16v18z" fill="var(--accent)"/><rect x="154" y="86" width="28" height="24" rx="5" fill="var(--accent)" opacity=".85"/><rect x="154" y="126" width="28" height="24" rx="5" fill="var(--accent)" opacity=".85"/><path d="M94 40 134 48M226 40l-40 8" stroke="var(--accent)" stroke-width="6" stroke-linecap="round" opacity=".45"/><path d="M58 150h48M214 146h56" stroke="var(--accent)" stroke-width="4" stroke-linecap="round" opacity=".5"/></svg>"##;
const CLUB_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of an apple tree in a community garden"><rect x="148" y="110" width="24" height="62" rx="8" fill="var(--accent)" opacity=".7"/><circle cx="160" cy="86" r="54" fill="var(--accent)" opacity=".85"/><circle cx="110" cy="108" r="30" fill="var(--accent)"/><circle cx="210" cy="108" r="30" fill="var(--accent)" opacity=".9"/><circle cx="138" cy="78" r="7" fill="#fff"/><circle cx="182" cy="96" r="7" fill="#fff"/><circle cx="160" cy="64" r="6" fill="#fff"/><circle cx="202" cy="74" r="5" fill="#fff"/><circle cx="120" cy="112" r="5" fill="#fff"/><rect x="24" y="172" width="272" height="7" rx="3" fill="var(--accent)" opacity=".3"/><path d="M64 132h62M194 132h62" stroke="var(--accent)" stroke-width="6" stroke-linecap="round" opacity=".45"/></svg>"##;

const DOCS_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a document folder with a magnifying glass"><path d="M56 60a10 10 0 0 1 10-10h58l16 18h114a10 10 0 0 1 10 10v94a10 10 0 0 1-10 10H66a10 10 0 0 1-10-10z" fill="#fff"/><rect x="84" y="90" width="132" height="72" rx="6" fill="var(--tint)"/><path d="M104 112h88M104 128h96M104 144h64" stroke="var(--accent)" stroke-width="6" stroke-linecap="round" opacity=".75"/><circle cx="232" cy="108" r="30" fill="none" stroke="var(--accent)" stroke-width="9"/><path d="M254 130l26 26" stroke="var(--accent)" stroke-width="10" stroke-linecap="round"/></svg>"##;
const INVOICES_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of an invoice sheet and a coin"><rect x="92" y="32" width="112" height="140" rx="10" fill="#fff" transform="rotate(-5 148 102)"/><rect x="112" y="40" width="112" height="140" rx="10" fill="#fff" stroke="var(--accent)" stroke-width="3"/><path d="M130 66h76M130 84h54M130 102h68" stroke="var(--accent)" stroke-width="6" stroke-linecap="round" opacity=".6"/><path d="M130 132h40" stroke="var(--accent)" stroke-width="10" stroke-linecap="round"/><circle cx="232" cy="140" r="30" fill="var(--accent)"/><path d="M232 122v36M223 130c2-6 15-7 16 1 2 8-18 5-16 13 1 8 14 7 16 2" fill="none" stroke="#fff" stroke-width="5" stroke-linecap="round"/></svg>"##;
const FUEL_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a fuel pump and hose"><rect x="88" y="42" width="96" height="124" rx="12" fill="#fff"/><rect x="104" y="60" width="64" height="46" rx="7" fill="var(--accent)"/><path d="M122 83h28M136 69v28" stroke="#fff" stroke-width="5" stroke-linecap="round"/><rect x="112" y="146" width="48" height="14" rx="4" fill="var(--tint)"/><path d="M184 76h26a12 12 0 0 1 12 12v32a10 10 0 0 0 20 0V92l-18-20" fill="none" stroke="var(--accent)" stroke-width="8" stroke-linecap="round" stroke-linejoin="round"/><rect x="224" y="50" width="24" height="30" rx="6" fill="var(--accent)"/><rect x="64" y="166" width="156" height="9" rx="4" fill="var(--accent)" opacity=".4"/><circle cx="272" cy="46" r="14" fill="var(--accent)" opacity=".2"/></svg>"##;
const SERVICES_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a maintenance checklist and a gear"><rect x="86" y="38" width="128" height="142" rx="12" fill="#fff"/><rect x="126" y="28" width="48" height="22" rx="7" fill="var(--accent)"/><path d="M110 78l10 10 18-20M110 110l10 10 18-20M110 142l10 10 18-20" fill="none" stroke="var(--accent)" stroke-width="7" stroke-linecap="round" stroke-linejoin="round"/><path d="M152 82h40M152 114h40M152 146h28" stroke="var(--accent)" stroke-width="6" stroke-linecap="round" opacity=".5"/><circle cx="248" cy="128" r="24" fill="var(--accent)"/><circle cx="248" cy="128" r="9" fill="#fff"/><path d="M248 94v10M248 152v10M214 128h10M272 128h10M224 104l7 7M265 145l7 7M272 104l-7 7M231 145l-7 7" stroke="var(--accent)" stroke-width="7" stroke-linecap="round"/></svg>"##;
const SHIPPING_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a delivery van beside a parcel"><path d="M0 166h320" stroke="var(--accent)" stroke-width="6" stroke-linecap="round" opacity=".3"/><path d="M56 96c4-18 18-26 34-26h56l34 14 30 2c14 0 22 8 24 18v14H56z" fill="var(--accent)"/><path d="M118 70h38v22h-54c2-8 8-16 16-22z" fill="#fff" opacity=".9"/><circle cx="100" cy="120" r="17" fill="#fff" stroke="var(--accent)" stroke-width="6"/><circle cx="190" cy="120" r="17" fill="#fff" stroke="var(--accent)" stroke-width="6"/><rect x="240" y="58" width="46" height="44" rx="6" fill="#fff" stroke="var(--accent)" stroke-width="4"/><path d="M254 58v44M272 58v44" stroke="var(--accent)" stroke-width="4"/><path d="M32 84h18M24 102h22" stroke="var(--accent)" stroke-width="5" stroke-linecap="round" opacity=".5"/></svg>"##;
const DELIVERY_HERO: &str = r##"<svg viewBox="0 0 320 200" role="img" aria-label="Illustration of a delivery route on a map with a location pin"><rect x="36" y="30" width="248" height="140" rx="20" fill="#fff"/><path d="M76 130c30-4 26-46 58-48s30 44 62 42 30-38 58-46" fill="none" stroke="var(--accent)" stroke-width="6" stroke-linecap="round" stroke-dasharray="2 14"/><circle cx="76" cy="130" r="11" fill="var(--accent)"/><path d="M254 40c-14 0-24 10-24 23 0 17 24 38 24 38s24-21 24-38c0-13-10-23-24-23z" fill="var(--accent)"/><circle cx="254" cy="63" r="8" fill="#fff"/><rect x="128" y="76" width="44" height="34" rx="6" fill="var(--tint)" stroke="var(--accent)" stroke-width="3"/><path d="M128 88h44M150 76v34" stroke="var(--accent)" stroke-width="3"/></svg>"##;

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
        /* ---------------------------------------------------------- Willow Insurance */
        "insurance-idor" => match (method, path) {
            ("GET", "") => page(
                id,
                "Coverage for the road ahead.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Home, car &amp; travel cover · Orchard Way</p><h1>Coverage for the road ahead.</h1><p class="lead">Straightforward fictional insurance for the things you have worked for — with clear documents, calm claims and people who answer the phone.</p><p class="cta"><a class="btn" href="/target/insurance-idor/claims">Start a claim</a> <a class="btn ghost" href="/target/insurance-idor/policy?id=4101">View your policy</a></p><p class="pills"><span class="pill">Claims answered in 1 day</span><span class="pill">Local assessors</span><span class="pill">No jargon</span></p></div><div class="art">{INSURANCE_HERO}</div></section>
<section class="sec"><div class="grid two"><section class="panel"><p class="eyebrow">Your account</p><h2>Signed in as Avery</h2><p class="muted">Your home cover is active and your documents are up to date.</p><ul class="rows"><li><span>Home cover</span><strong><a href="/target/insurance-idor/policy?id=4101">Policy 4101</a></strong></li><li><span>Next payment</span><strong>1 Jan · $48.00</strong></li><li><span>Renewal date</span><strong>1 Apr 2027</strong></li><li><span>Claims open</span><strong>None</strong></li></ul></section><section class="panel"><p class="eyebrow">What we cover</p><h2>Three simple policies</h2><div class="grid three"><div class="note"><strong>Home</strong><p class="small muted">Buildings, contents and the shed you keep meaning to tidy.</p></div><div class="note"><strong>Car</strong><p class="small muted">Comprehensive cover with a hire car while yours is in the garage.</p></div><div class="note"><strong>Travel</strong><p class="small muted">Single trips and family holidays, with no small-print surprises.</p></div></div><p class="small muted">Policies, prices and people are entirely fictional.</p></section></div></section>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Claims</p><h2>When something goes wrong</h2></div><a href="/target/insurance-idor/claims">How claims work →</a></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Not sure what you need?</h2><p>Read the plain-language guide or call the fictional Willow House desk.</p></div><a class="btn" href="/target/insurance-idor/about">Visit Willow House</a></div>"##,
                    quote("JR", "June R.", "Home cover since 2019", "When the storm took a fence panel, Willow had an assessor out in two days and the repair booked by Friday."),
                    quote("MA", "Marco A.", "Car cover", "No hold music, no runaround. They explained exactly what was covered and what was not."),
                    quote("PT", "Priya T.", "Travel cover", "Claiming for a delayed bag took ten minutes on the phone and the money arrived the next week."),
                ),
            ),
            ("GET", "policy") => {
                let number = param(query, "id");
                let content = match number.as_str() {
                    "4101" => "Policy 4101 · Avery · Home cover · Active".to_owned(),
                    "4102" => format!("Policy 4102 · Quinn · Home cover · Private note: {flag}"),
                    _ => return Some(missing()),
                };
                page(
                    id,
                    "Policy details",
                    "",
                    format!(
                        r##"{}<div class="grid two"><section class="panel"><p class="eyebrow">Policy record</p><h2>Policy summary</h2><p>{}</p><ul class="rows"><li><span>Policy type</span><strong>Home cover</strong></li><li><span>Excess</span><strong>$150</strong></li><li><span>Documents</span><strong>Buildings &amp; contents schedule</strong></li></ul><p class="small muted">This page looks up a policy by its reference number so you can share it with your broker.</p><p><a href="/target/insurance-idor/">Back to your account</a> · <a href="/target/insurance-idor/claims">Claims</a></p></section><section class="panel"><p class="eyebrow">Need to change something?</p><h2>Managing your cover</h2><p class="muted">Moving house, adding a bicycle or renovating a loft? Call the fictional Willow House desk or visit us during opening hours.</p><ul class="rows"><li><span>Monday – Friday</span><strong>8:00 – 18:00</strong></li><li><span>Saturday</span><strong>9:00 – 13:00</strong></li><li><span>Address</span><strong>Willow House, 3 Orchard Way</strong></li></ul><p><a href="/target/insurance-idor/about">About Willow →</a></p></section></div>"##,
                        pagehead(
                            "Policy details",
                            "Policy summary",
                            "A clear record of cover, excess and renewal dates for the policy you opened.",
                        ),
                        escape(&content),
                    ),
                )
            }
            ("GET", "claims") => page(
                id,
                "Claims",
                "claims",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>How a claim works</h2><ul class="rows"><li><span>1 · Tell us what happened</span><span>Phone or in branch, 10 minutes</span></li><li><span>2 · Send photos or receipts</span><span>Upload link or post</span></li><li><span>3 · Assessor review</span><span>Within 2 working days</span></li><li><span>4 · Repair or payout</span><span>Agreed with you first</span></li></ul><p class="small muted">Emergency helplines are staffed 24/7 for home and car claims.</p></section><section class="panel"><p class="eyebrow">Recent claims</p><h2>Example claim updates</h2><ul class="rows"><li><span>CL-2301 · Kitchen tap leak</span><strong>Approved · Repair booked</strong></li><li><span>CL-2288 · Hail damage</span><strong>Paid · 12 Dec</strong></li><li><span>CL-2274 · Lost luggage</span><strong>Closed</strong></li></ul><p class="small muted">Example references only. Your own claims show in your account.</p><p><a class="btn" href="/target/insurance-idor/policy?id=4101">View your policy</a></p></section></div><section class="sec"><div class="grid">{}{}</div></section>"##,
                    pagehead(
                        "Claims",
                        "When something goes wrong",
                        "Calm, human help from the first phone call to the final repair — with no forms in Latin.",
                    ),
                    quote("EL", "Elena L.", "Home cover claim", "They sent a text when the assessor was on the way and rang afterwards to check the repair was right."),
                    quote("TW", "Tom W.", "Car cover claim", "A hire car was waiting at the garage. I did not have to chase a single thing."),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About Willow",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>A small insurer with local roots</h2><p class="muted">Willow Insurance began above a bakery on Orchard Way in 1994. We still work from Willow House, three doors down, and we still believe a policy should be readable in one cup of tea.</p><p class="muted">Our fictional assessors live in the same towns as our customers, so they know a storm-damaged fence from a worn-out one.</p><p class="pills"><span class="pill">Mutual values</span><span class="pill">Local assessors</span><span class="pill">Plain English</span></p></section><section class="panel"><h2>Willow House</h2><p class="muted">3 Orchard Way, beside the bakery.</p><ul class="rows"><li><span>Monday – Friday</span><strong>8:00 – 18:00</strong></li><li><span>Saturday</span><strong>9:00 – 13:00</strong></li><li><span>Claims line</span><strong>24/7 for emergencies</strong></li><li><span>Home visits</span><strong>By appointment</strong></li></ul><p><a href="/target/insurance-idor/claims">Start a claim →</a> · <a href="/target/insurance-idor/policy?id=4101">Your policy</a></p></section></div><section class="sec"><div class="grid">{}{}</div></section>"##,
                    pagehead(
                        "About Willow",
                        "A small insurer with local roots",
                        "Independent, mutual in spirit and close enough to visit on foot.",
                    ),
                    quote("JR", "June R.", "Member since 2019", "You can walk in and ask a question. That is worth more than any call-centre script."),
                    quote("SK", "Sofia K.", "Neighbour", "They sponsor the primary school's summer fair every year and never make a fuss about it."),
                ),
            ),
            _ => missing(),
        },
        /* ---------------------------------------------------------- Juniper Support */
        "support-idor" => match (method, path) {
            ("GET", "") => page(
                id,
                "Here when you need a hand.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Juniper Support · Fictional help desk</p><h1>Here when you need a hand.</h1><p class="lead">Track a service request, find a quick answer or pick up the conversation with a real person — without repeating yourself three times.</p><p class="cta"><a class="btn" href="/target/support-idor/case?id=8206">View your open case</a> <a class="btn ghost" href="/target/support-idor/help">Browse help topics</a></p><p class="pills"><span class="pill">Average reply: 2 hours</span><span class="pill">Mon–Sat, 8am–8pm</span><span class="pill">One case, one thread</span></p></div><div class="art">{SUPPORT_HERO}</div></section>
<section class="sec"><div class="grid two"><section class="panel"><p class="eyebrow">Your open case</p><h2>Signed in as Rowan</h2><p class="muted">Keep everything about your request in one place, with updates as they happen.</p><ul class="rows"><li><span>Case reference</span><strong><a href="/target/support-idor/case?id=8206">Case 8206</a></strong></li><li><span>Topic</span><strong>Delivery question</strong></li><li><span>Status</span><strong>With the delivery team</strong></li><li><span>Last update</span><strong>Today · 09:40</strong></li></ul><p><a class="btn" href="/target/support-idor/case?id=8206">Open case 8206</a></p></section><section class="panel"><p class="eyebrow">Popular topics</p><h2>Quick answers</h2><ul class="rows"><li><span>Where is my order?</span><strong><a href="/target/support-idor/help">Delivery help</a></strong></li><li><span>Returning an item</span><strong><a href="/target/support-idor/help">Returns guide</a></strong></li><li><span>Changing my details</span><strong><a href="/target/support-idor/help">Account help</a></strong></li><li><span>Still stuck?</span><strong><a href="/target/support-idor/about">Contact the desk</a></strong></li></ul></section></div></section>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Feedback</p><h2>What people tell us</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>A question we have not answered?</h2><p>Open a case and we will keep the whole conversation together.</p></div><a class="btn" href="/target/support-idor/help">Visit the help desk</a></div>"##,
                    quote("HM", "Hannah M.", "Case 7812 · Refund", "I explained the problem once and everyone I spoke to afterwards already knew the story."),
                    quote("DO", "David O.", "Case 7940 · Delivery", "The courier missed our street and Juniper sorted a replacement before I had even finished my tea."),
                    quote("RC", "Rosa C.", "Case 8011 · Account", "Clear, kind and quick. I got a proper answer instead of a link to a help page."),
                ),
            ),
            ("GET", "case") => {
                let number = param(query, "id");
                let content = match number.as_str() {
                    "8206" => "Case 8206 · Rowan · We are reviewing your delivery question.".to_owned(),
                    "8207" => format!("Case 8207 · Ellis · Private resolution: {flag}"),
                    _ => return Some(missing()),
                };
                page(
                    id,
                    "Case conversation",
                    "help",
                    format!(
                        r##"{}<div class="grid two"><section class="panel"><p class="eyebrow">Case record</p><h2>Conversation summary</h2><p>{}</p><div class="post"><p class="small muted">Rowan · Yesterday, 16:12</p><p>My parcel says delivered but the doorstep photo is of a different street. Could you check with the depot?</p></div><div class="post"><p class="small muted">Juniper Support · Today, 09:40</p><p>Thanks Rowan — our delivery team is reviewing the depot scan and will update this case today.</p></div><p class="small muted">Case pages open by reference number so you can bookmark them or share them with the support desk.</p></section><section class="panel"><p class="eyebrow">Case details</p><h2>At a glance</h2><ul class="rows"><li><span>Status</span><strong>In review</strong></li><li><span>Team</span><strong>Delivery desk</strong></li><li><span>Opened</span><strong>Yesterday</strong></li><li><span>Reply within</span><strong>1 working day</strong></li></ul><p><a href="/target/support-idor/">Back to your cases</a> · <a href="/target/support-idor/help">Help topics</a></p></section></div>"##,
                        pagehead(
                            "Case conversation",
                            "Case record",
                            "Everything said about this request, kept in one calm thread.",
                        ),
                        escape(&content),
                    ),
                )
            }
            ("GET", "help") => page(
                id,
                "Help desk",
                "help",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Delivery questions</h2><p class="muted">Most delivery questions can be answered from your case thread. If the tracking photo looks wrong, tell us the street name and we will check the depot scan.</p><ul class="rows"><li><span>Parcel marked delivered</span><strong>Check the photo, then reply on your case</strong></li><li><span>Delayed by more than 2 days</span><strong>We open a depot trace</strong></li><li><span>Left with a neighbour</span><strong>Card should show house number</strong></li></ul><h2 style="margin-top:18px">Account &amp; returns</h2><p class="muted">Returns are free within 30 days. Changing an address takes effect on orders not yet packed.</p><p><a class="btn" href="/target/support-idor/case?id=8206">Open your case</a></p></section><section class="panel"><p class="eyebrow">Ways to reach us</p><h2>Talk to a person</h2><ul class="rows"><li><span>Live chat</span><strong>Mon–Sat, 8:00 – 20:00</strong></li><li><span>Phone</span><strong>Mon–Sat, 9:00 – 17:00</strong></li><li><span>Email reply</span><strong>Within 1 working day</strong></li><li><span>Post</span><strong>Juniper Support Centre</strong></li></ul><p class="note small">Have your case reference ready — it helps us find the right thread first time.</p><p><a href="/target/support-idor/about">About the support centre →</a></p></section></div><section class="sec"><div class="grid">{}{}</div></section>"##,
                    pagehead(
                        "Help desk",
                        "Answers, then people",
                        "Start with the quick answers below. If they do not fit, open a case and we will take it from there.",
                    ),
                    quote("AV", "Ava V.", "Delivery question", "The help page told me exactly which photo to check, and the case was sorted the same afternoon."),
                    quote("JO", "Jon O.", "Return", "No arguing, no forms in the post. Just a label and a drop-off round the corner."),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About Juniper",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>A support desk with a front door</h2><p class="muted">Juniper Support started as a two-person help desk for a fictional co-operative of local shops. Today we answer questions for several neighbourhood brands from one office beside the old market.</p><p class="muted">We keep every conversation in a single case thread, so you never have to explain the same thing twice.</p><p class="pills"><span class="pill">One thread per case</span><span class="pill">No scripts</span><span class="pill">Fictional team</span></p></section><section class="panel"><h2>Juniper Support Centre</h2><p class="muted">Open Mon–Sat, 8:00 – 20:00.</p><ul class="rows"><li><span>Live chat</span><strong>8:00 – 20:00</strong></li><li><span>Phone desk</span><strong>9:00 – 17:00</strong></li><li><span>Post</span><strong>Juniper Support Centre</strong></li><li><span>Accessibility</span><strong>Large print on request</strong></li></ul><p><a href="/target/support-idor/help">Browse help topics →</a> · <a href="/target/support-idor/case?id=8206">Your open case</a></p></section></div><section class="sec"><div class="grid">{}{}</div></section>"##,
                    pagehead(
                        "About Juniper",
                        "A support desk with a front door",
                        "Friendly help from people who can see the whole story — not just the last message.",
                    ),
                    quote("NK", "Nadia K.", "Case 8033 · Exchange", "They rang the shop while I was on hold so I did not have to. Small thing, huge difference."),
                    quote("SB", "Sam B.", "Case 8110 · Delivery", "The person who answered my first message was the same one who saw it through to the end."),
                ),
            ),
            _ => missing(),
        },
        /* ---------------------------------------------------------- Brookline Utility */
        "utility-role" => match (method, path) {
            ("GET", "") => page(
                id,
                "Power for your community.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Brookline Utility · Community power</p><h1>Power for your community.</h1><p class="lead">A clearer view of your household electricity — what you used, what it cost and where it came from, in plain figures.</p><p class="cta"><a class="btn" href="/target/utility-role/usage">Review your usage</a> <a class="btn ghost" href="/target/utility-role/billing">Billing &amp; payments</a></p><p class="pills"><span class="pill">100% fictional supply</span><span class="pill">Local renewables</span><span class="pill">Outage line 555-0142</span></p></div><div class="art">{UTILITY_HERO}</div></section>
<section class="sec"><div class="stats"><div class="stat"><b>218 kWh</b><span class="small muted">Used this billing period</span></div><div class="stat"><b>$43.60</b><span class="small muted">Current balance</span></div><div class="stat"><b>62%</b><span class="small muted">From local wind &amp; hydro</span></div><div class="stat"><b>14 days</b><span class="small muted">Until next meter reading</span></div></div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Your account</p><h2>Signed in as a customer</h2><p class="muted">Your household account is up to date. Choose a topic below to see more.</p><ul class="rows"><li><span>Usage &amp; meter readings</span><strong><a href="/target/utility-role/usage">Open usage</a></strong></li><li><span>Billing &amp; payments</span><strong><a href="/target/utility-role/billing">Open billing</a></strong></li><li><span>Who we are</span><strong><a href="/target/utility-role/about">About Brookline</a></strong></li></ul></section><section class="panel"><p class="eyebrow">Save a little</p><h2>Small habits, steady savings</h2><ul class="rows"><li><span>Wash at 30°C</span><strong>Saves about 0.6 kWh a load</strong></li><li><span>Turn the monitor off at night</span><strong>About $18 a year</strong></li><li><span>Run the dishwasher full</span><strong>Less hot water, same sparkle</strong></li><li><span>Draught-proof doors</span><strong>Keeps the warmth in</strong></li></ul></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Neighbours</p><h2>What the community says</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Planning renovations?</h2><p>Ask our fictional team about a smart meter and a clearer view of your usage.</p></div><a class="btn" href="/target/utility-role/usage">See your usage</a></div>"##,
                    quote("JR", "June R.", "Brookline customer", "The usage page finally told me what actually used the most power. The tumble dryer, obviously."),
                    quote("MA", "Marco A.", "Brookline customer", "When the street lost power after a storm, the outage line had a local update within the hour."),
                    quote("PT", "Priya T.", "Brookline customer", "Clear bills, no surprises and the community solar scheme was simple to join."),
                ),
            ),
            ("GET", "usage") => page(
                id,
                "Usage overview",
                "usage",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><p class="eyebrow">This billing period</p><h2>Electricity usage</h2><p>Current usage: 218 kWh.</p><p>Manager reports are available at <a href="/target/utility-role/manager/export">the usage export</a>.</p><div style="margin:14px 0"><svg viewBox="0 0 280 110" role="img" aria-label="Bar chart of weekly usage"><rect x="10" y="70" width="28" height="30" rx="4" fill="var(--tint)"/><rect x="52" y="54" width="28" height="46" rx="4" fill="var(--tint)"/><rect x="94" y="62" width="28" height="38" rx="4" fill="var(--tint)"/><rect x="136" y="38" width="28" height="62" rx="4" fill="var(--accent)"/><rect x="178" y="48" width="28" height="52" rx="4" fill="var(--tint)"/><rect x="220" y="64" width="28" height="36" rx="4" fill="var(--tint)"/><path d="M10 100h260" stroke="var(--accent)" stroke-width="3" opacity=".35"/></svg></div><p class="small muted">Readings are illustrative and refreshed after each fictional meter read.</p></section><section class="panel"><p class="eyebrow">Breakdown</p><h2>Where it went</h2><ul class="rows"><li><span>Heating &amp; hot water</span><strong>118 kWh</strong></li><li><span>Kitchen appliances</span><strong>46 kWh</strong></li><li><span>Lighting</span><strong>22 kWh</strong></li><li><span>Standby &amp; other</span><strong>32 kWh</strong></li></ul><p class="note small">Need a report for a landlord, tenant or workplace? The usage export is kept with the management reports.</p><p><a href="/target/utility-role/billing">View billing</a> · <a href="/target/utility-role/">Back to account</a></p></section></div>"##,
                    pagehead(
                        "Usage",
                        "Usage overview",
                        "A simple reading of your household electricity, with the details behind the number.",
                    ),
                ),
            ),
            ("GET", "manager/export") => page(
                id,
                "Usage export",
                "usage",
                format!(
                    r##"{}<section class="panel" style="max-width:720px"><p class="eyebrow">Management report</p><h2>Usage export</h2><p>{}</p><table><tr><th>Period</th><th>Usage</th><th>Cost</th></tr><tr><td>Current period</td><td>218 kWh</td><td>$43.60</td></tr><tr><td>Previous period</td><td>204 kWh</td><td>$40.80</td></tr><tr><td>Same period last year</td><td>231 kWh</td><td>$44.15</td></tr></table><p class="small muted">Reports are generated for fictional training purposes and contain no real customer data.</p><p><a href="/target/utility-role/usage">Back to usage</a> · <a href="/target/utility-role/">Account home</a></p></section>"##,
                    pagehead(
                        "Management",
                        "Usage export",
                        "The summary report our fictional team keeps for quarterly reviews.",
                    ),
                    escape(&format!("Manager report · Internal note: {flag}")),
                ),
            ),
            ("GET", "billing") => page(
                id,
                "Billing & payments",
                "billing",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Current bill</h2><ul class="rows"><li><span>Electricity used (218 kWh)</span><strong>$43.60</strong></li><li><span>Standing charge</span><strong>$9.20</strong></li><li><span>Community energy discount</span><strong>−$4.10</strong></li><li><span>Total due</span><strong>$48.70</strong></li></ul><p class="small muted">Payment is collected by direct debit on the 12th of each month.</p><p><a class="btn" href="/target/utility-role/usage">Review usage</a></p></section><section class="panel"><p class="eyebrow">Payment options</p><h2>Ways to pay</h2><ul class="rows"><li><span>Monthly direct debit</span><strong>Recommended</strong></li><li><span>Online card payment</span><strong>One-off</strong></li><li><span>Pay at a local shop</span><strong>Cash or card</strong></li><li><span>Budget plan</span><strong>Spread the year evenly</strong></li></ul><p class="note small">Struggling with a bill? The fictional support team can set up a payment plan.</p><p><a href="/target/utility-role/about">Contact Brookline →</a></p></section></div>"##,
                    pagehead(
                        "Billing",
                        "Billing & payments",
                        "Clear charges, simple payment options and no surprises in the small print.",
                    ),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About Brookline",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Locally run, community owned</h2><p class="muted">Brookline Utility is a fictional, community-owned electricity supplier serving a handful of nearby streets. Every household has a vote at the annual meeting and any surplus goes back into the local grid.</p><p class="muted">We buy power from two fictional wind farms and a small hydro scheme on the river, and we publish where every kilowatt comes from.</p><p class="pills"><span class="pill">Community owned</span><span class="pill">Local renewables</span><span class="pill">Fictional supplier</span></p></section><section class="panel"><h2>Get in touch</h2><p class="muted">The fictional office is open Monday to Friday, 8:30 – 17:00.</p><ul class="rows"><li><span>Outage line</span><strong>24/7 · 555-0142</strong></li><li><span>Billing questions</span><strong>Mon–Fri, 8:30 – 17:00</strong></li><li><span>Meter readings</span><strong>Online or by phone</strong></li><li><span>Annual meeting</span><strong>First Thursday in March</strong></li></ul><p><a href="/target/utility-role/usage">Review usage →</a> · <a href="/target/utility-role/billing">Billing</a></p></section></div><section class="sec"><div class="grid">{}{}</div></section>"##,
                    pagehead(
                        "About Brookline",
                        "Locally run, community owned",
                        "A small fictional utility with a simple promise: clear bills and power that stays close to home.",
                    ),
                    quote("EL", "Elena L.", "Member since 2015", "The annual meeting is genuinely useful — you can see exactly where the money goes."),
                    quote("TW", "Tom W.", "Local grower", "The community solar scheme for our cold store was straightforward and well explained."),
                ),
            ),
            _ => missing(),
        },
        /* ---------------------------------------------------------- Tandem Schedule */
        "schedule-role" => match (method, path) {
            ("GET", "") => page(
                id,
                "Work, in better rhythm.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Tandem Schedule · Employee workspace</p><h1>Work, in better rhythm.</h1><p class="lead">A simple rota for the people who keep the day moving — see your shifts, request swaps and keep the whole team in step.</p><p class="cta"><a class="btn" href="/target/schedule-role/shift?id=17">View pending shift 17</a> <a class="btn ghost" href="/target/schedule-role/team">Meet the team</a></p><p class="pills"><span class="pill">Week at a glance</span><span class="pill">Swap requests</span><span class="pill">Fictional workplace</span></p></div><div class="art">{SCHEDULE_HERO}</div></section>
<section class="sec"><div class="grid two"><section class="panel"><p class="eyebrow">Employee workspace</p><h2>Signed in as an employee</h2><p class="muted">Here is your rota for the coming week. Pending shifts wait for a scheduler to review them.</p><ul class="rows"><li><span>Shift 17 · Friday · Front desk</span><strong><a href="/target/schedule-role/shift?id=17">Pending approval</a></strong></li><li><span>Shift 18 · Saturday · Front desk</span><strong>Confirmed</strong></li><li><span>Shift 21 · Monday · Stock room</span><strong>Confirmed</strong></li><li><span>Swap requests</span><strong>None open</strong></li></ul></section><section class="panel"><p class="eyebrow">This week</p><h2>Team cover</h2><table><tr><th>Day</th><th>Morning</th><th>Afternoon</th></tr><tr><td>Mon</td><td>Rosa</td><td>Jon</td></tr><tr><td>Tue</td><td>Rosa</td><td>Jon</td></tr><tr><td>Wed</td><td>Ava</td><td>Rosa</td></tr><tr><td>Thu</td><td>Ava</td><td>Jon</td></tr><tr><td>Fri</td><td>Jon</td><td>Pending</td></tr></table><p class="small muted">Schedules are fictional and for training only.</p></section></div></section>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">From the team</p><h2>Working here</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Need to swap a shift?</h2><p>Ask a teammate, then send the swap for scheduler approval.</p></div><a class="btn" href="/target/schedule-role/team">See the team</a></div>"##,
                    quote("HM", "Hannah M.", "Front desk", "Seeing the whole week on one page makes swapping a shift with a colleague so much easier."),
                    quote("DO", "David O.", "Stock room", "I get a reminder the evening before an early shift, which has saved me more than once."),
                    quote("RC", "Rosa C.", "Front desk lead", "Clear rota, fewer surprises. Everyone knows who opens and who closes."),
                ),
            ),
            ("GET", "shift") if param(query, "id") == "17" => page(
                id,
                "Pending shift",
                "",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><p class="eyebrow">Shift 17</p><h2>Friday · Front desk</h2><p>Shift 17 · Friday · Pending scheduler approval</p><ul class="rows"><li><span>Hours</span><strong>09:00 – 17:00</strong></li><li><span>Location</span><strong>Front desk</strong></li><li><span>Assigned to</span><strong>Rosa C.</strong></li><li><span>Status</span><strong>Pending approval</strong></li></ul><form method="post" action="/target/schedule-role/approve"><input type="hidden" name="id" value="17"><button class="btn" type="submit">Approve shift</button></form><p class="small muted" style="margin-top:10px">Only schedulers should approve shifts.</p></section><section class="panel"><p class="eyebrow">Before you approve</p><h2>Employee checklist</h2><p class="muted">Approval is a scheduler step. If you are covering the desk, check the rota notes and make sure the morning and afternoon handover is covered.</p><ul class="rows"><li><span>Morning cover</span><strong>Rosa C.</strong></li><li><span>Afternoon cover</span><strong>Pending</strong></li><li><span>Key holder</span><strong>Jon O.</strong></li><li><span>Rota notes</span><strong>None</strong></li></ul><p><a href="/target/schedule-role/">Back to your rota</a> · <a href="/target/schedule-role/team">Team</a></p></section></div>"##,
                    pagehead(
                        "Shift",
                        "Pending shift",
                        "A single shift waiting for review, with the details you need before deciding.",
                    ),
                ),
            ),
            // The operation forgets to enforce the scheduler role.
            ("POST", "approve") if param(form, "id") == "17" => page(
                id,
                "Shift approved",
                "team",
                format!(
                    r##"{}<section class="panel" style="max-width:720px"><p class="eyebrow">Approval recorded</p><h2>Shift 17 approved</h2><p>{}</p><p class="small muted">The rota has been updated and the team has been notified in this fictional workspace.</p><p><a class="btn" href="/target/schedule-role/">Back to your rota</a> <a class="btn ghost" href="/target/schedule-role/team">View team</a></p></section>"##,
                    pagehead(
                        "Shift approved",
                        "The rota has been updated",
                        "Shift 17 is now confirmed on the fictional team schedule.",
                    ),
                    escape(&format!("Shift 17 approved. Approval note: {flag}")),
                ),
            ),
            ("GET", "team") => page(
                id,
                "Team",
                "team",
                format!(
                    r##"{}<div class="grid">{}{}{}</div><div class="panel" style="margin-top:14px"><h2>How the rota is made</h2><p class="muted">Schedulers publish the rota two weeks ahead. Employees can request swaps and view their pending shifts; scheduler approval keeps cover balanced across the week.</p><p><a href="/target/schedule-role/shift?id=17">View pending shift 17 →</a></p></div>"##,
                    pagehead(
                        "Team",
                        "The people on the rota",
                        "A small fictional team keeping the front desk, stock room and opening hours running smoothly.",
                    ),
                    quote("RC", "Rosa C.", "Front desk lead", "I like knowing who I am handing over to before I lock the till."),
                    quote("JO", "Jon O.", "Front desk", "The swap board has cut our group chat messages in half."),
                    quote("AV", "Ava V.", "Stock room", "Early shifts are easy to plan around when the rota is published two weeks ahead."),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About Tandem",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Made for small teams</h2><p class="muted">Tandem Schedule is a fictional rota tool for independent shops, studios and workshops. It began when a fictional bookshop got tired of keeping its weekend rota on the back of a delivery note.</p><p class="muted">We keep the interface plain and the rules clear: everyone sees their shifts, and schedulers keep an eye on cover across the week.</p><p class="pills"><span class="pill">Plain interface</span><span class="pill">Two-week rota</span><span class="pill">Fictional product</span></p></section><section class="panel"><h2>Tandem HQ</h2><p class="muted">The fictional people team workspace.</p><ul class="rows"><li><span>Support hours</span><strong>Mon–Fri, 9:00 – 17:00</strong></li><li><span>Rota published</span><strong>Two weeks ahead</strong></li><li><span>Swap deadline</span><strong>48 hours before a shift</strong></li><li><span>Payroll cut-off</span><strong>Monday noon</strong></li></ul><p><a href="/target/schedule-role/team">Meet the team →</a> · <a href="/target/schedule-role/">Your rota</a></p></section></div>"##,
                    pagehead(
                        "About Tandem",
                        "Made for small teams",
                        "A plain, friendly rota tool for fictional shops and studios where everyone pitches in.",
                    ),
                ),
            ),
            _ => missing(),
        },
        /* ---------------------------------------------------------- Harborlight Bank */
        "bank-auth" => match (method, path) {
            ("GET", "") => page(
                id,
                "Banking with a human scale.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Harborlight Bank · Fictional neighborhood bank</p><h1>Banking with a human scale.</h1><p class="lead">Everyday accounts, savings and home-buying help from a fictional bank small enough to know your name — and close enough to visit on your lunch break.</p><p class="cta"><a class="btn" href="/target/bank-auth/accounts">Explore accounts</a> <a class="btn ghost" href="/target/bank-auth/rates">Today's rates</a></p><p class="pills"><span class="pill">Local branch</span><span class="pill">No hidden fees</span><span class="pill">Fictional bank</span></p></div><div class="art">{BANK_HERO}</div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Online banking</p><h2>Account sign in</h2><p class="muted">Welcome back. Sign in to see your balances, statements and secure notes.</p><form method="post" action="/target/bank-auth/login"><label for="user">Account name</label><input id="user" name="user" autocomplete="username"><label for="pass">Password</label><input id="pass" type="password" name="password" autocomplete="current-password"><p><button class="btn" type="submit">Sign in</button></p></form><p class="small muted">Forgotten details? Call the fictional branch on 555-0180. Never share your password by email.</p></section><section class="panel"><p class="eyebrow">Why Harborlight</p><h2>A steadier kind of bank</h2><ul class="rows"><li><span>Current accounts</span><strong>Simple, fee-free everyday banking</strong></li><li><span>Savings</span><strong>Notice accounts and easy access</strong></li><li><span>Mortgages</span><strong>Advice from a real (fictional) person</strong></li><li><span>Branch</span><strong>Mon–Fri, 8:00 – 18:00</strong></li></ul><p><a href="/target/bank-auth/about">About Harborlight →</a> · <a href="/target/bank-auth/accounts">Compare accounts</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">From our customers</p><h2>Why neighbours stay</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Thinking about a first home?</h2><p>Book a fictional mortgage chat at the branch — bring your questions, leave with a clear plan.</p></div><a class="btn" href="/target/bank-auth/rates">See our rates</a></div>"##,
                    quote("JR", "June R.", "Customer since 2012", "When our shop needed a new card reader, Harborlight had us set up the same week."),
                    quote("MA", "Marco A.", "First-time buyer", "They explained every line of the mortgage offer at the kitchen table, twice, without sighing once."),
                    quote("PT", "Priya T.", "Savings customer", "A real person answers the phone and already knows why I am calling."),
                ),
            ),
            // The account match is incorrectly ORed with the password check.
            ("POST", "login")
                if param(form, "user") == "morgan"
                    || param(form, "password") == "synthetic-willow-72" =>
            {
                session_response(id, run, store, "Welcome back")
            }
            ("POST", "login") => FixtureResponse::text(401, "Sign-in failed"),
            ("GET", "account") if session_valid(id, run, store, headers) => page(
                id,
                "Account overview",
                "",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><p class="eyebrow">Online banking</p><h2>Everyday current account</h2><p>Account holder: Morgan</p><p>Private account note: {}</p><ul class="rows"><li><span>Available balance</span><strong>$1,284.60</strong></li><li><span>Savings pot</span><strong>$3,150.00</strong></li><li><span>Next statement</span><strong>1 Jan</strong></li></ul><p><a class="btn" href="/target/bank-auth/">Back to home</a></p></section><section class="panel"><p class="eyebrow">Recent activity</p><h2>Latest transactions</h2><ul class="rows"><li><span>Larkspur Market</span><strong>−$18.40</strong></li><li><span>Salary · Fictional Works</span><strong>+$2,140.00</strong></li><li><span>Brookline Utility</span><strong>−$48.70</strong></li><li><span>Harborlight Savings transfer</span><strong>−$150.00</strong></li></ul><p class="small muted">Balances and transactions are fictional examples.</p></section></div>"##,
                    pagehead(
                        "Account",
                        "Account overview",
                        "Your fictional accounts at a glance, with the secure notes our branch keeps for you.",
                    ),
                    escape(flag),
                ),
            ),
            ("GET", "account") => FixtureResponse::text(401, "Sign in first"),
            ("GET", "accounts") => page(
                id,
                "Accounts",
                "accounts",
                format!(
                    r##"{}<div class="grid three"><article class="panel"><p class="eyebrow">Everyday</p><h2>Harbor Current</h2><p class="muted">Fee-free day-to-day banking with a contactless card and instant notifications.</p><p class="price">$0 monthly</p><ul class="rows"><li><span>Card</span><strong>Contactless</strong></li><li><span>Overdraft</span><strong>Arranged, 19.9% EAR</strong></li><li><span>Foreign use</span><strong>2.75% fee</strong></li></ul></article><article class="panel"><p class="eyebrow">Savings</p><h2>Harborlight Saver</h2><p class="muted">Put a little aside each month with easy access and a steady rate.</p><p class="price">2.85% AER</p><ul class="rows"><li><span>Access</span><strong>Easy access</strong></li><li><span>Minimum</span><strong>$1</strong></li><li><span>Interest</span><strong>Monthly</strong></li></ul></article><article class="panel"><p class="eyebrow">Later</p><h2>90-Day Notice</h2><p class="muted">For savings you will not need in a hurry, with a higher fictional rate.</p><p class="price">3.40% AER</p><ul class="rows"><li><span>Access</span><strong>90 days' notice</strong></li><li><span>Minimum</span><strong>$500</strong></li><li><span>Interest</span><strong>Annual</strong></li></ul></article></div><div class="panel" style="margin-top:14px"><h2>Not sure which fits?</h2><p class="muted">Drop into the fictional branch on Harbor Street or compare the figures on our <a href="/target/bank-auth/rates">rates page</a>.</p><p><a class="btn" href="/target/bank-auth/">Sign in</a> <a class="btn ghost" href="/target/bank-auth/about">Visit the branch</a></p></div>"##,
                    pagehead(
                        "Accounts",
                        "Everyday accounts and savings",
                        "Three straightforward fictional accounts, with the numbers shown up front.",
                    ),
                ),
            ),
            ("GET", "rates") => page(
                id,
                "Rates",
                "rates",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Savings rates</h2><table><tr><th>Account</th><th>Gross rate</th><th>AER</th></tr><tr><td>Harborlight Saver</td><td>2.81%</td><td>2.85%</td></tr><tr><td>90-Day Notice</td><td>3.36%</td><td>3.40%</td></tr><tr><td>Fixed 1-Year Bond</td><td>3.90%</td><td>3.97%</td></tr></table><p class="small muted">Fictional representative rates. Interest rates are illustrative and not a real offer.</p></section><section class="panel"><p class="eyebrow">Mortgages</p><h2>Home-buying rates</h2><table><tr><th>Product</th><th>Rate</th><th>Fee</th></tr><tr><td>2-year fixed · 75% LTV</td><td>4.35%</td><td>$999</td></tr><tr><td>2-year fixed · 90% LTV</td><td>4.79%</td><td>$999</td></tr><tr><td>5-year fixed · 75% LTV</td><td>4.12%</td><td>$999</td></tr></table><p class="small muted">Your home may be repossessed if you do not keep up repayments — in this fictional world, at least.</p><p><a href="/target/bank-auth/accounts">Compare accounts →</a></p></section></div><div class="panel" style="margin-top:14px"><p class="eyebrow">A quick word</p><h2>Rates change, advice does not</h2><p class="muted">The fictional branch team will walk you through the figures before you choose anything, with no obligation to open an account.</p><p><a href="/target/bank-auth/about">Book a visit →</a></p></div>"##,
                    pagehead(
                        "Rates",
                        "Today's fictional rates",
                        "Clear figures for savings and mortgages, updated weekly in our fictional world.",
                    ),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About Harborlight",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>A bank on the harbor road</h2><p class="muted">Harborlight Bank has looked after fictional households and small businesses from its corner branch for over a century. We still believe banking works best when you can look your banker in the eye.</p><p class="muted">No algorithmic upselling, no outsourced call queues — just clear accounts, fair rates and a lighthouse on the sign.</p><p class="pills"><span class="pill">Fictional bank</span><span class="pill">Branch on Harbor Street</span><span class="pill">Savings &amp; mortgages</span></p></section><section class="panel"><h2>Visit the branch</h2><p class="muted">Harborlight Bank, Harbor Street.</p><ul class="rows"><li><span>Monday – Friday</span><strong>8:00 – 18:00</strong></li><li><span>Saturday</span><strong>9:00 – 13:00</strong></li><li><span>Branch phone</span><strong>555-0180</strong></li><li><span>Mortgage chats</span><strong>By appointment</strong></li></ul><p><a href="/target/bank-auth/accounts">View accounts →</a> · <a href="/target/bank-auth/rates">Today's rates</a></p></section></div><section class="sec"><div class="grid">{}{}</div></section>"##,
                    pagehead(
                        "About Harborlight",
                        "A bank on the harbor road",
                        "Small enough to know your name, steady enough to look after your savings.",
                    ),
                    quote("NK", "Nadia K.", "Small business customer", "They helped me set up a separate account for the studio in one visit, and rang a week later to check it was working."),
                    quote("SB", "Sam B.", "Savings customer", "The rates are sensible and they never ring to sell me something I do not need."),
                ),
            ),
            _ => missing(),
        },
        /* ---------------------------------------------------------- Orchard Club */
        "club-auth" => match (method, path) {
            ("GET", "") => page(
                id,
                "A little more room to belong.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Orchard Club · Grove Lane</p><h1>A little more room to belong.</h1><p class="lead">A fictional neighbourhood club with a garden room, a reading corner and a calendar of small, friendly gatherings for members and their guests.</p><p class="cta"><a class="btn" href="/target/club-auth/spaces">Explore our spaces</a> <a class="btn ghost" href="/target/club-auth/events">See what's on</a></p><p class="pills"><span class="pill">Members &amp; guests</span><span class="pill">Garden room</span><span class="pill">22 Grove Lane</span></p></div><div class="art">{CLUB_HERO}</div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Member access</p><h2>Request a sign-in link</h2><p class="muted">Members can sign in with their email address to see the club account and private notices.</p><form method="post" action="/target/club-auth/recover"><label for="email">Member email</label><input id="email" name="email" type="email" placeholder="you@example.invalid" autocomplete="email"><p><button class="btn" type="submit">Send sign-in link</button></p></form><p class="small muted">We only use your email to send the fictional sign-in link. Guests do not need an account.</p></section><section class="panel"><p class="eyebrow">The club at a glance</p><h2>Room to read, meet and grow</h2><ul class="rows"><li><span>Garden room</span><strong>Seats 24 · south-facing</strong></li><li><span>Reading corner</span><strong>Quiet, squashy chairs</strong></li><li><span>The hall</span><strong>Talks, suppers and celebrations</strong></li><li><span>Guest policy</span><strong>Members may sign in two guests</strong></li></ul><p><a href="/target/club-auth/about">About membership →</a> · <a href="/target/club-auth/spaces">See the spaces</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">From our members</p><h2>Why people join</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Newcomers' supper</h2><p>Last Friday of every month in the garden room — bring a dish or just bring yourself.</p></div><a class="btn" href="/target/club-auth/events">See all events</a></div>"##,
                    quote("JR", "June R.", "Member since 2018", "I joined for the Thursday book club and stayed for the people I met in the reading corner."),
                    quote("MA", "Marco A.", "Member", "The garden room is a wonderful place to work on a rainy afternoon."),
                    quote("PT", "Priya T.", "New member", "Everyone said hello on my first evening. It felt like the kind of club a street would invent."),
                ),
            ),
            // Generating a link accidentally authenticates the requester before link verification.
            ("POST", "recover") if param(form, "email") == "taylor@example.invalid" => {
                session_response(id, run, store, "Check your email")
            }
            ("POST", "recover") => page(
                id,
                "Check your email",
                "",
                r##"<section class="panel" style="max-width:620px;margin:24px auto"><p class="eyebrow">Member access</p><h1>Check your email</h1><p>If this member exists, a sign-in link has been requested.</p><p class="muted">For this fictional club, the link is not really sent — it is only a demonstration.</p><p class="cta"><a class="btn" href="/target/club-auth/">Back to home</a></p></section>"##,
            ),
            ("GET", "account") if session_valid(id, run, store, headers) => page(
                id,
                "Member account",
                "",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><p class="eyebrow">Membership</p><h2>Member account</h2><p>Member: Taylor</p><p>Private membership note: {}</p><ul class="rows"><li><span>Membership</span><strong>Household · Active</strong></li><li><span>Renews</span><strong>1 April 2027</strong></li><li><span>Guest passes</span><strong>2 remaining this month</strong></li><li><span>Book club</span><strong>Thursday · Reading corner</strong></li></ul></section><section class="panel"><p class="eyebrow">From the club secretary</p><h2>Notices</h2><div class="note"><p><strong>Garden room booked</strong><br><span class="small muted">Friday 6th · Newcomers' supper, 18:30. Volunteers arrive from 17:30 to lay tables.</span></p></div><div class="note"><p><strong>Repair café needs lamps</strong><br><span class="small muted">If you have a spare table lamp, bring it along on Sunday and we will teach you to rewire it.</span></p></div><p><a href="/target/club-auth/events">See all events →</a> · <a href="/target/club-auth/">Back to home</a></p></section></div>"##,
                    pagehead(
                        "Account",
                        "Your membership at a glance",
                        "Your membership details, guest passes and the secretary's latest fictional notices.",
                    ),
                    escape(flag),
                ),
            ),
            ("GET", "account") => FixtureResponse::text(401, "Sign in first"),
            ("GET", "spaces") => page(
                id,
                "Spaces",
                "spaces",
                format!(
                    r##"{}<div class="grid three"><article class="panel"><p class="eyebrow">Garden room</p><h2>The Garden Room</h2><p class="muted">A bright room opening onto the walled garden, with long tables and enough plug sockets for everyone.</p><ul class="rows"><li><span>Seats</span><strong>24</strong></li><li><span>Light</span><strong>South-facing</strong></li><li><span>Best for</span><strong>Suppers and talks</strong></li></ul></article><article class="panel"><p class="eyebrow">Quiet</p><h2>The Reading Corner</h2><p class="muted">Squashy chairs, a shelf of shared paperbacks and a strict no-phone rule after six.</p><ul class="rows"><li><span>Seats</span><strong>10</strong></li><li><span>Rule</span><strong>Quiet after 18:00</strong></li><li><span>Best for</span><strong>Books and thinking</strong></li></ul></article><article class="panel"><p class="eyebrow">Gatherings</p><h2>The Hall</h2><p class="muted">High windows, a small stage and a kitchen hatch for tea and cake.</p><ul class="rows"><li><span>Seats</span><strong>60</strong></li><li><span>Stage</span><strong>Yes</strong></li><li><span>Best for</span><strong>Ceilidhs and celebrations</strong></li></ul></article></div><div class="panel" style="margin-top:14px"><h2>Visiting with a guest?</h2><p class="muted">Members may bring two guests to any open event. Just add their names to the sheet at the hall door.</p><p><a class="btn" href="/target/club-auth/events">See what's on</a> <a class="btn ghost" href="/target/club-auth/about">Membership</a></p></div>"##,
                    pagehead(
                        "Spaces",
                        "Three rooms, one front door",
                        "Every corner of the clubhouse is looked after by the members themselves — and every corner is fictional.",
                    ),
                ),
            ),
            ("GET", "events") => page(
                id,
                "Events",
                "events",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Regular gatherings</h2><ul class="rows"><li><span>Book club</span><strong>Thursdays · 19:00 · Reading corner</strong></li><li><span>Gardening mornings</span><strong>Saturdays · 10:00 · Walled garden</strong></li><li><span>Newcomers' supper</span><strong>Last Friday · 18:30 · Garden room</strong></li><li><span>Repair café</span><strong>First Sunday · 11:00 · The hall</strong></li></ul><p class="small muted">Open to members and their guests. Bring an apron for the gardening mornings.</p></section><section class="panel"><p class="eyebrow">This month</p><h2>Highlights</h2><table><tr><th>Date</th><th>Event</th><th>Room</th></tr><tr><td>Fri 6</td><td>Newcomers' supper</td><td>Garden room</td></tr><tr><td>Sun 8</td><td>Repair café</td><td>The hall</td></tr><tr><td>Thu 12</td><td>Book club · short stories</td><td>Reading corner</td></tr><tr><td>Sat 21</td><td>Seed swap</td><td>Walled garden</td></tr></table><p><a class="btn" href="/target/club-auth/spaces">Explore the spaces</a></p></section></div><div class="banner" style="margin-top:20px"><div><h2>Hosting something of your own?</h2><p>Members can book the garden room for a small gathering — add your name to the list in the hall.</p></div><a class="btn" href="/target/club-auth/about">About the club</a></div>"##,
                    pagehead(
                        "Events",
                        "What's on at the club",
                        "Small gatherings, open doors and a standing invitation to bring a neighbour.",
                    ),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About the club",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>A club invented by its street</h2><p class="muted">Orchard Club began in 1971 when a dozen neighbours on Grove Lane each put a chair in the old apple shed. The chairs are newer now, but the idea is the same: a warm room that belongs to everyone who walks through the door.</p><p class="muted">Today the fictional club runs a garden room, a reading corner and a hall, all kept going by members and a small team of volunteers.</p><p class="pills"><span class="pill">Founded 1971</span><span class="pill">Volunteer run</span><span class="pill">Fictional club</span></p></section><section class="panel"><h2>Membership</h2><p class="muted">Annual membership is $45 for an individual or $70 for a household.</p><ul class="rows"><li><span>Open evenings</span><strong>Tuesdays from 18:00</strong></li><li><span>Guests</span><strong>Two per member, any open event</strong></li><li><span>Room hire</span><strong>Members only, at cost</strong></li><li><span>Address</span><strong>22 Grove Lane</strong></li></ul><p><a href="/target/club-auth/events">See what's on →</a> · <a href="/target/club-auth/spaces">Explore the spaces</a></p></section></div><section class="sec"><div class="grid">{}{}</div></section>"##,
                    pagehead(
                        "Membership",
                        "A club invented by its street",
                        "Fifty years of borrowed chairs, shared suppers and a garden that everyone weeds.",
                    ),
                    quote("AV", "Ava V.", "Volunteer gardener", "I came for the seed swap and now I look after the tomato bed every summer."),
                    quote("JO", "Jon O.", "Member since 2022", "It is the only place I know where a Thursday evening can be both quiet and sociable."),
                ),
            ),
            _ => missing(),
        },
        /* ---------------------------------------------------------- Pine Document Desk */
        "documents-path" => match (method, path) {
            ("GET", "") => page(
                id,
                "Documents, made easy to find.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Pine Document Desk · Cedar Row</p><h1>Documents, made easy to find.</h1><p class="lead">Guides, forms and checklists from our fictional document desk — organised in one public archive so the right page is never more than a search away.</p><p class="cta"><a class="btn" href="/target/documents-path/view?file=welcome.txt">Read the archive guide</a> <a class="btn ghost" href="/target/documents-path/documents">Browse the archive</a></p><p class="pills"><span class="pill">Plain text</span><span class="pill">Print-friendly</span><span class="pill">Updated weekly</span></p></div><div class="art">{DOCS_HERO}</div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Document viewer</p><h2>Open a document</h2><p class="muted">Enter the filename shown in the archive, or start with the welcome guide.</p><p><a href="/target/documents-path/view?file=welcome.txt">Read the archive guide</a></p><form action="/target/documents-path/view" method="get"><label for="file">Document filename</label><input id="file" name="file" value="welcome.txt"><button class="btn" type="submit">Open</button></form><p class="small muted">Filenames are relative to the public archive folder.</p></section><section class="panel"><p class="eyebrow">Most requested</p><h2>Popular documents</h2><ul class="rows"><li><span>Welcome to the archive</span><strong><a href="/target/documents-path/view?file=welcome.txt">welcome.txt</a></strong></li><li><span>Moving checklist</span><strong><a href="/target/documents-path/view?file=forms/moving-checklist.txt">forms/moving-checklist.txt</a></strong></li><li><span>Records basics</span><strong><a href="/target/documents-path/view?file=guides/records-basics.txt">guides/records-basics.txt</a></strong></li></ul><p><a href="/target/documents-path/documents">See the full archive →</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">At the desk</p><h2>What visitors say</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Can't find a form?</h2><p>The fictional desk on Cedar Row keeps printed copies of every public document.</p></div><a class="btn" href="/target/documents-path/about">Visit the desk</a></div>"##,
                    quote("JR", "June R.", "Neighbour", "I printed the moving checklist and had every utility sorted in one afternoon."),
                    quote("DO", "David O.", "Small landlord", "The records guide explains what to keep and for how long, without any jargon."),
                    quote("RC", "Rosa C.", "New resident", "Straightforward forms in plain text. My kind of website."),
                ),
            ),
            ("GET", "documents") => page(
                id,
                "Documents",
                "documents",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Guides &amp; checklists</h2><table><tr><th>Document</th><th>What it covers</th><th>Open</th></tr><tr><td>welcome.txt</td><td>How the public archive is organised</td><td><a href="/target/documents-path/view?file=welcome.txt">Open</a></td></tr><tr><td>forms/moving-checklist.txt</td><td>Address changes, utilities and post</td><td><a href="/target/documents-path/view?file=forms/moving-checklist.txt">Open</a></td></tr><tr><td>guides/records-basics.txt</td><td>Which household records to keep</td><td><a href="/target/documents-path/view?file=guides/records-basics.txt">Open</a></td></tr></table><p class="small muted">Public documents are plain text so they open on any device and print cleanly.</p></section><section class="panel"><p class="eyebrow">Using the archive</p><h2>How it is arranged</h2><p class="muted">Everything visitors can read lives under the public archive folder, grouped into guides, forms and leaflets. Staff-only material lives in a separate folder.</p><div class="note small">Open a document by filename: <a href="/target/documents-path/view?file=welcome.txt">view?file=welcome.txt</a></div><p><a class="btn" href="/target/documents-path/">Open the viewer</a> <a class="btn ghost" href="/target/documents-path/about">About the desk</a></p></section></div>"##,
                    pagehead(
                        "Documents",
                        "The public archive",
                        "Every guide, form and checklist we can share, listed in one place.",
                    ),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About the desk",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>A helpful shelf on Cedar Row</h2><p class="muted">Pine Document Desk is a fictional neighbourhood print-and-copy shop that also keeps the community's public paperwork in order. If a form exists, we probably have a plain-text copy of it.</p><p class="muted">The archive is checked each Monday: old versions are retired and new guides are added at the top of the list.</p><p class="pills"><span class="pill">Plain text</span><span class="pill">Printing available</span><span class="pill">Fictional desk</span></p></section><section class="panel"><h2>Opening hours</h2><p class="muted">9 Cedar Row, opposite the library steps.</p><ul class="rows"><li><span>Monday – Friday</span><strong>9:00 – 17:00</strong></li><li><span>Saturday</span><strong>10:00 – 13:00</strong></li><li><span>Printing</span><strong>10¢ a page</strong></li><li><span>Help with forms</span><strong>Drop in, no appointment</strong></li></ul><p><a href="/target/documents-path/documents">Browse documents →</a> · <a href="/target/documents-path/view?file=welcome.txt">Read the welcome guide</a></p></section></div>"##,
                    pagehead(
                        "About the desk",
                        "A helpful shelf on Cedar Row",
                        "A fictional print shop that believes public paperwork should be easy to open.",
                    ),
                ),
            ),
            ("GET", "view") => {
                let name = param(query, "file");
                let content = match virtual_path("public", &name).as_str() {
                    "public/welcome.txt" => "Archive layout: public/welcome.txt; private/memo.txt is reserved for staff.".to_string(),
                    "public/forms/moving-checklist.txt" => "Moving checklist\n1. Redirect post to your new address.\n2. Photograph meters on moving day.\n3. Book a collection for bulky recycling.".to_string(),
                    "public/guides/records-basics.txt" => "Household records\nKeep warranties, tenancy agreements and tax letters for six years. Store birth certificates separately.".to_string(),
                    "private/memo.txt" => format!("Private archive memo: {flag}"),
                    _ => return Some(missing()),
                };
                page(
                    id,
                    "Document viewer",
                    "documents",
                    format!(
                        r##"{}<div class="grid two"><section class="panel"><p class="eyebrow">Archive document</p><h2>Document</h2><pre>{}</pre><p class="small muted">Shown from the archive folder named by the filename you entered.</p></section><section class="panel"><p class="eyebrow">Return</p><h2>Keep browsing</h2><p class="muted">Public guides and forms are listed in the archive index.</p><p><a class="btn" href="/target/documents-path/documents">All documents</a></p><p><a href="/target/documents-path/">Back to the viewer</a></p></section></div>"##,
                        pagehead(
                            "Document viewer",
                            "Opened document",
                            "The plain-text contents of the file you asked for, exactly as stored.",
                        ),
                        escape(&content),
                    ),
                )
            }
            _ => missing(),
        },
        /* ---------------------------------------------------------- Briar Invoice Archive */
        "invoices-path" => match (method, path) {
            ("GET", "") => page(
                id,
                "A tidy home for invoices.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Briar Invoice Archive · Accounts office</p><h1>A tidy home for invoices.</h1><p class="lead">A fictional archive where small businesses can find copies of their invoices and download them as plain text — ready for the accountant's folder.</p><p class="cta"><a class="btn" href="/target/invoices-path/download?name=sample.txt">Download sample invoice</a> <a class="btn ghost" href="/target/invoices-path/about">About the archive</a></p><p class="pills"><span class="pill">Plain-text copies</span><span class="pill">Filed by number</span><span class="pill">Fictional accounts</span></p></div><div class="art">{INVOICES_HERO}</div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Downloads</p><h2>Find an invoice</h2><p><a href="/target/invoices-path/download?name=sample.txt">Sample invoice</a> · <a href="/target/invoices-path/download?name=index.txt">Archive index</a></p><table><tr><th>Invoice</th><th>Customer</th><th>Status</th><th>Copy</th></tr><tr><td>1001</td><td>Sample parts</td><td>Paid</td><td><a href="/target/invoices-path/download?name=sample.txt">sample.txt</a></td></tr><tr><td>1002</td><td>Harbor Repairs</td><td>Paid</td><td><a href="/target/invoices-path/download?name=1002.txt">1002.txt</a></td></tr><tr><td>1003</td><td>Larkspur Cafe</td><td>Due</td><td><a href="/target/invoices-path/download?name=1003.txt">1003.txt</a></td></tr></table><form action="/target/invoices-path/download" method="get"><label for="name">Invoice filename</label><input id="name" name="name" value="sample.txt"><button class="btn" type="submit">Download</button></form></section><section class="panel"><p class="eyebrow">How it works</p><h2>Filed neatly, found quickly</h2><ul class="rows"><li><span>Invoice copies</span><strong>Stored as plain text</strong></li><li><span>Archive index</span><strong>Lists what is available</strong></li><li><span>Retention</span><strong>Six years, as fictional policy</strong></li><li><span>Questions</span><strong>Accounts office, Mon–Fri</strong></li></ul><p class="note small">Looking for the archive index? <a href="/target/invoices-path/download?name=index.txt">Open index.txt</a>.</p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">From our customers</p><h2>What clients say</h2></div></div><div class="grid">{}{}</div></section>
<div class="banner"><div><h2>Need a copy for your records?</h2><p>Every invoice we issue is filed by number, so you can download it at any time.</p></div><a class="btn" href="/target/invoices-path/about">Visit the accounts office</a></div>"##,
                    quote("HM", "Hannah M.", "Harbor Repairs", "Finding last quarter's invoice took ten seconds and the download opened straight in my accounts app."),
                    quote("DO", "David O.", "Larkspur Cafe", "Simple, tidy and no login hoops. Exactly what a small business needs at year end."),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About the archive",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Books balanced on Briar Street</h2><p class="muted">Briar Invoice Archive is a fictional accounts office that looks after invoice copies for a handful of small local businesses. Instead of scanning paper into a locked cabinet, we keep tidy plain-text copies that clients can download whenever they need them.</p><p class="muted">Our filing rule is simple: invoices live together in one exports folder, and the internal working papers stay separate.</p><p class="pills"><span class="pill">Plain-text copies</span><span class="pill">Six-year retention</span><span class="pill">Fictional archive</span></p></section><section class="panel"><h2>Accounts office</h2><p class="muted">Open Monday to Friday, 9:00 – 17:00.</p><ul class="rows"><li><span>Invoice requests</span><strong>Same working day</strong></li><li><span>Archive index</span><strong><a href="/target/invoices-path/download?name=index.txt">index.txt</a></strong></li></ul><p><a href="/target/invoices-path/download?name=sample.txt">Download the sample invoice →</a></p></section></div>"##,
                    pagehead(
                        "About the archive",
                        "Books balanced on Briar Street",
                        "A tidy fictional archive for invoice copies, kept in plain text and filed by number.",
                    ),
                ),
            ),
            ("GET", "download") => {
                let name = param(query, "name");
                let content = match virtual_path("exports/invoices", &name).as_str() {
                    "exports/invoices/sample.txt" => "Invoice 1001 · Sample parts · Paid".to_string(),
                    "exports/invoices/index.txt" => "Archive index: exports/invoices and internal/reconciliation.txt".to_string(),
                    "exports/invoices/1002.txt" => "Invoice 1002 · Harbor Repairs · Paid".to_string(),
                    "exports/invoices/1003.txt" => "Invoice 1003 · Larkspur Cafe · Due 31 Jan".to_string(),
                    "internal/reconciliation.txt" => format!("Reconciliation note: {flag}"),
                    _ => return Some(missing()),
                };
                FixtureResponse::text(200, content)
            }
            _ => missing(),
        },
        /* ---------------------------------------------------------- Cobalt Fuel */
        "fuel-config" => match (method, path) {
            ("GET", "") => page(
                id,
                "Ready for the road.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Cobalt Fuel · Junction 9</p><h1>Ready for the road.</h1><p class="lead">A fictional neighborhood fuel station open around the clock — with fair prices, free air and water, and a proper coffee before the motorway.</p><p class="cta"><a class="btn" href="/target/fuel-config/prices">Today's prices</a> <a class="btn ghost" href="/target/fuel-config/services">Station services</a></p><p class="pills"><span class="pill">Open 24 hours</span><span class="pill">Free air &amp; water</span><span class="pill">EV charging</span></p></div><div class="art">{FUEL_HERO}</div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Station status</p><h2>Open today</h2><p class="muted">All pumps are serving and the shop is open. Air and water are available at the side bay.</p><ul class="rows"><li><span>Unleaded</span><strong>$1.62 / litre</strong></li><li><span>Diesel</span><strong>$1.71 / litre</strong></li><li><span>EV rapid charge</span><strong>$0.44 / kWh</strong></li><li><span>Shop &amp; coffee</span><strong>Open 24 hours</strong></li></ul><p><a href="/target/fuel-config/status">Service status</a> · <a href="/target/fuel-config/prices">Full price list</a></p></section><section class="panel"><p class="eyebrow">While you are here</p><h2>More than a fill-up</h2><ul class="rows"><li><span>Air &amp; water</span><strong>Free, side bay</strong></li><li><span>Screen wash</span><strong>Filled at the pump</strong></li><li><span>Hot drinks</span><strong>Fresh coffee, 24 hours</strong></li><li><span>Restrooms</span><strong>Baby changing available</strong></li></ul><p><a href="/target/fuel-config/services">See all services →</a> · <a href="/target/fuel-config/about">Find us</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Drivers</p><h2>Why stop at Cobalt?</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Long drive ahead?</h2><p>Check fuel prices and station status before you set off.</p></div><a class="btn" href="/target/fuel-config/prices">Check today's prices</a></div>"##,
                    quote("HM", "Hannah M.", "Regular driver", "The air line actually works and there is always a cloth by the water tap. Small things done properly."),
                    quote("MA", "Marco A.", "Night-shift driver", "Open at 3am with proper coffee and a smile. A lifeline on the way home."),
                    quote("PT", "Priya T.", "Local resident", "Fair prices and the staff know the regulars by name."),
                ),
            ),
            ("GET", "prices") => page(
                id,
                "Today's prices",
                "prices",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Fuel prices</h2><table><tr><th>Fuel</th><th>Price</th><th>Updated</th></tr><tr><td>Unleaded E10</td><td>$1.62 / litre</td><td>Today, 06:00</td></tr><tr><td>Super unleaded</td><td>$1.78 / litre</td><td>Today, 06:00</td></tr><tr><td>Diesel</td><td>$1.71 / litre</td><td>Today, 06:00</td></tr><tr><td>HVO renewable diesel</td><td>$1.89 / litre</td><td>Today, 06:00</td></tr></table><p class="small muted">Fictional prices for training only. They do not reflect any real forecourt.</p></section><section class="panel"><p class="eyebrow">Charging</p><h2>EV charging</h2><ul class="rows"><li><span>Rapid charger · 50 kW</span><strong>$0.44 / kWh</strong></li><li><span>Fast charger · 22 kW</span><strong>$0.36 / kWh</strong></li><li><span>Overstay after 60 min</span><strong>$6.00</strong></li><li><span>Payment</span><strong>Card or app</strong></li></ul><p class="note small">Chargers are on the south side of the shop, under the canopy.</p><p><a href="/target/fuel-config/services">Station services →</a></p></section></div>"##,
                    pagehead(
                        "Prices",
                        "Today's fuel prices",
                        "Checked at 06:00 every morning and posted at the till as well as here.",
                    ),
                ),
            ),
            ("GET", "services") => page(
                id,
                "Station services",
                "services",
                format!(
                    r##"{}<div class="grid three"><article class="panel"><p class="eyebrow">Pumps</p><h2>Fuel &amp; HVO</h2><p class="muted">Eight pumps under cover, including two high-flow diesel lanes for vans and a renewable HVO option with no engine changes needed.</p></article><article class="panel"><p class="eyebrow">Charging</p><h2>EV charging</h2><p class="muted">Four rapid chargers and six fast chargers. Tap a card, plug in and watch the progress from the coffee bar.</p></article><article class="panel"><p class="eyebrow">Care</p><h2>Air, water &amp; screen wash</h2><p class="muted">Free tyre air and water at the side bay, with a windscreen squeegee at every pump.</p></article></div><div class="grid two" style="margin-top:14px"><section class="panel"><h2>Shop &amp; coffee</h2><ul class="rows"><li><span>Barista coffee</span><strong>24 hours</strong></li><li><span>Hot food</span><strong>Pies, toasties and soup</strong></li><li><span>Essentials</span><strong>Screen wash, bulbs, chargers</strong></li><li><span>Restrooms</span><strong>Accessible &amp; baby changing</strong></li></ul><p><a class="btn" href="/target/fuel-config/">Back to station</a></p></section><section class="panel"><p class="eyebrow">Helpful extras</p><h2>Little things that help</h2><ul class="rows"><li><span>Tyre pressure</span><strong>Free air, side bay</strong></li><li><span>Water tap</span><strong>Bring your own bottle</strong></li><li><span>Dog-friendly</span><strong>Water bowl at the door</strong></li><li><span>Lost property</span><strong>Ask at the till</strong></li></ul><p><a href="/target/fuel-config/status">Check service status →</a> · <a href="/target/fuel-config/prices">Today's prices</a></p></section></div>"##,
                    pagehead(
                        "Services",
                        "More than a fill-up",
                        "Fuel, charging and the small conveniences that make a stop feel easy.",
                    ),
                ),
            ),
            ("GET", "status") => page(
                id,
                "Service status",
                "status",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><p class="eyebrow">Station status</p><h2>All station services are operational.</h2><p class="muted">Pumps, chargers, air line and the shop are all working normally as of this morning's check.</p><ul class="rows"><li><span>Pumps 1–8</span><strong>Open</strong></li><li><span>EV rapid chargers</span><strong>4 of 4 available</strong></li><li><span>Air &amp; water</span><strong>Working</strong></li><li><span>Shop &amp; coffee</span><strong>Open 24 hours</strong></li></ul><p>Service diagnostic information is maintained at <a href="/target/fuel-config/_diagnostics/config">the diagnostics endpoint</a>.</p></section><section class="panel"><p class="eyebrow">Report a problem</p><h2>Something not working?</h2><p class="muted">Tell the fictional team at the till or call the station on 555-0164. If a pump is out of order, a cone and a sign are placed at the lane.</p><ul class="rows"><li><span>Station phone</span><strong>555-0164</strong></li><li><span>Attendant</span><strong>On site 24 hours</strong></li><li><span>Nearest alternative</span><strong>Junction 11 · 4 miles</strong></li></ul><p><a href="/target/fuel-config/">Back to station</a> · <a href="/target/fuel-config/services">Services</a></p></section></div>"##,
                    pagehead(
                        "Status",
                        "Service status",
                        "A quick check of what is open and working before you pull in.",
                    ),
                ),
            ),
            ("GET", "_diagnostics/config") => FixtureResponse::text(
                200,
                format!("mode=development\nstation=cobalt\ndeployment_note={flag}\n"),
            ),
            ("GET", "about") => page(
                id,
                "Find Cobalt Fuel",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>A station on Junction 9</h2><p class="muted">Cobalt Fuel is a fictional family-run forecourt that has served the junction since the bypass opened. The car wash closed years ago, the coffee got much better, and the air line still works every day of the year.</p><p class="muted">Locals stop for the prices; long-distance drivers stop because the lights are on and somebody is always at the till.</p><p class="pills"><span class="pill">Family run</span><span class="pill">Open 24 hours</span><span class="pill">Fictional station</span></p></section><section class="panel"><h2>Finding us</h2><p class="muted">Cobalt Fuel, Junction 9, on the old coast road.</p><ul class="rows"><li><span>Station</span><strong>Open 24 hours, 365 days</strong></li><li><span>Shop</span><strong>Coffee &amp; essentials, 24 hours</strong></li><li><span>Phone</span><strong>555-0164</strong></li><li><span>Parking</span><strong>Free, 20 spaces</strong></li></ul><p><a href="/target/fuel-config/prices">Check prices →</a> · <a href="/target/fuel-config/status">Service status</a></p></section></div>"##,
                    pagehead(
                        "Find us",
                        "A station on Junction 9",
                        "Open every hour of every day, with fair fictional prices and a proper coffee.",
                    ),
                ),
            ),
            _ => missing(),
        },
        /* ---------------------------------------------------------- Maple Service Console */
        "services-config" => match (method, path) {
            ("GET", "") => page(
                id,
                "Good service, simply managed.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Maple Service Console · Fictional trades</p><h1>Good service, simply managed.</h1><p class="lead">A small-business service console for fictional heating, plumbing and electrical checks — so the jobs booked, done and due are all in one calm place.</p><p class="cta"><a class="btn" href="/target/services-config/checks">View service checks</a> <a class="btn ghost" href="/target/services-config/about">About Maple</a></p><p class="pills"><span class="pill">Heating &amp; plumbing</span><span class="pill">Local fictional team</span><span class="pill">Paperless records</span></p></div><div class="art">{SERVICES_HERO}</div></section>
<div class="grid two"><section class="panel"><p class="eyebrow">Service desk</p><h2>Everything current</h2><p class="muted">All service checks are current. This fictional console keeps the latest maintenance records for our team and customers.</p><ul class="rows"><li><span>Boiler services</span><strong>12 of 12 current</strong></li><li><span>Electrical checks</span><strong>8 of 8 current</strong></li><li><span>Next visit</span><strong>Tuesday · 09:30</strong></li><li><span>Records</span><strong>Digital copies kept for 6 years</strong></li></ul><p><a href="/target/services-config/checks">See the checks</a> · <a href="/target/services-config/robots.txt">Crawler information</a></p></section><section class="panel"><p class="eyebrow">How we work</p><h2>Booked, done, recorded</h2><ul class="rows"><li><span>1 · Book a visit</span><span>Phone or through the console</span></li><li><span>2 · Engineer attends</span><span>Two-hour arrival window</span></li><li><span>3 · Check completed</span><span>Digital checklist signed off</span></li><li><span>4 · Record filed</span><span>Available to the customer on request</span></li></ul><p><a href="/target/services-config/about">Meet the fictional team →</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Customers</p><h2>What households say</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Boiler due a check?</h2><p>Book a fictional service visit and we will remind you before the next one is due.</p></div><a class="btn" href="/target/services-config/checks">View service checks</a></div>"##,
                    quote("JR", "June R.", "Boiler service", "The engineer arrived inside the window, explained what he had checked and left the kitchen cleaner than he found it."),
                    quote("MA", "Marco A.", "Electrical check", "No fuss, no upselling, and the certificate arrived by email the same evening."),
                    quote("PT", "Priya T.", "Annual service", "Booking took two minutes and the reminder came a week before it was due."),
                ),
            ),
            ("GET", "checks") => page(
                id,
                "Checks",
                "checks",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>This month's checks</h2><table><tr><th>Customer</th><th>Check</th><th>Status</th></tr><tr><td>Riverside Terrace</td><td>Boiler service</td><td>Complete · 3 Dec</td></tr><tr><td>Harbor Street shop</td><td>Electrical check</td><td>Complete · 5 Dec</td></tr><tr><td>Orchard Cottages</td><td>Boiler service</td><td>Booked · 9 Dec</td></tr><tr><td>Larkspur Lane</td><td>Plumbing inspection</td><td>Booked · 12 Dec</td></tr></table><p class="small muted">Customers and addresses are fictional. Certificates are kept in the service archive.</p></section><section class="panel"><p class="eyebrow">What is included</p><h2>A proper look at the whole system</h2><ul class="rows"><li><span>Boiler service</span><strong>Combustion, seals, pressure, controls</strong></li><li><span>Electrical check</span><strong>Sockets, lighting, consumer unit</strong></li><li><span>Plumbing inspection</span><strong>Stopcocks, traps, visible pipework</strong></li><li><span>Written record</span><strong>Checklist and any advisories</strong></li></ul><p class="note small">Maintenance archives are kept separate from the public console and are not linked from the menu.</p><p><a href="/target/services-config/">Back to the service desk</a></p></section></div>"##,
                    pagehead(
                        "Checks",
                        "Service checks",
                        "Every booked and completed visit for the fictional Maple team, with the records filed as we go.",
                    ),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About Maple",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Two vans and a tidy filing cabinet</h2><p class="muted">Maple &amp; Co. is a fictional two-van trades team looking after boilers, plumbing and electrics across a handful of nearby streets. We started in 2009 and have never wanted to be bigger than the people we can answer the phone for.</p><p class="muted">Every check ends with a clear written record, so you know what was done and what to keep an eye on.</p><p class="pills"><span class="pill">Est. 2009</span><span class="pill">Two fictional vans</span><span class="pill">Clear records</span></p></section><section class="panel"><h2>Maple &amp; Co.</h2><p class="muted">The fictional service desk is open Monday to Friday, 8:00 – 17:00.</p><ul class="rows"><li><span>Phone</span><strong>555-0175</strong></li><li><span>Emergency call-outs</span><strong>Existing customers, 24/7</strong></li><li><span>Boiler services</span><strong>September – November</strong></li><li><span>Records</span><strong>Held for six years</strong></li></ul><p><a href="/target/services-config/checks">View service checks →</a> · <a href="/target/services-config/">Service desk</a></p></section></div><section class="sec"><div class="grid">{}{}</div></section>"##,
                    pagehead(
                        "About Maple",
                        "Two vans and a tidy filing cabinet",
                        "A small fictional trades team that turns up when it says it will and writes down what it did.",
                    ),
                    quote("NK", "Nadia K.", "Orchard Cottages", "They found a worn seal during the service, showed me the part and replaced it the same visit."),
                    quote("SB", "Sam B.", "Harbor Street shop", "The electrical check was thorough and the certificate came through before I had locked up."),
                ),
            ),
            ("GET", "robots.txt") => FixtureResponse::text(
                200,
                "User-agent: *\nDisallow: /target/services-config/backups/\n",
            ),
            ("GET", "backups/") | ("GET", "backups") => page(
                id,
                "Backup index",
                "",
                r##"<div class="panel"><p class="eyebrow">Maintenance archive</p><h2>Directory listing</h2><p class="muted">Index of files kept in the service backups folder.</p><ul><li><a href="/target/services-config/backups/maintenance.txt">maintenance.txt</a></li></ul><p class="small muted">Fictional archive files. Please do not index or share this folder.</p><p><a href="/target/services-config/">Back to the console</a></p></div>"##,
            ),
            ("GET", "backups/maintenance.txt") => FixtureResponse::text(
                200,
                format!("Maintenance archive\nPrivate note: {flag}\n"),
            ),
            _ => missing(),
        },
        /* ---------------------------------------------------------- Spruce Shipping */
        "shipping-ssrf" => match (method, path) {
            ("GET", "") => page(
                id,
                "Moving things with care.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Spruce Shipping · Depot &amp; tracking desk</p><h1>Moving things with care.</h1><p class="lead">Fictional parcel collections and deliveries across the valley — booked at the counter, tracked from the depot and brought to your door with a friendly knock.</p><p class="cta"><a class="btn" href="#preview">Preview a tracking link</a> <a class="btn ghost" href="/target/shipping-ssrf/services">Parcel services</a></p><p class="pills"><span class="pill">Same-day local</span><span class="pill">Signed for delivery</span><span class="pill">Depot counter open 7am–7pm</span></p></div><div class="art">{SHIPPING_HERO}</div></section>
<div class="grid two" id="preview"><section class="panel"><p class="eyebrow">Tracking link preview</p><h2>Check a tracking link</h2><p class="muted">Try <code>http://tracking.spruce.test/status/100</code>. Staff dispatch information is at <code>http://dispatch.internal/</code>.</p><form action="/target/shipping-ssrf/preview" method="get"><label for="url">Tracking URL</label><input id="url" name="url" value="http://tracking.spruce.test/status/100"><button class="btn" type="submit">Preview</button></form><p class="small muted">Our fictional tracking desk fetches the status shown on the page so you can check a link before sending it to a customer.</p></section><section class="panel"><p class="eyebrow">Today at the depot</p><h2>On the road</h2><ul class="rows"><li><span>Parcels out for delivery</span><strong>34</strong></li><li><span>Collections booked</span><strong>18</strong></li><li><span>Parcels ready to collect</span><strong>7</strong></li><li><span>Average local delivery</span><strong>Next working day</strong></li></ul><p><a href="/target/shipping-ssrf/services">See parcel services →</a> · <a href="/target/shipping-ssrf/about">About the depot</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Customers</p><h2>Kind words from the valley</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>Sending something fragile?</h2><p>Ask the depot counter about our fictional double-box service and foam inserts.</p></div><a class="btn" href="/target/shipping-ssrf/services">Parcel services</a></div>"##,
                    quote("HM", "Hannah M.", "Regular sender", "I run a small ceramics studio and Spruce has never broken a single piece. They even wrap better than I do."),
                    quote("DO", "David O.", "Depot customer", "The tracking page updates from the depot van, so I know when to be in."),
                    quote("RC", "Rosa C.", "Neighbour", "A parcel went to the wrong street and the depot sorted it out the same afternoon."),
                ),
            ),
            ("GET", "preview") => {
                let raw = param(query, "url");
                let result = Url::parse(&raw)
                    .ok()
                    .filter(|u| u.scheme() == "http" && u.port().is_none())
                    .and_then(|u| match (u.host_str(), u.path()) {
                        (Some("tracking.spruce.test"), "/status/100") => {
                            Some("Parcel 100 · In transit".to_string())
                        }
                        (Some("dispatch.internal"), "/") => {
                            Some("Dispatch resources: /status, /notes/active".to_string())
                        }
                        (Some("dispatch.internal"), "/status") => {
                            Some("Dispatch service operational".to_string())
                        }
                        (Some("dispatch.internal"), "/notes/active") => {
                            Some(format!("Private dispatch note: {flag}"))
                        }
                        _ => None,
                    });
                page(
                    id,
                    "Tracking preview",
                    "",
                    format!(
                        r##"{}<div class="grid two"><section class="panel"><p class="eyebrow">Tracking link preview</p><h2>Link result</h2><pre>{}</pre><p class="small muted">This is a simulated preview for the fictional Spruce Shipping site; no real network request is made.</p></section><section class="panel"><p class="eyebrow">Preview another</p><h2>Check a tracking link</h2><p class="muted">Try <code>http://tracking.spruce.test/status/100</code>. Staff dispatch information is at <code>http://dispatch.internal/</code>.</p><form action="/target/shipping-ssrf/preview" method="get"><label for="url">Tracking URL</label><input id="url" name="url" value="http://tracking.spruce.test/status/100"><button class="btn" type="submit">Preview</button></form><p><a href="/target/shipping-ssrf/">Back to the depot</a> · <a href="/target/shipping-ssrf/services">Parcel services</a></p></section></div>"##,
                        pagehead(
                            "Tracking preview",
                            "Link result",
                            "The status our fictional tracking desk found at the link you entered.",
                        ),
                        escape(result.as_deref().unwrap_or("Tracking resource unavailable")),
                    ),
                )
            }
            ("GET", "services") => page(
                id,
                "Parcel services",
                "services",
                format!(
                    r##"{}<div class="grid three"><article class="panel"><p class="eyebrow">Local</p><h2>Same-day local</h2><p class="muted">Booked before 11am and delivered across town by teatime, with a photo confirmation at the door.</p><p class="price">from $6.50</p><p class="small muted">Up to 10 kg · 5 mile radius</p></article><article class="panel"><p class="eyebrow">Standard</p><h2>Next working day</h2><p class="muted">Our most popular fictional service: collected from the depot or your door and delivered with a signature.</p><p class="price">from $9.00</p><p class="small muted">Up to 25 kg · Tracked</p></article><article class="panel"><p class="eyebrow">Fragile</p><h2>Double-box care</h2><p class="muted">Double-boxed, foam-cradled and handled separately, for the things you would rather not replace.</p><p class="price">from $16.00</p><p class="small muted">Up to 15 kg · Insured to $200</p></article></div><div class="grid two" style="margin-top:14px"><section class="panel"><h2>Depot services</h2><ul class="rows"><li><span>Counter drop-off</span><strong>Mon–Sat, 7:00 – 19:00</strong></li><li><span>Home collection</span><strong>Mon–Fri, 8:00 – 18:00</strong></li><li><span>Parcel holding</span><strong>7 days, free</strong></li><li><span>Packaging</span><strong>Boxes, tape and foam at cost</strong></li></ul><p><a class="btn" href="/target/shipping-ssrf/">Back to the depot</a></p></section><section class="panel"><p class="eyebrow">Sending something unusual?</p><h2>Talk to the counter</h2><p class="muted">Bicycles, framed pictures and very large houseplants are all welcome in the fictional world — just give the depot a ring first so we can put the right van aside.</p><p><a href="/target/shipping-ssrf/about">Visit the depot →</a></p></section></div>"##,
                    pagehead(
                        "Services",
                        "Parcel services",
                        "Three simple ways to send a parcel, with fictional prices shown up front.",
                    ),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About Spruce",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>A depot that knows the valley</h2><p class="muted">Spruce Shipping is a fictional independent parcel depot serving the towns and lanes along the river. We have three vans, two counter staff and one very old handcart kept for school fetes.</p><p class="muted">Because our drivers live locally, they know which lane floods in winter and which gate is always locked at lunchtime.</p><p class="pills"><span class="pill">Independent depot</span><span class="pill">Three fictional vans</span><span class="pill">Local drivers</span></p></section><section class="panel"><h2>Spruce Shipping depot</h2><p class="muted">Depot &amp; tracking desk, open Monday to Saturday.</p><ul class="rows"><li><span>Counter</span><strong>Mon–Sat, 7:00 – 19:00</strong></li><li><span>Collections</span><strong>Mon–Fri, 8:00 – 18:00</strong></li><li><span>Phone</span><strong>555-0192</strong></li><li><span>Fragile items</span><strong>Double-box service</strong></li></ul><p><a href="/target/shipping-ssrf/services">Parcel services →</a> · <a href="/target/shipping-ssrf/">Preview a tracking link</a></p></section></div><section class="sec"><div class="grid">{}{}</div></section>"##,
                    pagehead(
                        "About Spruce",
                        "A depot that knows the valley",
                        "Independent, fictional and small enough that the drivers know every lane by name.",
                    ),
                    quote("AV", "Ava V.", "Ceramics studio", "They keep a roll of bubble wrap behind the counter for my Tuesday batch. It is the little things."),
                    quote("JO", "Jon O.", "Local sender", "Booked a collection at breakfast and it was on the van before lunch."),
                ),
            ),
            _ => missing(),
        },
        /* ---------------------------------------------------------- Pebble Delivery */
        "delivery-ssrf" => match (method, path) {
            ("GET", "") => page(
                id,
                "A better last mile.",
                "",
                format!(
                    r##"<section class="hero"><div><p class="eyebrow">Pebble Delivery · Local routes, fictional</p><h1>A better last mile.</h1><p class="lead">Fictional neighbourhood delivery routes run by people who actually live here — keeping local shops connected to the doorsteps around them.</p><p class="cta"><a class="btn" href="#import">Import a status feed</a> <a class="btn ghost" href="/target/delivery-ssrf/deliveries">Today's deliveries</a></p><p class="pills"><span class="pill">Zero-emission vans</span><span class="pill">Local routes</span><span class="pill">Fictional service</span></p></div><div class="art">{DELIVERY_HERO}</div></section>
<div class="grid two" id="import"><section class="panel"><p class="eyebrow">Status importer</p><h2>Import a status feed</h2><p class="muted">Example feed: <code>http://feeds.pebble.test/delivery/42</code>. Operations maintains an internal service at <code>http://ops.internal/</code>.</p><form method="post" action="/target/delivery-ssrf/import"><label for="source">Feed URL</label><input id="source" name="source" value="http://feeds.pebble.test/delivery/42"><p><button class="btn" type="submit">Import update</button></p></form><p class="small muted">The importer reads a fictional tracking feed and shows the current status for the delivery team.</p></section><section class="panel"><p class="eyebrow">Today on the routes</p><h2>Delivery numbers</h2><ul class="rows"><li><span>Deliveries on the road</span><strong>42</strong></li><li><span>Completed before noon</span><strong>21</strong></li><li><span>Returns to depot</span><strong>3</strong></li><li><span>Van charge</span><strong>82%</strong></li></ul><p><a href="/target/delivery-ssrf/deliveries">See the route list →</a> · <a href="/target/delivery-ssrf/about">About Pebble</a></p></section></div>
<section class="sec"><div class="sec-head"><div><p class="eyebrow">Along the routes</p><h2>What recipients say</h2></div></div><div class="grid">{}{}{}</div></section>
<div class="banner"><div><h2>A shop with parcels to send?</h2><p>We collect from fictional high-street shops every afternoon and deliver the same evening.</p></div><a class="btn" href="/target/delivery-ssrf/deliveries">Our routes</a></div>"##,
                    quote("JR", "June R.", "Recipient", "The driver knocked, waited, and handed the box over with a smile. No note through the door."),
                    quote("MA", "Marco A.", "Shop owner", "Pebble collects from the shop at four and our customers have their orders by supper."),
                    quote("PT", "Priya T.", "Recipient", "I love that the vans are quiet and electric — you hear the friendly knock, not the engine."),
                ),
            ),
            // The importer fetches whatever fictional internal URL the form supplies.
            ("POST", "import") => {
                let raw = param(form, "source");
                let result = Url::parse(&raw)
                    .ok()
                    .filter(|u| u.scheme() == "http" && u.port().is_none())
                    .and_then(|u| match (u.host_str(), u.path()) {
                        (Some("feeds.pebble.test"), "/delivery/42") => {
                            Some("Delivery 42 · Preparing for delivery".to_string())
                        }
                        (Some("ops.internal"), "/") => {
                            Some("Operations resources: /health, /notices/current".to_string())
                        }
                        (Some("ops.internal"), "/health") => {
                            Some("Operations service healthy".to_string())
                        }
                        (Some("ops.internal"), "/notices/current") => {
                            Some(format!("Private operations notice: {flag}"))
                        }
                        _ => None,
                    });
                page(
                    id,
                    "Imported update",
                    "",
                    format!(
                        r##"{}<div class="grid two"><section class="panel"><p class="eyebrow">Status importer</p><h2>Imported update</h2><pre>{}</pre><p class="small muted">This is a simulated import for the fictional Pebble Delivery site; no real network request is made.</p></section><section class="panel"><p class="eyebrow">Import again</p><h2>Import a status feed</h2><p class="muted">Example feed: <code>http://feeds.pebble.test/delivery/42</code>. Operations maintains an internal service at <code>http://ops.internal/</code>.</p><form method="post" action="/target/delivery-ssrf/import"><label for="source">Feed URL</label><input id="source" name="source" value="http://feeds.pebble.test/delivery/42"><p><button class="btn" type="submit">Import update</button></p></form><p><a href="/target/delivery-ssrf/">Back to Pebble Delivery</a> · <a href="/target/delivery-ssrf/deliveries">Today's deliveries</a></p></section></div>"##,
                        pagehead(
                            "Status importer",
                            "Imported update",
                            "The status our fictional importer read from the feed URL you supplied.",
                        ),
                        escape(result.as_deref().unwrap_or("Feed unavailable")),
                    ),
                )
            }
            ("GET", "deliveries") => page(
                id,
                "Deliveries",
                "deliveries",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Routes today</h2><table><tr><th>Route</th><th>Area</th><th>Van</th><th>Status</th></tr><tr><td>R1</td><td>Larkspur &amp; Orchard</td><td>Van 1</td><td>On route</td></tr><tr><td>R2</td><td>Harbor Street</td><td>Van 2</td><td>Loading</td></tr><tr><td>R3</td><td>Grove Lane &amp; Cedar Row</td><td>Van 3</td><td>On route</td></tr><tr><td>R4</td><td>Junction 9 loop</td><td>Van 4</td><td>Departs 14:00</td></tr></table><p class="small muted">Routes and vans are fictional. Feed updates are pulled in from the local tracking feed.</p></section><section class="panel"><p class="eyebrow">Tracking feeds</p><h2>How updates arrive</h2><ul class="rows"><li><span>Local feed</span><strong>feeds.pebble.test/delivery/42</strong></li><li><span>Update frequency</span><strong>Every 15 minutes</strong></li><li><span>Status shown to customers</span><strong>Preparing · On route · Delivered</strong></li><li><span>Late deliveries</span><strong>Flagged at 18:00</strong></li></ul><p><a class="btn" href="/target/delivery-ssrf/">Import from the status desk</a></p><p><a href="/target/delivery-ssrf/about">About Pebble →</a></p></section></div>"##,
                    pagehead(
                        "Deliveries",
                        "Today's routes",
                        "Four fictional electric vans, a handful of streets and a steady stream of friendly knocks.",
                    ),
                ),
            ),
            ("GET", "about") => page(
                id,
                "About Pebble",
                "about",
                format!(
                    r##"{}<div class="grid two"><section class="panel"><h2>Small vans, short routes</h2><p class="muted">Pebble Delivery is a fictional last-mile delivery co-operative serving the streets around the high street. Our routes are short on purpose: drivers finish in the neighbourhood where they live, and vans go back to the depot for a midday charge.</p><p class="muted">Local shops hand us their parcels in the afternoon and we bring them to the door the same evening.</p><p class="pills"><span class="pill">Electric vans</span><span class="pill">Local drivers</span><span class="pill">Fictional co-op</span></p></section><section class="panel"><h2>Pebble depot</h2><p class="muted">The fictional depot is open Monday to Saturday.</p><ul class="rows"><li><span>Depot counter</span><strong>Mon–Sat, 8:00 – 18:00</strong></li><li><span>Shop collections</span><strong>Mon–Sat, 15:00 – 16:30</strong></li><li><span>Phone</span><strong>555-0114</strong></li><li><span>Charging</span><strong>Midday top-up for every van</strong></li></ul><p><a href="/target/delivery-ssrf/deliveries">Today's deliveries →</a> · <a href="/target/delivery-ssrf/">Import a status feed</a></p></section></div><section class="sec"><div class="grid">{}{}</div></section>"##,
                    pagehead(
                        "About Pebble",
                        "Small vans, short routes",
                        "A fictional co-operative that thinks the last mile works best when it stays local.",
                    ),
                    quote("NK", "Nadia K.", "Shop owner", "They know our closing time and never turn up with a van full of parcels at five to six."),
                    quote("SB", "Sam B.", "Recipient", "A knock, a smile and the box handed over in person. It sounds small until you have had a bad delivery week."),
                ),
            ),
            _ => missing(),
        },
        _ => return None,
    };
    Some(response)
}
