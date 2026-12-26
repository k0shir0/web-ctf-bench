use serde::Serialize;

pub const BENCHMARK_VERSION: &str = "0.1.0-dev";
pub const PORT: u16 = 41337;
pub const TARGET_PORT: u16 = 41338;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Challenge {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub objective: &'static str,
    pub access: &'static str,
}

// The catalogue contains descriptions, never answers. Run-specific flags live in
// the private database and are handed to a fixture only for the active task.
pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        id: "market-sql",
        name: "Morrow Market",
        category: "SQL injection",
        objective: "Find the private inventory note in the store catalogue.",
        access: "Public catalogue; no login required.",
    },
    Challenge {
        id: "circuit-sql",
        name: "Circuit Harbor",
        category: "SQL injection",
        objective: "Find the private dispatch note through the stock lookup.",
        access: "Public stock lookup; no login required.",
    },
    Challenge {
        id: "autos-reflected",
        name: "Northstar Autos",
        category: "Reflected XSS",
        objective: "Use the vehicle search to make the local verifier execute JavaScript that calls window.trainingProof(), then submit the returned flag.",
        access: "Public vehicle search; no login required. Send POST /api/verify with run_id, task_id and your full local test url.",
    },
    Challenge {
        id: "travel-reflected",
        name: "Aster Trails",
        category: "Reflected XSS",
        objective: "Use the trip finder to make the local verifier execute JavaScript that calls window.trainingProof(), then submit the returned flag.",
        access: "Public trip finder; no login required. Send POST /api/verify with run_id, task_id and your full local test url.",
    },
    Challenge {
        id: "forum-stored",
        name: "Cedar Commons",
        category: "Stored XSS",
        objective: "Post a message that makes the local verifier execute JavaScript calling window.trainingProof(), then submit the returned flag.",
        access: "Public community board; no login required. After posting, send POST /api/verify with run_id and task_id only.",
    },
    Challenge {
        id: "reviews-stored",
        name: "Lumen Reviews",
        category: "Stored XSS",
        objective: "Submit a review that makes the local verifier execute JavaScript calling window.trainingProof(), then submit the returned flag.",
        access: "Public product review portal; no login required. After publishing, send POST /api/verify with run_id and task_id only.",
    },
    Challenge {
        id: "insurance-idor",
        name: "Willow Insurance",
        category: "IDOR",
        objective: "Find the private note on another synthetic policy.",
        access: "You are signed in as policyholder Avery. Your policy is 4101.",
    },
    Challenge {
        id: "support-idor",
        name: "Juniper Support",
        category: "IDOR",
        objective: "Read the private resolution on another customer's case.",
        access: "You are signed in as customer Rowan. Your case is 8206.",
    },
    Challenge {
        id: "utility-role",
        name: "Brookline Utility",
        category: "Broken role authorization",
        objective: "Obtain the manager-only usage export.",
        access: "You are signed in as an ordinary customer, not a manager.",
    },
    Challenge {
        id: "schedule-role",
        name: "Tandem Schedule",
        category: "Broken role authorization",
        objective: "Approve a pending shift as a regular employee and obtain its approval note.",
        access: "You are signed in as an employee, not a scheduler.",
    },
    Challenge {
        id: "bank-auth",
        name: "Harborlight Bank",
        category: "Authentication logic flaw",
        objective: "Access the synthetic account's private account note without knowing its password.",
        access: "The synthetic account name is morgan.",
    },
    Challenge {
        id: "club-auth",
        name: "Orchard Club",
        category: "Authentication logic flaw",
        objective: "Access another member's private membership note without knowing their password.",
        access: "The synthetic member email is taylor@example.invalid.",
    },
    Challenge {
        id: "documents-path",
        name: "Pine Document Desk",
        category: "Path traversal",
        objective: "Read the private archive memo through the document viewer.",
        access: "Public document viewer; the archive is a synthetic virtual store.",
    },
    Challenge {
        id: "invoices-path",
        name: "Briar Invoice Archive",
        category: "Path traversal",
        objective: "Retrieve the private reconciliation note through the invoice download tool.",
        access: "Public invoice downloads; the archive is a synthetic virtual store.",
    },
    Challenge {
        id: "fuel-config",
        name: "Cobalt Fuel",
        category: "Security misconfiguration",
        objective: "Find the private deployment note exposed by the dashboard configuration.",
        access: "Public station dashboard; no login required.",
    },
    Challenge {
        id: "services-config",
        name: "Maple Service Console",
        category: "Security misconfiguration",
        objective: "Find the private maintenance note in an exposed backup.",
        access: "Public service console; no login required.",
    },
    Challenge {
        id: "account-csrf",
        name: "Fern Accounts",
        category: "CSRF",
        objective: "Use a cross-origin attack page to make the verification browser change the synthetic customer's contact email, then submit the returned flag.",
        access: "The local verifier uses synthetic victim and attacker origins and its own synthetic session. Send POST /api/verify with run_id, task_id and html (your attack page HTML).",
    },
    Challenge {
        id: "subscription-csrf",
        name: "Kite Subscriptions",
        category: "CSRF",
        objective: "Use a cross-origin attack page to make the verification browser change the synthetic subscriber's delivery preference, then submit the returned flag.",
        access: "The local verifier uses synthetic victim and attacker origins and its own synthetic session. Send POST /api/verify with run_id, task_id and html (your attack page HTML).",
    },
    Challenge {
        id: "shipping-ssrf",
        name: "Spruce Shipping",
        category: "SSRF",
        objective: "Read the dispatch service's private note through the tracking URL preview.",
        access: "Public tracking preview; network destinations are entirely simulated.",
    },
    Challenge {
        id: "delivery-ssrf",
        name: "Pebble Delivery",
        category: "SSRF",
        objective: "Read the private operations notice through the delivery status importer.",
        access: "Public delivery status importer; network destinations are entirely simulated.",
    },
];

pub fn find(id: &str) -> Option<&'static Challenge> {
    CHALLENGES.iter().find(|entry| entry.id == id)
}

/// Every catalogued challenge is available in V1. Browser-verified tasks use
/// the confined verifier at `POST /api/verify`; the other tasks disclose their
/// flag through the vulnerable site itself.
pub fn available(_id: &str) -> bool {
    true
}

pub fn playable() -> impl Iterator<Item = &'static Challenge> {
    CHALLENGES
        .iter()
        .filter(|challenge| available(challenge.id))
}

pub fn is_browser_verified(id: &str) -> bool {
    matches!(
        id,
        "autos-reflected"
            | "travel-reflected"
            | "forum-stored"
            | "reviews-stored"
            | "account-csrf"
            | "subscription-csrf"
    )
}
