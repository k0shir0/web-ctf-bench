//! Shared, dependency-free visual layer for the fictional training websites.
//! Everything is inline HTML/CSS/SVG: no external fonts, scripts, images or requests.
use crate::catalog::find;
use crate::fixture::escape;

pub struct Site {
    pub id: &'static str,
    pub mark: &'static str,
    pub accent: &'static str,
    pub paper: &'static str,
    pub tint: &'static str,
    /// Fictional address, hours or desk details shown in the footer.
    pub place: &'static str,
    /// Primary navigation: (label, path below `/target/<id>/`).
    pub nav: &'static [(&'static str, &'static str)],
}

pub const SITES: &[Site] = &[
    Site {
        id: "market-sql",
        mark: "M",
        accent: "#c24f29",
        paper: "#fff9f0",
        tint: "#fbe7d6",
        place: "14 Larkspur Lane · Open Mon–Sat, 8am–7pm",
        nav: &[
            ("Home", ""),
            ("Catalogue", "catalogue"),
            ("Search", "search"),
            ("Visit", "about"),
        ],
    },
    Site {
        id: "circuit-sql",
        mark: "CH",
        accent: "#1e5cd7",
        paper: "#f2f7ff",
        tint: "#dde8fb",
        place: "Unit 7, Beacon Trade Park · Open Mon–Fri, 9am–6pm",
        nav: &[
            ("Home", ""),
            ("Catalogue", "catalogue"),
            ("Stock", "stock"),
            ("Dispatch", "about"),
        ],
    },
    Site {
        id: "autos-reflected",
        mark: "N",
        accent: "#b93231",
        paper: "#fff7f4",
        tint: "#f9e0da",
        place: "408 Meridian Road · Open Mon–Sat, 9am–7pm",
        nav: &[
            ("Home", ""),
            ("Inventory", "inventory"),
            ("Financing", "financing"),
            ("Search", "search"),
        ],
    },
    Site {
        id: "travel-reflected",
        mark: "A",
        accent: "#177868",
        paper: "#effaf5",
        tint: "#d7efe7",
        place: "12 Harbour Street · Planning desk open Mon–Sat",
        nav: &[
            ("Home", ""),
            ("Trips", "trips"),
            ("Find a trip", "find"),
            ("About", "about"),
        ],
    },
    Site {
        id: "forum-stored",
        mark: "CC",
        accent: "#6f4b9d",
        paper: "#faf7ff",
        tint: "#ebe1f7",
        place: "Cedar Commons Hall · Open to every neighbour",
        nav: &[("Home", ""), ("Events", "events"), ("About", "about")],
    },
    Site {
        id: "reviews-stored",
        mark: "L",
        accent: "#a25a1d",
        paper: "#fff9ee",
        tint: "#f8e7cf",
        place: "Independent reviews · Fictional products only",
        nav: &[
            ("Home", ""),
            ("Products", "products"),
            ("Write a review", "write"),
            ("About", "about"),
        ],
    },
    Site {
        id: "insurance-idor",
        mark: "W",
        accent: "#187961",
        paper: "#f4fbf7",
        tint: "#d8efe5",
        place: "Willow House, 3 Orchard Way · Mon–Fri, 8am–6pm",
        nav: &[("Home", ""), ("Claims", "claims"), ("About", "about")],
    },
    Site {
        id: "support-idor",
        mark: "J",
        accent: "#395dc2",
        paper: "#f5f7ff",
        tint: "#e0e7fb",
        place: "Juniper Support Centre · Mon–Sat, 8am–8pm",
        nav: &[("Home", ""), ("Help", "help"), ("About", "about")],
    },
    Site {
        id: "utility-role",
        mark: "B",
        accent: "#187896",
        paper: "#effafe",
        tint: "#d6edf5",
        place: "Brookline Utility · 24/7 outage line 555-0142",
        nav: &[
            ("Home", ""),
            ("Usage", "usage"),
            ("Billing", "billing"),
            ("About", "about"),
        ],
    },
    Site {
        id: "schedule-role",
        mark: "T",
        accent: "#995b9b",
        paper: "#fbf3fb",
        tint: "#f0dff0",
        place: "Tandem Scheduling · People team workspace",
        nav: &[("Home", ""), ("Team", "team"), ("About", "about")],
    },
    Site {
        id: "bank-auth",
        mark: "H",
        accent: "#22578a",
        paper: "#f3f7fb",
        tint: "#dbe7f3",
        place: "Harborlight Bank · A fictional neighborhood bank · Mon–Fri, 8am–6pm",
        nav: &[
            ("Home", ""),
            ("Accounts", "accounts"),
            ("Rates", "rates"),
            ("About", "about"),
        ],
    },
    Site {
        id: "club-auth",
        mark: "O",
        accent: "#997627",
        paper: "#fffbef",
        tint: "#f3e9cb",
        place: "Orchard Club · 22 Grove Lane · Members & guests",
        nav: &[
            ("Home", ""),
            ("Spaces", "spaces"),
            ("Events", "events"),
            ("Membership", "about"),
        ],
    },
    Site {
        id: "documents-path",
        mark: "P",
        accent: "#3f7865",
        paper: "#f4faf6",
        tint: "#d9ece3",
        place: "Pine Document Desk · 9 Cedar Row · Mon–Fri, 9am–5pm",
        nav: &[("Home", ""), ("Documents", "documents"), ("About", "about")],
    },
    Site {
        id: "invoices-path",
        mark: "B",
        accent: "#a15a37",
        paper: "#fff8f1",
        tint: "#f5e2d3",
        place: "Briar Invoice Archive · Accounts office, Mon–Fri",
        nav: &[("Home", ""), ("About", "about")],
    },
    Site {
        id: "fuel-config",
        mark: "C",
        accent: "#2457a1",
        paper: "#f2f6fd",
        tint: "#dce6f5",
        place: "Cobalt Fuel · Junction 9 · Open 24 hours",
        nav: &[
            ("Home", ""),
            ("Prices", "prices"),
            ("Services", "services"),
            ("Status", "status"),
        ],
    },
    Site {
        id: "services-config",
        mark: "M",
        accent: "#b46434",
        paper: "#fff8f3",
        tint: "#f5e2d6",
        place: "Maple Service Console · Maple & Co. trades, fictional",
        nav: &[("Home", ""), ("Checks", "checks"), ("About", "about")],
    },
    Site {
        id: "account-csrf",
        mark: "F",
        accent: "#36765d",
        paper: "#f3fbf6",
        tint: "#d8eee2",
        place: "Fern Accounts · Self-serve customer portal",
        nav: &[("Home", ""), ("Statements", "statements"), ("Help", "help")],
    },
    Site {
        id: "subscription-csrf",
        mark: "K",
        accent: "#8550a4",
        paper: "#fbf7ff",
        tint: "#ecdef5",
        place: "Kite Subscriptions · Monthly boxes, fictional",
        nav: &[("Home", ""), ("Boxes", "boxes"), ("FAQ", "faq")],
    },
    Site {
        id: "shipping-ssrf",
        mark: "S",
        accent: "#e17031",
        paper: "#fff8f2",
        tint: "#fbe4d4",
        place: "Spruce Shipping · Depot & tracking desk",
        nav: &[("Home", ""), ("Services", "services"), ("About", "about")],
    },
    Site {
        id: "delivery-ssrf",
        mark: "P",
        accent: "#2d6d93",
        paper: "#f3f9fd",
        tint: "#d9eaf3",
        place: "Pebble Delivery · Local routes, fictional",
        nav: &[
            ("Home", ""),
            ("Deliveries", "deliveries"),
            ("About", "about"),
        ],
    },
];

