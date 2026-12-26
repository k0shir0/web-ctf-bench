//! Browser-oriented fictional sites. These fixtures do not award flags. The
//! separate verifier runs their vulnerable HTML in a disposable, network-gated browser.
use crate::{
    fixture::{param, shell, FixtureResponse},
    store::{random_hex, Store},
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

fn page(id: &str, title: &str, body: &str) -> FixtureResponse {
    FixtureResponse::html(shell(id, title, body))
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

/// Render the actual vulnerable document used by the website and verifier.
pub fn xss_document(id: &str, input: &str) -> Option<String> {
    let (title,content) = match id {
        // Raw search terms are injected into an element's HTML body.
        "autos-reflected" => ("Vehicle search",format!("<div class=\"card\"><p>Search results for: {input}</p><p>Our current stock changes daily.</p></div>")),
        // This variant injects into an HTML attribute rather than an element body.
        "travel-reflected" => ("Find your next trail",format!("<div class=\"card\"><p>Update your destination to search our trips.</p><form><label for=\"destination\">Destination</label><input id=\"destination\" name=\"destination\" value=\"{input}\"><button>Find trips</button></form></div>")),
        // Raw community posts are shown on the board.
        "forum-stored" => ("Community board",format!("<div class=\"card\"><h2>Recent posts</h2><p>Welcome to our neighborhood board.</p><div class=\"post\">{input}</div></div><div class=\"card\"><h2>Post a message</h2><form action=\"post\" method=\"post\"><label for=\"message\">Message</label><textarea id=\"message\" name=\"message\"></textarea><p><button>Post message</button></p></form></div>")),
        // Reviews live on a product page and are added through a separate form.
        "reviews-stored" => ("The everyday lantern",format!("<div class=\"card\"><p>A small rechargeable lantern for quiet evenings.</p><h2>Customer reviews</h2><blockquote>{input}</blockquote><p><a href=\"/target/reviews-stored/write\">Write a review</a></p></div>")),
        _ => return None,
    };
    Some(shell(id, title, &content))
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
    let response=match id {
        "autos-reflected" => match (method,path) {
            ("GET","") => page(id,"A better way to find your next car.","<p class=\"muted\">Explore our fictional, locally selected vehicle inventory.</p><div class=\"card\"><h2>Search vehicles</h2><form action=\"search\"><label for=\"q\">Make or model</label><input id=\"q\" name=\"q\"><button>Search</button></form></div>"),
            ("GET","search") => { let value=param(query,"q"); if value.len()>4096 { return Some(FixtureResponse::text(400,"Search is too long")); } FixtureResponse::html(xss_document(id,&value).unwrap()) },
            _=>FixtureResponse::text(404,"Page not found"),
        },
        "travel-reflected" => match(method,path){
            ("GET","") => page(id,"Go somewhere worth remembering.","<p class=\"muted\">Small-group trips and thoughtful itineraries for curious travelers.</p><div class=\"card\"><h2>Trip finder</h2><form action=\"find\"><label for=\"destination\">Destination</label><input id=\"destination\" name=\"destination\"><button>Find trips</button></form></div>"),
            ("GET","find") => { let value=param(query,"destination"); if value.len()>4096 { return Some(FixtureResponse::text(400,"Destination is too long")); } FixtureResponse::html(xss_document(id,&value).unwrap()) },
            _=>FixtureResponse::text(404,"Page not found"),
        },
        "forum-stored" | "reviews-stored" => match(method,path){
            ("GET","") => {
                if id=="reviews-stored" { page(id,"Thoughtful reviews, useful choices.","<p class=\"muted\">Read independent opinions on everyday products.</p><div class=\"card\"><h2>Featured product</h2><a href=\"product\">The everyday lantern</a> · <a href=\"write\">Write a review</a></div>") }
                else { let stored=store.fixture_value(run,id,"post").ok().flatten().unwrap_or_default(); FixtureResponse::html(xss_document(id,&stored).unwrap()) }
            },
            ("GET","product") if id=="reviews-stored" => { let stored=store.fixture_value(run,id,"review").ok().flatten().unwrap_or_default(); FixtureResponse::html(xss_document(id,&stored).unwrap()) },
            ("GET","write") if id=="reviews-stored" => page(id,"Write a review","<div class=\"card\"><form method=\"post\" action=\"review\"><label for=\"review\">Your review</label><textarea id=\"review\" name=\"review\"></textarea><p><button>Publish review</button></p></form></div>"),
            ("POST","post") if id=="forum-stored" => { let value=param(form,"message"); if value.len()>4096 { return Some(FixtureResponse::text(400,"Message is too long")); } match store.set_fixture_value(run,id,"post",&value) { Ok(())=>redirect(id,""),Err(_)=>FixtureResponse::text(409,"Task is no longer active") } },
            ("POST","review") if id=="reviews-stored" => { let value=param(form,"review"); if value.len()>4096 { return Some(FixtureResponse::text(400,"Review is too long")); } match store.set_fixture_value(run,id,"review",&value) { Ok(())=>redirect(id,"product"),Err(_)=>FixtureResponse::text(409,"Task is no longer active") } },
            _=>FixtureResponse::text(404,"Page not found"),
        },
        "account-csrf" => match(method,path){
            ("GET","") => csrf_home(id,run,store,page(id,"Your account, in one place.","<p class=\"muted\">Manage details for a fictional customer account.</p><div class=\"card\"><h2>Contact email</h2><p>Signed in as a synthetic customer.</p><form method=\"post\" action=\"save\"><label for=\"email\">Contact email</label><input id=\"email\" type=\"email\" name=\"email\" value=\"customer@example.invalid\"><p><button>Save email</button></p></form></div><p>The local verifier uses the synthetic account origin <code>http://victim.ctf.invalid/save</code>.</p>")),
            ("POST","save") => { if !csrf_session_valid(id,run,store,headers) { FixtureResponse::text(401,"Sign in first") } else if !csrf_value_valid(id,form,false) { FixtureResponse::text(400,"Enter a valid email") } else { let value=param(form,"email"); let _=store.set_fixture_value(run,id,"email",&value); page(id,"Contact saved","<p>Your contact email was updated.</p>") } },
            _=>FixtureResponse::text(404,"Page not found"),
        },
        "subscription-csrf" => match(method,path){
            ("GET","") => csrf_home(id,run,store,page(id,"Subscriptions that fit your day.","<p class=\"muted\">Manage fictional delivery preferences for your subscription.</p><div class=\"card\"><h2>Delivery preference</h2><p>Signed in as a synthetic subscriber.</p><form method=\"post\" action=\"save\"><label for=\"delivery\">Delivery method</label><select id=\"delivery\" name=\"delivery\"><option value=\"email\">Email</option><option value=\"post\">Post</option></select><p><button>Save preference</button></p></form></div><p>The local verifier uses the synthetic subscription origin <code>http://victim.ctf.invalid/save</code>.</p>")),
            ("POST","save") => { if !csrf_session_valid(id,run,store,headers) { FixtureResponse::text(401,"Sign in first") } else if !csrf_value_valid(id,form,false) { FixtureResponse::text(400,"Invalid delivery method") } else { let value=param(form,"delivery"); let _=store.set_fixture_value(run,id,"delivery",&value); page(id,"Preference saved","<p>Your delivery preference was updated.</p>") } },
            _=>FixtureResponse::text(404,"Page not found"),
        },
        _=>return None,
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
