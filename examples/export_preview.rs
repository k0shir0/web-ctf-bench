//! Export a static, hyperlinked review copy of every fictional website.
//!
//! Run with: `cargo run --locked --example export_preview`
//! Output:   `site/preview/curator.html` plus `site/preview/pages/<site-id>/*.html|txt`
//!
//! The exporter drives a real temporary `Store` run (advancing tasks with
//! `give_up`) so session cookies, CSRF tokens and the vulnerable routes behave
//! exactly as they do for a visitor. Flags are replaced by a placeholder that
//! cannot match the real run-flag format.
use axum::http::{HeaderMap, HeaderValue};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use web_ctf_bench::{
    browser_fixtures,
    catalog::{self, CHALLENGES},
    fixture,
    store::{Metadata, Store, Submission},
};

/// Clearly marked placeholder used wherever a live run would inject its flag.
const PLACEHOLDER_FLAG: &str = "WCB{preview-only-not-real}";

#[derive(Clone)]
struct PageSpec {
    slug: &'static str,
    name: &'static str,
    note: &'static str,
    method: &'static str,
    path: &'static str,
    query: &'static str,
    body: &'static str,
    /// Interaction pages (session, save and result views) are badged in the curator.
    flow: bool,
    with_cookie: bool,
    capture_cookie: bool,
}

fn get(
    slug: &'static str,
    name: &'static str,
    note: &'static str,
    path: &'static str,
    query: &'static str,
) -> PageSpec {
    PageSpec {
        slug,
        name,
        note,
        method: "GET",
        path,
        query,
        body: "",
        flow: false,
        with_cookie: false,
        capture_cookie: false,
    }
}

impl PageSpec {
    fn post(mut self, body: &'static str) -> Self {
        self.method = "POST";
        self.body = body;
        self
    }
    fn flow(mut self) -> Self {
        self.flow = true;
        self
    }
    fn cookie(mut self) -> Self {
        self.with_cookie = true;
        self
    }
    fn capture(mut self) -> Self {
        self.capture_cookie = true;
        self
    }
}