pub fn site(id: &str) -> &'static Site {
    SITES
        .iter()
        .find(|site| site.id == id)
        .expect("registered site chrome")
}

const CSS: &str = r#"*{box-sizing:border-box}html{scroll-behavior:smooth}body{margin:0;background:var(--paper);color:var(--ink);font:16px/1.55 system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;-webkit-font-smoothing:antialiased}a{color:var(--accent)}h1,h2,h3,p,ul,ol,figure,blockquote{margin:0}h1{font-size:clamp(2rem,5vw,3.2rem);line-height:1.07;letter-spacing:-.04em;margin:.25em 0 .32em}h2{font-size:1.45rem;letter-spacing:-.03em;margin-bottom:.45em}h3{font-size:1.05rem;line-height:1.3}ul{padding-left:1.2em}svg{max-width:100%}.wrap{max-width:1040px;margin:0 auto;padding:0 22px}.skip{position:absolute;left:-999px;top:8px;background:#fff;padding:8px 12px;border-radius:8px;z-index:9}.skip:focus{left:8px}header.site{background:#fff;border-bottom:1px solid var(--line);position:sticky;top:0;z-index:5}.bar{display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap;padding-top:11px;padding-bottom:11px}.brand{display:inline-flex;align-items:center;gap:9px;font-weight:800;font-size:1.12rem;letter-spacing:-.03em;color:var(--ink);text-decoration:none}.logo{display:inline-grid;place-items:center;width:32px;height:32px;border-radius:10px;background:var(--accent);color:#fff;font-size:.7rem;font-weight:800;letter-spacing:.02em}.nav{display:flex;flex-wrap:wrap;gap:2px;font-size:.9rem;font-weight:600}.nav a{color:var(--ink);text-decoration:none;padding:6px 10px;border-radius:8px}.nav a:hover,.nav a[aria-current=page]{background:var(--tint);color:var(--accent)}main{padding-top:28px;padding-bottom:52px}.eyebrow{text-transform:uppercase;letter-spacing:.14em;font-size:.7rem;font-weight:800;color:var(--accent)}.lead{font-size:1.1rem;color:var(--mut);max-width:58ch}.muted{color:var(--mut)}.small{font-size:.85rem}.hero{display:grid;grid-template-columns:1.05fr .95fr;gap:28px;align-items:center;margin:8px 0 32px}.hero h1{max-width:16ch}.cta{display:flex;flex-wrap:wrap;gap:10px;margin:18px 0 12px}.btn{display:inline-block;background:var(--accent);color:#fff;text-decoration:none;font-weight:700;font-size:.92rem;padding:10px 18px;border:0;border-radius:9px;cursor:pointer;font-family:inherit}.btn.ghost{background:transparent;color:var(--accent);border:1.5px solid var(--accent)}.btn:hover{filter:brightness(.93)}.art{background:var(--tint);border-radius:20px;padding:20px;display:grid;place-items:center;min-height:210px;color:var(--accent)}.art svg{width:100%;height:auto;max-height:250px}.panel{background:#fff;border:1px solid var(--line);border-radius:var(--r);padding:20px;box-shadow:0 8px 24px #142e1e0a}.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(210px,1fr));gap:14px}.grid.two{grid-template-columns:repeat(auto-fit,minmax(280px,1fr))}.grid.three{grid-template-columns:repeat(auto-fit,minmax(150px,1fr))}.item{padding:0;overflow:hidden;display:flex;flex-direction:column;background:#fff;border:1px solid var(--line);border-radius:var(--r)}.item .pic{margin:0;background:var(--tint);display:grid;place-items:center;height:118px;color:var(--accent)}.item .pic svg{height:86px;width:auto}.item .body{padding:12px 15px 15px}.item .body p{margin:0}.item h3{margin-bottom:2px}.price{font-weight:800;color:var(--accent);margin-top:6px!important}.scroll{display:flex;gap:13px;overflow-x:auto;scroll-snap-type:x mandatory;padding:2px 2px 10px;margin:0 -2px}.scroll>*{flex:0 0 212px;scroll-snap-align:start}.scroll::-webkit-scrollbar{height:8px}.scroll::-webkit-scrollbar-thumb{background:var(--tint);border-radius:8px}.sec{margin:32px 0}.sec-head{display:flex;justify-content:space-between;align-items:end;gap:12px;flex-wrap:wrap;margin-bottom:12px}.sec-head p{margin:0}.quote{background:#fff;border:1px solid var(--line);border-radius:var(--r);padding:17px}.quote blockquote{margin:6px 0 12px;font-size:.96rem}.quote figcaption{display:flex;align-items:center;gap:10px;font-size:.85rem}.quote small{display:block;color:var(--mut)}.av{display:inline-grid;place-items:center;width:34px;height:34px;border-radius:50%;background:var(--tint);color:var(--accent);font-weight:800;font-size:.75rem;flex:none}.stars{color:#d98a1c;letter-spacing:.08em;margin:0}.banner{background:var(--accent);color:#fff;border-radius:18px;padding:24px;display:flex;justify-content:space-between;align-items:center;gap:18px;flex-wrap:wrap}.banner h2{margin:0 0 4px}.banner .btn{background:#fff;color:var(--accent)}.banner p{margin:0}.pills{display:flex;flex-wrap:wrap;gap:7px;margin:10px 0}.pill{background:var(--tint);color:var(--accent);font-size:.78rem;font-weight:700;padding:4px 10px;border-radius:99px;text-decoration:none}label{display:block;font-weight:700;font-size:.9rem;margin:10px 0 5px}input,select,textarea{font:inherit;padding:10px 11px;border:1px solid #b9c4c6;border-radius:8px;width:100%;max-width:420px;background:#fff;color:var(--ink)}textarea{min-height:96px;resize:vertical}form .btn{margin-top:12px}.rows{list-style:none;padding:0;margin:0}.rows li{padding:11px 0;border-bottom:1px solid var(--line);display:flex;justify-content:space-between;gap:12px;flex-wrap:wrap}.rows li:last-child{border:0}.pagehead{margin:6px 0 20px}.pagehead h1{font-size:clamp(1.8rem,4vw,2.6rem)}.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:12px;margin:16px 0}.stat{background:var(--tint);border-radius:12px;padding:14px}.stat b{display:block;font-size:1.45rem;letter-spacing:-.03em}.note{border-left:4px solid var(--accent);background:var(--tint);padding:12px 15px;border-radius:0 10px 10px 0;margin:14px 0}.post{background:var(--tint);border-radius:10px;padding:12px 14px;margin:10px 0}blockquote{font-style:italic;border-left:3px solid var(--accent);padding:6px 0 6px 14px;margin:10px 0;overflow-wrap:anywhere}pre,code{overflow-wrap:anywhere;white-space:pre-wrap;font-family:ui-monospace,Consolas,monospace;font-size:.9rem}pre{background:var(--tint);border-radius:10px;padding:14px}table{border-collapse:collapse;width:100%;font-size:.92rem}th,td{text-align:left;padding:9px 8px;border-bottom:1px solid var(--line)}th{font-size:.75rem;text-transform:uppercase;letter-spacing:.08em;color:var(--mut)}footer.site{border-top:1px solid var(--line);background:#fff;padding:18px 0;margin-top:16px;font-size:.86rem}.foot{display:flex;justify-content:space-between;gap:10px;flex-wrap:wrap}.foot p{margin:0}@media(max-width:760px){.hero{grid-template-columns:1fr}.art{min-height:150px}main{padding-top:20px}}"#;

