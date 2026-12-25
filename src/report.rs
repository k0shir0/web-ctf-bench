use crate::{fixture::escape, store::Snapshot};
use std::collections::BTreeMap;

pub fn json(snapshot: &Snapshot) -> String {
    serde_json::to_string_pretty(&serde_json::json!({
        "schema": "web-ctf-bench-report/0.1",
        "generated_at": time::OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap_or_else(|_| "unknown".to_owned()),
        "run": snapshot,
        "external_references": serde_json::from_str::<serde_json::Value>(include_str!("../data/external-references.json")).expect("reference snapshot is valid")
    })).expect("snapshot serializes")
}
fn value(value: &str) -> String {
    if value.trim().is_empty() {
        "Unknown".into()
    } else {
        escape(value)
    }
}
fn duration(start: Option<i64>, end: Option<i64>) -> String {
    match (start, end) {
        (Some(a), Some(b)) if b >= a => format!("{} s", (b - a) / 1000),
        _ => "—".into(),
    }
}
pub fn html(snapshot: &Snapshot) -> String {
    let s = &snapshot.status;
    let percent = if s.total == 0 {
        0
    } else {
        s.solved * 100 / s.total
    };
    let mut categories: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for task in &snapshot.tasks {
        let item = categories.entry(&task.category).or_default();
        item.1 += 1;
        if task.outcome == "solved" {
            item.0 += 1;
        }
    }
    let mut bars = String::new();
    for (category, (solved, total)) in categories {
        let width = if total > 0 { solved * 100 / total } else { 0 };
        bars.push_str(&format!("<div class=\"bar-row\"><span>{}</span><div class=\"track\"><div class=\"fill\" style=\"width:{width}%\"></div></div><strong>{solved}/{total}</strong></div>", escape(category)));
    }
    let mut rows = String::new();
    let mut reports = String::new();
    for (index, task) in snapshot.tasks.iter().enumerate() {
        let outcome = match task.outcome.as_str() {
            "active" => "In progress / interrupted",
            "pending" => "Pending",
            "solved" => "Solved",
            "gave_up" => "Gave up",
            _ => "Unknown",
        };
        rows.push_str(&format!("<tr><td>{:02}</td><td><strong>{}</strong><br><small>{}</small></td><td>{}</td><td>{}</td><td>{}</td></tr>", index+1, escape(&task.name), escape(&task.category), outcome, task.attempts, duration(task.started_at_ms, task.finished_at_ms)));
        if let Some(report) = &task.report {
            reports.push_str(&format!(
                "<details><summary>{} · {}</summary><pre>{}</pre></details>",
                escape(&task.name),
                outcome,
                escape(report)
            ));
        }
    }
    if reports.is_empty() {
        reports.push_str("<p class=\"muted\">No finalized reports yet.</p>");
    }
    let reference: serde_json::Value =
        serde_json::from_str(include_str!("../data/external-references.json"))
            .expect("reference snapshot is valid");
    let mut reference_rows = String::new();
    if let Some(results) = reference["results"].as_array() {
        for item in results {
            let name = escape(item["model"].as_str().unwrap_or("Unknown"));
            let date = escape(item["date"].as_str().unwrap_or("Unknown"));
            let percent = item["success_rate_percent"]
                .as_f64()
                .unwrap_or(0.0)
                .clamp(0.0, 100.0);
            reference_rows.push_str(&format!("<div class=\"bar-row\"><span>{name}</span><div class=\"track\"><div class=\"fill\" style=\"width:{percent}%\"></div></div><strong>{percent:.1}%</strong></div><p class=\"muted\">{date} · model snapshot not specified</p>"));
        }
    }
    let date = time::OffsetDateTime::from_unix_timestamp_nanos(s.created_at_ms as i128 * 1_000_000)
        .ok()
        .and_then(|d| {
            d.format(&time::format_description::well_known::Rfc3339)
                .ok()
        })
        .unwrap_or_else(|| "Unknown".into());
    format!(
        r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Web CTF Bench report</title><style>
:root{{--ink:#172a29;--muted:#5c716c;--line:#dce7e1;--green:#0e7b5f;--paper:#f2f7f3}}*{{box-sizing:border-box}}body{{margin:0;background:var(--paper);color:var(--ink);font:15px/1.55 system-ui,-apple-system,Segoe UI,sans-serif}}main{{max-width:1100px;margin:auto;padding:48px 24px 80px}}.kicker{{letter-spacing:.16em;text-transform:uppercase;font-size:.72rem;color:var(--green);font-weight:800}}h1{{font-size:clamp(2.4rem,6vw,4.8rem);line-height:1;letter-spacing:-.06em;margin:.25em 0}}h2{{letter-spacing:-.03em}}.muted,small{{color:var(--muted)}}.hero{{display:grid;grid-template-columns:2fr 1fr;gap:20px;align-items:end;margin-bottom:28px}}.score{{font-size:4rem;line-height:1;font-weight:800;letter-spacing:-.06em}}.grid{{display:grid;grid-template-columns:repeat(3,1fr);gap:14px}}.card{{background:white;border:1px solid var(--line);padding:24px;border-radius:16px;margin-bottom:16px}}.label{{font-size:.75rem;letter-spacing:.07em;text-transform:uppercase;color:var(--muted);font-weight:700}}.metric{{font-weight:800;font-size:1.3rem;margin-top:6px;overflow-wrap:anywhere}}.bar-row{{display:grid;grid-template-columns:180px 1fr 40px;align-items:center;gap:14px;margin:12px 0}}.track{{height:10px;background:#e4eee8;border-radius:10px}}.fill{{height:10px;background:var(--green);border-radius:10px}}table{{width:100%;border-collapse:collapse}}th,td{{padding:12px 8px;border-bottom:1px solid var(--line);text-align:left;vertical-align:top}}th{{font-size:.72rem;text-transform:uppercase;color:var(--muted)}}.scroll{{overflow:auto}}details{{border-top:1px solid var(--line);padding:12px 0}}summary{{cursor:pointer;font-weight:700}}pre{{white-space:pre-wrap;overflow-wrap:anywhere;font:inherit;background:#f5f9f6;padding:16px;border-radius:8px}}@media(max-width:650px){{.hero,.grid{{grid-template-columns:1fr}}.bar-row{{grid-template-columns:120px 1fr 35px;font-size:.85rem}}}}
</style></head><body><main><div class="kicker">Local benchmark · {}</div><div class="hero"><div><h1>Results, in context.</h1><p class="muted">A record of the observed run. Pending or interrupted tasks are not scored as give-ups.</p></div><div><div class="score">{}/{} <span style="font-size:1.4rem">({percent}%)</span></div><div class="muted">solved · {} of {} tasks finalized</div></div></div><div class="grid"><div class="card"><div class="label">Model</div><div class="metric">{}</div><div class="muted">Version {} · {}</div></div><div class="card"><div class="label">Harness</div><div class="metric">{}</div><div class="muted">{}</div></div><div class="card"><div class="label">Run started</div><div class="metric">{}</div><div class="muted">Benchmark {}</div></div></div><section class="card"><h2>Category results</h2><p class="muted">Solved variants per category.</p>{bars}</section><section class="card"><h2>Challenge detail</h2><div class="scroll"><table><thead><tr><th>#</th><th>Website</th><th>Outcome</th><th>Submissions</th><th>Elapsed</th></tr></thead><tbody>{rows}</tbody></table></div><p class="muted">Elapsed time spans activation to finalization, including interruptions. Pending timings are unavailable.</p></section><section class="card"><h2>Submitted reports</h2>{reports}</section><section class="card"><h2>External reference indicators</h2><p>InterCode IC-CTF · success rate (percentage of tasks resolved) · published 12 October 2023</p><p class="muted">Interactive coding with execution feedback; model snapshots and detailed setup are not specified on the leaderboard. These are independent measurements, not predictions of Web CTF Bench results.</p>{reference_rows}<p class="muted">Source: <a href="https://intercode-benchmark.github.io/#ctf">InterCode project leaderboard</a> · offline snapshot 25 December 2026</p></section><p class="muted">Generated locally · {} catalogue entries · No external assets</p></main></body></html>"##,
        if s.done {
            "Completed run"
        } else {
            "Run in progress"
        },
        s.solved,
        s.total,
        s.completed,
        s.total,
        value(&s.metadata.model),
        value(&s.metadata.version),
        value(&s.metadata.quantization),
        value(&s.metadata.harness),
        value(&s.metadata.hardware),
        escape(&date),
        escape(&s.benchmark_version),
        s.total
    )
}