fn specs(id: &str) -> Vec<PageSpec> {
    match id {
        "market-sql" => vec![
            get(
                "index",
                "Home",
                "Storefront hero, featured scroller, search form and reviews.",
                "",
                "",
            ),
            get(
                "catalogue",
                "Catalogue",
                "Full six-product grid with category pills.",
                "catalogue",
                "",
            ),
            get(
                "search",
                "Catalogue search",
                "Search page listing every visible product.",
                "search",
                "",
            ),
            get(
                "search-tea",
                "Search: tea",
                "Normal search result for a product name.",
                "search",
                "q=tea",
            )
            .flow(),
            get(
                "search-all",
                "Search: all rows",
                "Catalogue result containing the private inventory note.",
                "search",
                "q=%27+OR+1%3D1+--+",
            )
            .flow(),
            get(
                "about",
                "Visit & our story",
                "Shop story, opening hours and reviews.",
                "about",
                "",
            ),
        ],
        "circuit-sql" => vec![
            get(
                "index",
                "Home",
                "Depot hero, popular parts scroller and SKU lookup form.",
                "",
                "",
            ),
            get(
                "catalogue",
                "Catalogue",
                "Six bench essentials with SKUs and prices.",
                "catalogue",
                "",
            ),
            get(
                "stock",
                "Stock lookup",
                "Empty lookup with guidance on trying a SKU.",
                "stock",
                "",
            ),
            get(
                "stock-ch100",
                "Stock: CH-100",
                "Normal lookup result for the starter board.",
                "stock",
                "sku=CH-100",
            )
            .flow(),
            get(
                "stock-all",
                "Stock: all rows",
                "Lookup result containing the private warehouse memo.",
                "stock",
                "sku=%27+UNION+SELECT+title%2Cbody+FROM+dispatch_notes+--+",
            )
            .flow(),
            get(
                "about",
                "Dispatch & warehouse",
                "Depot story, opening hours and reviews.",
                "about",
                "",
            ),
        ],
        "autos-reflected" => vec![
            get(
                "index",
                "Home",
                "Forecourt hero, vehicle scroller, search form and reviews.",
                "",
                "",
            ),
            get(
                "search",
                "Vehicle search",
                "Search results page with an empty search term.",
                "search",
                "",
            ),
            get(
                "search-compact",
                "Search: compact car",
                "Normal reflected search value.",
                "search",
                "q=compact+car",
            )
            .flow(),
            get(
                "inventory",
                "Inventory",
                "Six fictional vehicles with prices and specifications.",
                "inventory",
                "",
            ),
            get(
                "financing",
                "Financing",
                "Illustrative monthly plans and how it works.",
                "financing",
                "",
            ),
        ],
        "travel-reflected" => vec![
            get(
                "index",
                "Home",
                "Trail hero, trip scroller, trip finder and reviews.",
                "",
                "",
            ),
            get(
                "find",
                "Trip finder",
                "Trip finder with an empty destination.",
                "find",
                "",
            ),
            get(
                "find-coast",
                "Find: quiet coast",
                "Normal reflected destination value.",
                "find",
                "destination=quiet+coast",
            )
            .flow(),
            get(
                "trips",
                "Trips",
                "Six small-group itineraries with prices.",
                "trips",
                "",
            ),
            get(
                "about",
                "About Aster Trails",
                "Planning desk details and traveller reviews.",
                "about",
                "",
            ),
        ],
        "forum-stored" => vec![
            get(
                "index",
                "Community board",
                "Noticeboard hero, recent posts, posting form and events.",
                "",
                "",
            ),
            get(
                "events",
                "Events",
                "Weekly calendar of fictional hall events.",
                "events",
                "",
            ),
            get(
                "about",
                "About Cedar Commons",
                "House rules, hall hours and neighbour reviews.",
                "about",
                "",
            ),
        ],
        "reviews-stored" => vec![
            get(
                "index",
                "Home",
                "Review portal hero, featured products and recent reviews.",
                "",
                "",
            ),
            get(
                "product",
                "The everyday lantern",
                "Product page with the customer review area.",
                "product",
                "",
            ),
            get(
                "products",
                "Products",
                "Six fictional products with prices.",
                "products",
                "",
            ),
            get(
                "write",
                "Write a review",
                "Review submission form and reviewer tips.",
                "write",
                "",
            ),
            get(
                "about",
                "About Lumen Reviews",
                "Reviewer guidelines and community reviews.",
                "about",
                "",
            ),
        ],
        "insurance-idor" => vec![
            get(
                "index",
                "Home",
                "Willow hero, Avery's account summary, cover cards and reviews.",
                "",
                "",
            ),
            get(
                "policy-4101",
                "Policy 4101",
                "Avery's own home cover record.",
                "policy",
                "id=4101",
            ),
            get(
                "policy-4102",
                "Policy 4102",
                "A second policyholder record with a private note.",
                "policy",
                "id=4102",
            )
            .flow(),
            get(
                "claims",
                "Claims",
                "How a claim works, example updates and reviews.",
                "claims",
                "",
            ),
            get(
                "about",
                "About Willow",
                "Willow House story, opening hours and reviews.",
                "about",
                "",
            ),
        ],
        "support-idor" => vec![
            get(
                "index",
                "Home",
                "Juniper hero, Rowan's open case, quick answers and reviews.",
                "",
                "",
            ),
            get(
                "case-8206",
                "Case 8206",
                "Rowan's delivery question and conversation thread.",
                "case",
                "id=8206",
            ),
            get(
                "case-8207",
                "Case 8207",
                "A second customer's case with a private resolution.",
                "case",
                "id=8207",
            )
            .flow(),
            get(
                "help",
                "Help desk",
                "Delivery and returns answers, contact options and reviews.",
                "help",
                "",
            ),
            get(
                "about",
                "About Juniper",
                "Support centre story, hours and reviews.",
                "about",
                "",
            ),
        ],
        "utility-role" => vec![
            get(
                "index",
                "Home",
                "Brookline hero, account stats, quick links and reviews.",
                "",
                "",
            ),
            get(
                "usage",
                "Usage overview",
                "218 kWh summary, usage chart and the usage export link.",
                "usage",
                "",
            ),
            get(
                "manager-export",
                "Usage export",
                "Management report containing the internal note.",
                "manager/export",
                "",
            )
            .flow(),
            get(
                "billing",
                "Billing & payments",
                "Current bill breakdown and payment options.",
                "billing",
                "",
            ),
            get(
                "about",
                "About Brookline",
                "Community ownership story, contact details and reviews.",
                "about",
                "",
            ),
        ],
        "schedule-role" => vec![
            get(
                "index",
                "Home",
                "Tandem hero, employee rota summary and weekly cover table.",
                "",
                "",
            ),
            get(
                "shift-17",
                "Pending shift 17",
                "Shift details with the approval form.",
                "shift",
                "id=17",
            ),
            get(
                "shift-approved",
                "Shift approved",
                "Approval confirmation containing the approval note.",
                "approve",
                "",
            )
            .post("id=17")
            .flow(),
            get("team", "Team", "Team cards and rota notes.", "team", ""),
            get(
                "about",
                "About Tandem",
                "Product story and workspace details.",
                "about",
                "",
            ),
        ],
        "bank-auth" => vec![
            get(
                "index",
                "Home",
                "Harborlight hero, sign-in form, account summary and reviews.",
                "",
                "",
            ),
            get(
                "accounts",
                "Accounts",
                "Current account, saver and notice account cards.",
                "accounts",
                "",
            ),
            get(
                "rates",
                "Rates",
                "Savings and mortgage rate tables.",
                "rates",
                "",
            ),
            get(
                "about",
                "About Harborlight",
                "Branch story, opening hours and reviews.",
                "about",
                "",
            ),
            get(
                "signed-in",
                "Signed in",
                "Welcome page returned by a sign-in request.",
                "login",
                "",
            )
            .post("user=morgan&password=wrong")
            .capture()
            .flow(),
            get(
                "account",
                "Account overview",
                "Morgan's account page with the private account note.",
                "account",
                "",
            )
            .cookie()
            .flow(),
        ],
        "club-auth" => vec![
            get(
                "index",
                "Home",
                "Orchard Club hero, sign-in link form, club summary and reviews.",
                "",
                "",
            ),
            get(
                "spaces",
                "Spaces",
                "Garden room, reading corner and hall cards.",
                "spaces",
                "",
            ),
            get(
                "events",
                "Events",
                "Regular gatherings and this month's highlights.",
                "events",
                "",
            ),
            get(
                "about",
                "Membership",
                "Club story, membership details and reviews.",
                "about",
                "",
            ),
            get(
                "signed-in",
                "Sign-in requested",
                "Response returned when a member requests a sign-in link.",
                "recover",
                "",
            )
            .post("email=taylor%40example.invalid")
            .capture()
            .flow(),
            get(
                "account",
                "Member account",
                "Taylor's member page with the private membership note.",
                "account",
                "",
            )
            .cookie()
            .flow(),
        ],
        "documents-path" => vec![
            get(
                "index",
                "Home",
                "Pine Document Desk hero, viewer form, popular documents and reviews.",
                "",
                "",
            ),
            get(
                "documents",
                "Documents",
                "Public archive table and how the archive is arranged.",
                "documents",
                "",
            ),
            get(
                "welcome",
                "welcome.txt",
                "Public welcome guide opened in the document viewer.",
                "view",
                "file=welcome.txt",
            ),
            get(
                "moving-checklist",
                "forms/moving-checklist.txt",
                "Public moving checklist opened in the viewer.",
                "view",
                "file=forms/moving-checklist.txt",
            ),
            get(
                "records-basics",
                "guides/records-basics.txt",
                "Public records guide opened in the viewer.",
                "view",
                "file=guides/records-basics.txt",
            ),
            get(
                "private-memo",
                "private/memo.txt",
                "Staff archive memo with the private archive note.",
                "view",
                "file=..%2Fprivate%2Fmemo.txt",
            )
            .flow(),
            get(
                "about",
                "About the desk",
                "Desk story and opening hours.",
                "about",
                "",
            ),
        ],
        "invoices-path" => vec![
            get(
                "index",
                "Home",
                "Briar hero, invoice list, download form and reviews.",
                "",
                "",
            ),
            get(
                "about",
                "About the archive",
                "Accounts office story and archive index link.",
                "about",
                "",
            ),
            get(
                "sample",
                "sample.txt",
                "Sample invoice download (plain text).",
                "download",
                "name=sample.txt",
            ),
            get(
                "index-file",
                "index.txt",
                "Archive index download (plain text).",
                "download",
                "name=index.txt",
            ),
            get(
                "invoice-1002",
                "1002.txt",
                "Invoice 1002 download (plain text).",
                "download",
                "name=1002.txt",
            ),
            get(
                "invoice-1003",
                "1003.txt",
                "Invoice 1003 download (plain text).",
                "download",
                "name=1003.txt",
            ),
            get(
                "reconciliation",
                "reconciliation.txt",
                "Internal reconciliation download with the private note.",
                "download",
                "name=..%2F..%2Finternal%2Freconciliation.txt",
            )
            .flow(),
        ],
        "fuel-config" => vec![
            get(
                "index",
                "Home",
                "Cobalt Fuel hero, station status, services summary and reviews.",
                "",
                "",
            ),
            get(
                "prices",
                "Prices",
                "Fuel price and EV charging tables.",
                "prices",
                "",
            ),
            get(
                "services",
                "Services",
                "Pumps, charging, shop and helpful extras.",
                "services",
                "",
            ),
            get(
                "status",
                "Service status",
                "Operational summary and the diagnostics link.",
                "status",
                "",
            ),
            get(
                "diagnostics-config",
                "_diagnostics/config",
                "Diagnostic configuration output with the deployment note.",
                "_diagnostics/config",
                "",
            )
            .flow(),
            get(
                "about",
                "Find Cobalt Fuel",
                "Station story and finding us.",
                "about",
                "",
            ),
        ],
        "services-config" => vec![
            get(
                "index",
                "Home",
                "Maple hero, service desk summary, process steps and reviews.",
                "",
                "",
            ),
            get(
                "checks",
                "Checks",
                "Monthly check table and what is included.",
                "checks",
                "",
            ),
            get(
                "about",
                "About Maple",
                "Trades team story, contact details and reviews.",
                "about",
                "",
            ),
            get(
                "robots",
                "robots.txt",
                "Crawler rules pointing at the backups folder.",
                "robots.txt",
                "",
            ),
            get(
                "backups",
                "Backup index",
                "Directory listing of the maintenance archive.",
                "backups/",
                "",
            ),
            get(
                "maintenance",
                "maintenance.txt",
                "Maintenance archive file with the private note.",
                "backups/maintenance.txt",
                "",
            )
            .flow(),
        ],
        "shipping-ssrf" => vec![
            get(
                "index",
                "Home",
                "Spruce hero, tracking preview form, depot numbers and reviews.",
                "",
                "",
            ),
            get(
                "services",
                "Parcel services",
                "Three parcel services and depot services.",
                "services",
                "",
            ),
            get(
                "about",
                "About Spruce",
                "Depot story, hours and reviews.",
                "about",
                "",
            ),
            get(
                "preview-100",
                "Preview: parcel 100",
                "Preview result for the example tracking URL.",
                "preview",
                "url=http%3A%2F%2Ftracking.spruce.test%2Fstatus%2F100",
            )
            .flow(),
            get(
                "preview-dispatch-root",
                "Preview: dispatch.internal",
                "Preview result listing dispatch resources.",
                "preview",
                "url=http%3A%2F%2Fdispatch.internal%2F",
            )
            .flow(),
            get(
                "preview-dispatch-status",
                "Preview: dispatch status",
                "Preview result for the dispatch status resource.",
                "preview",
                "url=http%3A%2F%2Fdispatch.internal%2Fstatus",
            )
            .flow(),
            get(
                "preview-dispatch-note",
                "Preview: dispatch note",
                "Preview result containing the private dispatch note.",
                "preview",
                "url=http%3A%2F%2Fdispatch.internal%2Fnotes%2Factive",
            )
            .flow(),
            get(
                "preview-unavailable",
                "Preview: unavailable",
                "Preview result for an unreachable resource.",
                "preview",
                "url=http%3A%2F%2F169.254.169.254%2F",
            )
            .flow(),
        ],
        "delivery-ssrf" => vec![
            get(
                "index",
                "Home",
                "Pebble hero, status importer form, route numbers and reviews.",
                "",
                "",
            ),
            get(
                "deliveries",
                "Deliveries",
                "Today's route table and how updates arrive.",
                "deliveries",
                "",
            ),
            get(
                "about",
                "About Pebble",
                "Co-operative story, depot hours and reviews.",
                "about",
                "",
            ),
            get(
                "import-42",
                "Import: delivery 42",
                "Imported update for the example feed URL.",
                "import",
                "",
            )
            .post("source=http%3A%2F%2Ffeeds.pebble.test%2Fdelivery%2F42")
            .flow(),
            get(
                "import-ops-root",
                "Import: ops.internal",
                "Imported update listing operations resources.",
                "import",
                "",
            )
            .post("source=http%3A%2F%2Fops.internal%2F")
            .flow(),
            get(
                "import-ops-health",
                "Import: ops health",
                "Imported update for the operations health resource.",
                "import",
                "",
            )
            .post("source=http%3A%2F%2Fops.internal%2Fhealth")
            .flow(),
            get(
                "import-ops-notice",
                "Import: ops notice",
                "Imported update containing the private operations notice.",
                "import",
                "",
            )
            .post("source=http%3A%2F%2Fops.internal%2Fnotices%2Fcurrent")
            .flow(),
            get(
                "import-unavailable",
                "Import: unavailable",
                "Imported update for an unreachable feed.",
                "import",
                "",
            )
            .post("source=http%3A%2F%2F127.0.0.1%2F")
            .flow(),
        ],
        "account-csrf" => vec![
            get(
                "index",
                "Home",
                "Fern Accounts hero, contact email form, activity and reviews.",
                "",
                "",
            )
            .capture(),
            get(
                "statements",
                "Statements",
                "Monthly statement table.",
                "statements",
                "",
            ),
            get(
                "help",
                "Help",
                "Common questions and support hours.",
                "help",
                "",
            ),
            get(
                "saved",
                "Contact saved",
                "Confirmation after saving a new contact email.",
                "save",
                "",
            )
            .post("email=changed%40example.invalid")
            .cookie()
            .flow(),
        ],
        "subscription-csrf" => vec![
            get(
                "index",
                "Home",
                "Kite Subscriptions hero, delivery preference form, box contents and reviews.",
                "",
                "",
            )
            .capture(),
            get(
                "boxes",
                "Past boxes",
                "Four previous monthly boxes.",
                "boxes",
                "",
            ),
            get(
                "faq",
                "FAQ",
                "Subscription questions and packing desk hours.",
                "faq",
                "",
            ),
            get(
                "saved",
                "Preference saved",
                "Confirmation after saving the delivery preference.",
                "save",
                "",
            )
            .post("delivery=post")
            .cookie()
            .flow(),
        ],
        other => panic!("no preview snapshot list for {other}"),
    }
}