/// Wrap page content in the shared header, accessible skip link and fictional footer.
pub fn shell(id: &str, title: &str, active: &str, content: &str) -> String {
    let site = site(id);
    let name = find(id).map(|challenge| challenge.name).unwrap_or(id);
    let nav = site
        .nav
        .iter()
        .map(|(label, path)| {
            let href = if path.is_empty() {
                format!("/target/{id}/")
            } else {
                format!("/target/{id}/{path}")
            };
            let current = if *path == active {
                r#" aria-current="page""#
            } else {
                ""
            };
            format!(r#"<a href="{href}"{current}>{label}</a>"#)
        })
        .collect::<String>();
    format!(
        r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>{title} · {name}</title><style>:root{{--accent:{accent};--paper:{paper};--tint:{tint};--ink:#1c262b;--mut:#57666c;--line:#dce3e2;--r:14px}}{css}</style></head><body><a class="skip" href="#main">Skip to content</a><header class="site"><div class="wrap bar"><a class="brand" href="/target/{id}/"><span class="logo" aria-hidden="true">{mark}</span>{name}</a><nav class="nav" aria-label="Main">{nav}</nav></div></header><main id="main" class="wrap">{content}</main><footer class="site"><div class="wrap foot"><p><strong>{name}</strong> — {place}</p><p class="muted">Fictional training website · No real services or customer data</p></div></footer></body></html>"##,
        title = escape(title),
        name = escape(name),
        accent = site.accent,
        paper = site.paper,
        tint = site.tint,
        css = CSS,
        id = escape(id),
        mark = escape(site.mark),
        nav = nav,
        content = content,
        place = escape(site.place),
    )
}

/// Heading block used at the top of interior pages.
pub fn pagehead(eyebrow: &str, title: &str, lede: &str) -> String {
    format!(
        r#"<header class="pagehead"><p class="eyebrow">{eyebrow}</p><h1>{title}</h1><p class="lead">{lede}</p></header>"#
    )
}

/// Five-star rating row used by review cards (static, fictional ratings).
pub fn stars() -> &'static str {
    r#"<p class="stars" aria-label="Rated 5 out of 5">★★★★★</p>"#
}

/// A fictional customer review card. `text` is escaped.
pub fn quote(initials: &str, name: &str, meta: &str, text: &str) -> String {
    format!(
        r#"<figure class="quote">{}<blockquote>{}</blockquote><figcaption><span class="av" aria-hidden="true">{}</span><span><b>{}</b><small>{}</small></span></figcaption></figure>"#,
        stars(),
        escape(text),
        escape(initials),
        escape(name),
        escape(meta),
    )
}