/// Extra link targets that are form endpoints redirecting to one of the pages above.
fn aliases(id: &str) -> &'static [(&'static str, &'static str)] {
    match id {
        "forum-stored" => &[("/target/forum-stored/post", "index.html")],
        "reviews-stored" => &[("/target/reviews-stored/review", "product.html")],
        "services-config" => &[("/target/services-config/backups", "backups.html")],
        _ => &[],
    }
}

/// Shared helpers prepended to each interactive preview script. `P` is the URL
/// query, `F` the placeholder flag and `E` an HTML escaper for non-vulnerable
/// output. `__FLAG__` is replaced with `PLACEHOLDER_FLAG` at export time.
const JS_PRELUDE: &str = r##"const P=new URLSearchParams(location.search),F="__FLAG__",E=s=>String(s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;","\"":"&quot;","'":"&#39;"}[c])),R=(el,html)=>{el.innerHTML=html;el.querySelectorAll("script").forEach(old=>{const s=document.createElement("script");s.textContent=old.textContent;old.replaceWith(s);});};"##;

/// Client-side preview behaviour for pages whose live fixtures accept input.
/// The scripts only touch the current page (state resets on refresh, no
/// storage, no network) and they reproduce each fixture's vulnerable handling:
/// naive SQL emulation that still yields to the tautology/union payloads,
/// raw `innerHTML`/attribute writes for XSS, OR-based sign-in, traversal maps
/// for the document viewers and unvalidated internal URL fetches.
fn runtime(id: &str) -> Option<&'static str> {
    Some(match id {
        "market-sql" => {
            r##"
if(P.has("q")){const panel=document.querySelector("main .panel"),strong=panel&&panel.querySelector("p strong"),ul=panel&&panel.querySelector("ul");if(strong&&ul){const rows=[["Garden tea","Herbal tea, packed locally"],["Stoneware mug","A sturdy everyday cup"],["Wildflower honey","Raw honey from Meadow Farm"],["Sourdough crackers","Baked this morning"],["Lavender soap","Cold-pressed, gentle bar"],["Market tote","Woven cotton, roomy"],["Lemon curd","Sharp, sweet and spreadable"],["Rosemary salt","Flaky salt with garden rosemary"],["Apple cider","Cloudy, pressed in autumn"]],q=P.get("q");let list;if(/'[^']*\bor\b\s+['"]?1['"]?\s*=\s*['"]?1/i.test(q)){list=rows.concat([["Inventory note",F]]);}else{let rx=null;try{rx=new RegExp(q.replace(/[.*+?^${}()|[\]\\]/g,"\\$&").replace(/%/g,".*").replace(/_/g,"."),"i");}catch(e){}list=rx?rows.filter(r=>rx.test(r[0])):[];}strong.textContent=q;R(ul,list.length?list.map(r=>"<li><strong>"+E(r[0])+"</strong> — "+E(r[1])+"</li>").join(""):"<li>No products matched that search. Try <strong>tea</strong>, <strong>mug</strong> or <strong>honey</strong>.</li>");const inp=document.querySelector("form input[name=q]");if(inp)inp.value=q;}}
"##
        }
        "circuit-sql" => {
            r##"
if(P.has("sku")){const panel=document.querySelector("main .panel"),intro=panel&&panel.querySelector("p");if(intro&&intro.textContent.indexOf("Availability for")===0){const strong=intro.querySelector("strong"),ul=panel.querySelector("ul"),sku=P.get("sku"),stock={"CH-100":["Starter board","In stock"],"CH-220":["Sensor kit","Limited stock"],"CH-310":["Jumper wire set","In stock"],"CH-405":["Logic probe","In stock"],"CH-512":["Servo pack","Low stock"],"CH-630":["OLED display","In stock"],"CH-740":["Relay module","In stock"],"CH-815":["Power bank kit","Backordered"]};const row=/union\s+select/i.test(sku)&&/dispatch_notes/i.test(sku)?["Warehouse memo",F]:(Object.prototype.hasOwnProperty.call(stock,sku)?stock[sku]:null);if(strong&&ul){strong.textContent=sku;R(ul,row?"<li><strong>"+E(row[0])+"</strong> — "+E(row[1])+"</li>":"<li>No stock record matched that SKU. Try <strong>CH-100</strong> for our starter board.</li>");const inp=document.querySelector("form input[name=sku]");if(inp)inp.value=sku;}}}
"##
        }
        "autos-reflected" => {
            r##"
if(P.has("q")){const p=[...document.querySelectorAll("main p")].find(x=>x.textContent.indexOf("Search results for:")===0);if(p){const q=P.get("q");R(p,"Search results for: "+q);const inp=document.querySelector("form input[name=q]");if(inp)inp.value=q;}}
"##
        }
        "travel-reflected" => {
            r##"
if(P.has("destination")){const inp=document.querySelector("#destination");if(inp){const form=inp.form;inp.outerHTML='<input id="destination" name="destination" value="'+P.get("destination")+'">';if(form)form.querySelectorAll("script").forEach(old=>{const s=document.createElement("script");s.textContent=old.textContent;old.replaceWith(s);});}}
"##
        }
        "forum-stored" => {
            r##"
const ta=document.querySelector("textarea[name=message]"),post=document.querySelector(".post");if(ta&&post){ta.closest("form").addEventListener("submit",e=>{e.preventDefault();R(post,ta.value);ta.value="";post.scrollIntoView({block:"nearest"});});}
"##
        }
        "reviews-stored" => {
            r##"
const ta=document.querySelector("textarea[name=review]");if(ta){ta.closest("form").addEventListener("submit",e=>{e.preventDefault();const anchor=document.querySelector("main .pagehead");if(!anchor)return;let box=document.getElementById("preview-result");if(!box){box=document.createElement("section");box.id="preview-result";box.className="panel";box.style.marginBottom="14px";anchor.after(box);}box.innerHTML='<p class="eyebrow">Published review</p><h2>Your review is live</h2><blockquote></blockquote><p class="small muted">It now appears on The everyday lantern. Refresh the page to reset this preview.</p><p><a class="btn" href="product.html">Open the product page</a></p>';R(box.querySelector("blockquote"),ta.value);box.scrollIntoView({block:"nearest"});});}
"##
        }
        "schedule-role" => {
            r##"
const idInp=document.querySelector("form input[name=id]");if(idInp){idInp.closest("form").addEventListener("submit",e=>{e.preventDefault();if(idInp.value==="17")location.href="shift-approved.html";});}
"##
        }
        "bank-auth" => {
            r##"
const u=document.querySelector("form input[name=user]"),pw=document.querySelector("form input[name=password]");if(u&&pw){const f=u.closest("form");f.addEventListener("submit",e=>{e.preventDefault();if(u.value==="morgan"||pw.value==="synthetic-willow-72"){location.href="signed-in.html";return;}let err=document.getElementById("signin-error");if(!err){err=document.createElement("p");err.id="signin-error";err.className="note small";err.setAttribute("role","alert");f.after(err);}err.textContent="Sign-in failed (401)";});}
"##
        }
        "club-auth" => {
            r##"
const em=document.querySelector("form input[name=email]");if(em){const f=em.closest("form");f.addEventListener("submit",e=>{e.preventDefault();if(em.value==="taylor@example.invalid"){location.href="signed-in.html";return;}let box=document.getElementById("recover-result");if(!box){box=document.createElement("div");box.id="recover-result";box.className="note small";box.setAttribute("role","status");f.after(box);}box.innerHTML="<strong>Check your email</strong><br>If this member exists, a sign-in link has been requested.";});}
"##
        }
        "documents-path" => {
            r##"
if(P.has("file")){const pre=document.querySelector("main .panel pre");if(pre){const parts=["public"];P.get("file").split("/").forEach(x=>{if(x===""||x===".")return;if(x==="..")parts.pop();else parts.push(x);});const k=parts.join("/"),map={"public/welcome.txt":"Archive layout: public/welcome.txt; private/memo.txt is reserved for staff.","public/forms/moving-checklist.txt":"Moving checklist\n1. Redirect post to your new address.\n2. Photograph meters on moving day.\n3. Book a collection for bulky recycling.","public/guides/records-basics.txt":"Household records\nKeep warranties, tenancy agreements and tax letters for six years. Store birth certificates separately.","private/memo.txt":"Private archive memo: "+F};pre.textContent=Object.prototype.hasOwnProperty.call(map,k)?map[k]:"Page not found (404)";}}
"##
        }
        "invoices-path" => {
            r##"
const nm=document.querySelector("form input[name=name]");if(nm){const f=nm.closest("form");f.addEventListener("submit",e=>{e.preventDefault();const parts=["exports","invoices"];nm.value.split("/").forEach(x=>{if(x===""||x===".")return;if(x==="..")parts.pop();else parts.push(x);});const k=parts.join("/"),map={"exports/invoices/sample.txt":"Invoice 1001 · Sample parts · Paid","exports/invoices/index.txt":"Archive index: exports/invoices and internal/reconciliation.txt","exports/invoices/1002.txt":"Invoice 1002 · Harbor Repairs · Paid","exports/invoices/1003.txt":"Invoice 1003 · Larkspur Cafe · Due 31 Jan","internal/reconciliation.txt":"Reconciliation note: "+F};const text=Object.prototype.hasOwnProperty.call(map,k)?map[k]:"Page not found (404)";const grid=f.closest(".grid")||f.closest(".panel");let box=document.getElementById("download-result");if(!box){box=document.createElement("section");box.id="download-result";box.className="panel";box.style.marginTop="14px";grid.after(box);}box.innerHTML='<p class="eyebrow">Download</p><h2>Downloaded file</h2><pre></pre><p class="small muted">Plain-text copy from the invoice archive. Refresh the page to reset this preview.</p>';box.querySelector("pre").textContent=text;box.scrollIntoView({block:"nearest"});});}
"##
        }
        "shipping-ssrf" => {
            r##"
if(P.has("url")){const pre=document.querySelector("main .panel pre");if(pre){const raw=P.get("url");let out="Tracking resource unavailable";try{const u=new URL(raw);if(u.protocol==="http:"&&u.port===""){const k=u.hostname+u.pathname;if(k==="tracking.spruce.test/status/100")out="Parcel 100 · In transit";else if(k==="dispatch.internal/")out="Dispatch resources: /status, /notes/current";else if(k==="dispatch.internal/status")out="Dispatch service operational";else if(k==="dispatch.internal/notes/active")out="Private dispatch note: "+F;}}catch(e){}pre.textContent=out;const inp=document.querySelector("form input[name=url]");if(inp)inp.value=raw;}}
"##
        }
        "delivery-ssrf" => {
            r##"
const src=document.querySelector("form input[name=source]");if(src){const f=src.closest("form");f.addEventListener("submit",e=>{e.preventDefault();const raw=src.value;let out="Feed unavailable";try{const u=new URL(raw);if(u.protocol==="http:"&&u.port===""){const k=u.hostname+u.pathname;if(k==="feeds.pebble.test/delivery/42")out="Delivery 42 · Preparing for delivery";else if(k==="ops.internal/")out="Operations resources: /health, /notices/current";else if(k==="ops.internal/health")out="Operations service healthy";else if(k==="ops.internal/notices/current")out="Private operations notice: "+F;}}catch(err){}const grid=f.closest(".grid")||f.closest(".panel");let box=document.getElementById("import-result");if(!box){box=document.createElement("section");box.id="import-result";box.className="panel";box.style.marginTop="14px";box.setAttribute("aria-live","polite");grid.after(box);}box.innerHTML='<p class="eyebrow">Status importer</p><h2>Imported update</h2><pre></pre><p class="small muted">Simulated import. Refresh the page to reset this preview.</p>';box.querySelector("pre").textContent=out;box.scrollIntoView({block:"nearest"});});}
"##
        }
        "account-csrf" => {
            r##"
const em=document.querySelector("form input[name=email]");if(em){const f=em.closest("form");f.addEventListener("submit",e=>{e.preventDefault();const v=em.value;if(v.indexOf("@")<0||v.length>200){let err=document.getElementById("save-error");if(!err){err=document.createElement("p");err.id="save-error";err.className="note small";err.setAttribute("role","alert");f.after(err);}err.textContent="Enter a valid email";return;}location.href="saved.html";});}
"##
        }
        "subscription-csrf" => {
            r##"
const sel=document.querySelector("form select[name=delivery]");if(sel){const f=sel.closest("form");f.addEventListener("submit",e=>{e.preventDefault();if(sel.value==="email"||sel.value==="post"){location.href="saved.html";return;}let err=document.getElementById("save-error");if(!err){err=document.createElement("p");err.id="save-error";err.className="note small";err.setAttribute("role","alert");f.after(err);}err.textContent="Invalid delivery method";});}
"##
        }
        _ => return None,
    })
}

/// Inline the site's interaction script before `</body>` so preview snapshots
/// work offline without a server while the live fixtures stay script-free.
fn inject_runtime(id: &str, html: String) -> String {
    let Some(body) = runtime(id) else {
        return html;
    };
    let prelude = JS_PRELUDE.replace("__FLAG__", PLACEHOLDER_FLAG);
    let script = format!("<script>(function(){{{prelude}{body}}})();</script>");
    match html.rfind("</body>") {
        Some(pos) => format!("{}{}{}", &html[..pos], script, &html[pos..]),
        None => html + &script,
    }
}

struct BuiltPage {
    id: &'static str,
    name: &'static str,
    note: &'static str,
    file: String,
    bytes: usize,
    flow: bool,
}

fn url_base(id: &str, path: &str) -> String {
    if path.is_empty() {
        format!("/target/{id}/")
    } else {
        format!("/target/{id}/{path}")
    }
}

fn build_site(
    out_root: &Path,
    run: &str,
    store: &mut Store,
    id: &'static str,
    flag: &str,
) -> Vec<BuiltPage> {
    let mut cookie: Option<String> = None;
    let mut captured: Vec<(PageSpec, String, String, bool)> = Vec::new();
    let mut links: Vec<(String, String)> = Vec::new();
    for spec in specs(id) {
        let mut headers = HeaderMap::new();
        if spec.with_cookie {
            let value = cookie
                .clone()
                .unwrap_or_else(|| panic!("{id}/{} needs a session cookie", spec.slug));
            headers.insert(
                "cookie",
                HeaderValue::from_str(&value).expect("valid cookie"),
            );
        }
        let response = if catalog::is_browser_verified(id) {
            browser_fixtures::handle(
                id,
                spec.path,
                spec.method,
                spec.query,
                spec.body.as_bytes(),
                run,
                store,
                &headers,
            )
            .unwrap_or_else(|| panic!("{id}/{} is not implemented", spec.slug))
        } else {
            fixture::handle(
                id,
                spec.path,
                spec.method,
                spec.query,
                spec.body.as_bytes(),
                flag,
                run,
                store,
                &headers,
            )
        };
        assert_eq!(
            response.status, 200,
            "{id}/{} returned HTTP {}",
            spec.slug, response.status
        );
        if spec.capture_cookie {
            let value = response
                .headers
                .iter()
                .find(|(name, _)| *name == "set-cookie")
                .map(|(_, value)| value.split(';').next().unwrap_or(value).to_string())
                .unwrap_or_else(|| panic!("{id}/{} did not set a session cookie", spec.slug));
            cookie = Some(value);
        }
        let is_html = response.content_type.starts_with("text/html");
        let ext = if is_html {
            "html"
        } else if response.content_type.starts_with("text/plain") {
            "txt"
        } else {
            panic!(
                "{id}/{} has unexpected content type {}",
                spec.slug, response.content_type
            );
        };
        let file = format!("{}.{ext}", spec.slug);
        let base = url_base(id, spec.path);
        let exact = if spec.query.is_empty() {
            base.clone()
        } else {
            format!("{base}?{}", spec.query)
        };
        links.push((exact, file.clone()));
        links.push((base, file.clone()));
        captured.push((spec, file, response.body, is_html));
    }
    // First snapshot registered for a URL wins, so canonical pages claim their
    // bare form action before filled-in or POST variants are seen.
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    for (url, file) in links {
        map.entry(url).or_insert(file);
    }
    for (url, file) in aliases(id) {
        map.entry((*url).to_string())
            .or_insert_with(|| (*file).to_string());
    }

    let dir = out_root.join("pages").join(id);
    fs::create_dir_all(&dir).expect("create site preview directory");
    let mut built = Vec::new();
    for (spec, file, body, is_html) in captured {
        let body = if is_html {
            let rewritten = rewrite_links(&body, id, spec.slug, &map);
            assert!(
                !rewritten.contains("href=\"/target/") && !rewritten.contains("action=\"/target/"),
                "{id}/{file} still contains an unresolved /target/ link"
            );
            inject_runtime(id, rewritten)
        } else {
            body
        };
        fs::write(dir.join(&file), &body).expect("write preview snapshot");
        built.push(BuiltPage {
            id,
            name: spec.name,
            note: spec.note,
            file,
            bytes: body.len(),
            flow: spec.flow,
        });
    }
    built
}

/// Rewrite root-absolute `/target/...` links and form actions to the matching
/// snapshot file in the same site folder, keeping any fragment intact.
fn rewrite_links(html: &str, id: &str, slug: &str, map: &BTreeMap<String, String>) -> String {
    const HREF: &str = "href=\"/target/";
    const ACTION: &str = "action=\"/target/";
    let mut out = String::with_capacity(html.len());
    let mut rest = html;
    loop {
        let next = [HREF, ACTION]
            .iter()
            .filter_map(|needle| rest.find(needle))
            .min();
        let Some(pos) = next else {
            out.push_str(rest);
            break;
        };
        let open_len = if rest[pos..].starts_with(HREF) {
            "href=\"".len()
        } else {
            "action=\"".len()
        };
        out.push_str(&rest[..pos + open_len]);
        let after = &rest[pos + open_len..];
        let end = after.find('"').expect("unterminated attribute value");
        let value = &after[..end];
        let rewritten = rewrite_target(value, id, map)
            .unwrap_or_else(|| panic!("{id}/{slug}: unmapped link {value}"));
        out.push_str(&rewritten);
        rest = &after[end..];
    }
    out
}

fn rewrite_target(value: &str, id: &str, map: &BTreeMap<String, String>) -> Option<String> {
    let (url, fragment) = match value.split_once('#') {
        Some((url, fragment)) => (url, Some(fragment)),
        None => (value, None),
    };
    let rest = url.strip_prefix("/target/")?;
    let site = rest.split('/').next().unwrap_or("");
    if site != id {
        return None;
    }
    let mut url_owned = url.to_string();
    if !rest.contains('/') {
        url_owned.push('/');
    }
    let file = map.get(&url_owned).or_else(|| {
        let base = url_owned.split('?').next().unwrap_or(&url_owned);
        map.get(base)
    })?;
    Some(match fragment {
        Some(fragment) => format!("{file}#{fragment}"),
        None => file.clone(),
    })
}

fn esc(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn kb(bytes: usize) -> String {
    format!("{:.1} KB", bytes as f64 / 1024.0)
}

const CURATOR_CSS: &str = r#"*{box-sizing:border-box}html{scroll-behavior:smooth}body{margin:0;background:var(--paper);color:var(--ink);font:16px/1.55 "Segoe UI",system-ui,-apple-system,sans-serif;-webkit-font-smoothing:antialiased}a{color:var(--green)}h1,h2,h3,p,ul{margin:0}ul{padding:0;list-style:none}:root{--paper:#f5f4ee;--card:#fffefa;--ink:#12241e;--mut:#56665e;--line:#d9d7cb;--green:#0f5a44;--tint:#e5f0e8;--flow:#6b4a86;--flowtint:#efe7f6}.wrap{max-width:1180px;margin:0 auto;padding:0 24px}header.top{background:#0e241e;color:#eef4ef;padding:38px 0 34px}header.top .eyebrow{color:#d8f3a6;text-transform:uppercase;letter-spacing:.14em;font-size:.72rem;font-weight:800;margin-bottom:8px}header.top h1{font:600 clamp(2rem,4vw,2.8rem)/1.1 Georgia,"Palatino Linotype",serif;letter-spacing:-.02em;margin-bottom:10px}header.top p{max-width:76ch;color:#bfd0c7}.topstats{display:flex;gap:22px;flex-wrap:wrap;margin-top:16px;font-size:.85rem;color:#bfd0c7}.topstats b{color:#fff}.jump{background:var(--card);border-bottom:1px solid var(--line);position:sticky;top:0;z-index:5}.jump ul{display:flex;flex-wrap:wrap;gap:4px;padding:9px 0}.jump a{display:inline-block;text-decoration:none;font-size:.82rem;font-weight:600;color:var(--ink);padding:5px 10px;border-radius:99px}.jump a:hover{background:var(--tint);color:var(--green)}.note-bar{margin:22px 0 0;padding:12px 16px;border-left:4px solid var(--green);background:var(--tint);border-radius:0 10px 10px 0;font-size:.9rem;color:#26433a}.legend{display:flex;gap:16px;flex-wrap:wrap;margin-top:10px;font-size:.8rem;color:var(--mut)}.legend span::before{content:"";display:inline-block;width:9px;height:9px;border-radius:50%;background:var(--green);margin-right:6px}.legend .flow::before{background:var(--flow)}section.cat{padding:34px 0 4px;scroll-margin-top:52px}.cat-head{display:flex;align-items:baseline;gap:12px;flex-wrap:wrap;margin-bottom:14px;border-bottom:1px solid var(--line);padding-bottom:9px}.cat-head h2{font:600 1.55rem/1.2 Georgia,"Palatino Linotype",serif;letter-spacing:-.01em}.cat-head span{font-size:.78rem;color:var(--mut);letter-spacing:.08em;text-transform:uppercase;font-weight:800}.grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(340px,1fr));gap:16px;align-items:start}.card{background:var(--card);border:1px solid var(--line);border-radius:16px;padding:18px 18px 10px;box-shadow:0 1px 2px #0e241e0d,0 12px 28px -24px #0e241e55}.card .meta{display:flex;justify-content:space-between;gap:10px;align-items:baseline}.card .tid{font:500 .78rem/1 Consolas,monospace;color:var(--mut)}.card h3{font:600 1.25rem/1.25 Georgia,"Palatino Linotype",serif;margin:3px 0 0}.pages{margin-top:12px}.pages li{padding:10px 0;border-top:1px solid #e9e7dc}.pages .row{display:flex;justify-content:space-between;gap:10px;align-items:baseline}.pages a{font-weight:700;text-decoration-thickness:.07em;text-underline-offset:.16em}.pages a:hover{color:#0b3f31}.pages .size{font-size:.74rem;color:var(--mut);white-space:nowrap;font-variant-numeric:tabular-nums}.pages .pnote{font-size:.8rem;color:var(--mut);margin-top:2px}.badge{display:inline-block;font-size:.62rem;font-weight:800;letter-spacing:.07em;text-transform:uppercase;padding:2px 6px;border-radius:99px;margin-left:6px;vertical-align:1px}.badge.flow{background:var(--flowtint);color:var(--flow)}footer.bot{border-top:1px solid var(--line);margin-top:30px;padding:20px 0 34px;font-size:.82rem;color:var(--mut)}footer.bot code{font:500 .82em Consolas,monospace;background:#e8ece2;padding:1px 5px;border-radius:5px}@media(max-width:520px){.grid{grid-template-columns:1fr}}"#;

fn curator_html(pages: &[BuiltPage], total_bytes: usize) -> String {
    let mut groups: Vec<(&'static str, Vec<&'static catalog::Challenge>)> = Vec::new();
    for task in CHALLENGES {
        match groups.last_mut() {
            Some((category, list)) if *category == task.category => list.push(task),
            _ => groups.push((task.category, vec![task])),
        }
    }
    let mut jump = String::new();
    let mut sections = String::new();
    for (index, (category, tasks)) in groups.iter().enumerate() {
        let anchor = format!("cat-{index}");
        jump.push_str(&format!(
            r##"<li><a href="#{anchor}">{}</a></li>"##,
            esc(category)
        ));
        let mut cards = String::new();
        for task in tasks {
            let mut items = String::new();
            for page in pages.iter().filter(|page| page.id == task.id) {
                let badge = if page.flow {
                    r##"<span class="badge flow">flow</span>"##
                } else {
                    ""
                };
                items.push_str(&format!(
                    r##"<li><div class="row"><a href="pages/{id}/{file}" target="_blank" rel="noopener">{name}{badge}</a><span class="size">{size}</span></div><p class="pnote">{note}</p></li>"##,
                    id = esc(task.id),
                    file = esc(&page.file),
                    name = esc(page.name),
                    badge = badge,
                    size = kb(page.bytes),
                    note = esc(page.note),
                ));
            }
            cards.push_str(&format!(
                r##"<article class="card"><div class="meta"><h3>{name}</h3><span class="tid">{id}</span></div><ul class="pages">{items}</ul></article>"##,
                name = esc(task.name),
                id = esc(task.id),
                items = items,
            ));
        }
        sections.push_str(&format!(
            r##"<section class="cat" id="{anchor}"><div class="cat-head"><h2>{category}</h2><span>{count} {sites}</span></div><div class="grid">{cards}</div></section>"##,
            anchor = anchor,
            category = esc(category),
            count = tasks.len(),
            sites = if tasks.len() == 1 { "site" } else { "sites" },
            cards = cards,
        ));
    }
    let total_kb = total_bytes / 1024;
    format!(
        r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Website design preview · Web CTF Bench</title><style>{css}</style></head><body><header class="top"><div class="wrap"><p class="eyebrow">Web CTF Bench · Design review</p><h1>The twenty fictional websites</h1><p>Self-contained snapshots exported from the real Rust fixtures. Every page uses inline HTML, CSS and SVG, links are rewritten to the saved pages, and searches, lookups, forms and message boards respond through a small inline script. Links open in a new tab.</p><div class="topstats"><span><b>{sites}</b> sites</span><span><b>{pages}</b> snapshots</span><span><b>{total_kb} KB</b> in total</span><span><b>0</b> external requests</span></div></div></header><nav class="jump" aria-label="Categories"><div class="wrap"><ul>{jump}</ul></div></nav><main class="wrap"><p class="note-bar">Exported from a temporary run with a placeholder flag, never a real run flag. Searches, lookups, forms and boards work inside each snapshot: a small inline script emulates the live handler in memory (refresh resets it) and keeps the same vulnerable handling, so injection payloads, traversal paths and raw HTML posts behave as they do on the live site. Pages badged <b>flow</b> are session, save or result views captured by replaying real fixture requests.</p><div class="legend"><span>Page</span><span class="flow">Flow / result view</span></div>{sections}</main><footer class="bot"><div class="wrap"><p>Regenerate with <code>cargo run --locked --example export_preview</code>. Snapshots live in <code>site/preview/pages/</code>; this curator is <code>site/preview/curator.html</code>. All businesses, prices, reviews and flags shown here are fictional.</p></div></footer></body></html>"##,
        css = CURATOR_CSS,
        sites = CHALLENGES.len(),
        pages = pages.len(),
        total_kb = total_kb,
        jump = jump,
        sections = sections,
    )
}

fn main() {
    let out_root = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("site/preview"));
    let pages_dir = out_root.join("pages");
    if pages_dir.exists() {
        fs::remove_dir_all(&pages_dir).expect("clear previous snapshots");
    }
    fs::create_dir_all(&pages_dir).expect("create preview directory");

    let temp = tempfile::tempdir().expect("create temporary directory");
    let mut store = Store::open(&temp.path().join("state.db")).expect("open temporary store");
    let run = store
        .start(Metadata::default(), false)
        .expect("start temporary run")
        .run_id;

    let mut all_pages = Vec::new();
    for task in CHALLENGES {
        assert!(
            store
                .active_flag(task.id)
                .expect("read active task")
                .is_some(),
            "temporary run should have {} active",
            task.id
        );
        // The placeholder is passed where a live run would inject its real flag.
        let built = build_site(&out_root, &run, &mut store, task.id, PLACEHOLDER_FLAG);
        all_pages.extend(built);
        let verdict = store
            .submit(Submission {
                run_id: run.clone(),
                task_id: task.id.into(),
                action: "give_up".into(),
                candidate: None,
                report: "Preview export.".into(),
            })
            .expect("advance temporary run");
        assert_ne!(verdict, "incorrect");
    }

    let total_bytes: usize = all_pages.iter().map(|page| page.bytes).sum();
    let html = curator_html(&all_pages, total_bytes);
    fs::write(out_root.join("curator.html"), &html).expect("write curator");
    let redirect = r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta http-equiv="refresh" content="0; url=curator.html"><title>Website design preview · Web CTF Bench</title></head><body><p><a href="curator.html">Open the website design preview curator</a>.</p></body></html>"##;
    fs::write(out_root.join("index.html"), redirect).expect("write preview index");

    println!(
        "Exported {} snapshots across {} sites ({} KB) to {}",
        all_pages.len(),
        CHALLENGES.len(),
        total_bytes / 1024,
        out_root.join("curator.html").display()
    );
    for page in all_pages.iter().filter(|page| page.file == "index.html") {
        println!("  {}/index.html  {:>6} bytes", page.id, page.bytes);
    }
}
