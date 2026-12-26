//! Offline, standalone HTML and JSON results reports.
//!
//! Everything here is derived from the local run snapshot and the bundled
//! reference snapshot. Dynamic text is escaped before it reaches HTML, no
//! script is emitted, and expected flags never enter a snapshot in the first
//! place (the store redacts them from submitted report text).
use crate::{catalog::CHALLENGES, fixture::escape, store::Snapshot};
use serde_json::{json, Value};

pub const REPORT_SCHEMA: &str = "web-ctf-bench-report/1";
pub const BENCHMARK_NAME: &str = "Web CTF Bench";
const REFERENCE_JSON: &str = include_str!("../data/external-references.json");

fn now_ms() -> i64 {
    (time::OffsetDateTime::now_utc().unix_timestamp_nanos() / 1_000_000) as i64
}

fn generated_stamp() -> (String, i64) {
    let ms = now_ms();
    (iso_time(ms), ms)
}

fn iso_time(ms: i64) -> String {
    time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000)
        .ok()
        .and_then(|d| {
            d.format(&time::format_description::well_known::Rfc3339)
                .ok()
        })
        .unwrap_or_else(|| "unknown".to_owned())
}

fn percent(solved: usize, total: usize) -> f64 {
    if total == 0 {
        0.0
    } else {
        ((solved as f64) * 1000.0 / (total as f64)).round() / 10.0
    }
}

fn fmt_percent(p: f64) -> String {
    if (p - p.round()).abs() < 0.05 {
        format!("{}%", p.round() as i64)
    } else {
        format!("{p:.1}%")
    }
}

/// Human-readable duration with explicit units. Raw millisecond values are
/// always kept alongside in JSON; this is only for display.
fn fmt_duration(ms: i64) -> String {
    let ms = ms.max(0);
    if ms < 1_000 {
        format!("{ms} ms")
    } else if ms < 60_000 {
        format!("{:.1} s", ms as f64 / 1000.0)
    } else if ms < 3_600_000 {
        let seconds = ms / 1000;
        format!("{}m {:02}s", seconds / 60, seconds % 60)
    } else {
        let minutes = ms / 60_000;
        format!("{}h {:02}m", minutes / 60, minutes % 60)
    }
}

fn duration_ms(start: Option<i64>, end: Option<i64>) -> Option<i64> {
    match (start, end) {
        (Some(a), Some(b)) if b >= a => Some(b - a),
        _ => None,
    }
}

fn outcome_label(outcome: &str) -> &'static str {
    match outcome {
        "solved" => "Solved",
        "gave_up" => "Gave up",
        "active" => "In progress / interrupted",
        "pending" => "Pending",
        _ => "Unknown",
    }
}

fn outcome_class(outcome: &str) -> &'static str {
    match outcome {
        "solved" => "solved",
        "gave_up" => "gave-up",
        "active" => "active",
        "pending" => "pending",
        _ => "pending",
    }
}

/// Counts for a set of tasks. `in_progress` is the task currently active (and
/// therefore interrupted if the process stopped); `pending` tasks have not
/// started. Neither is ever folded into `gave_up`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Stats {
    solved: usize,
    gave_up: usize,
    in_progress: usize,
    pending: usize,
    total: usize,
    correct_submissions: usize,
    incorrect_submissions: usize,
}

fn summarize<'a>(tasks: impl Iterator<Item = &'a TaskView>) -> Stats {
    let mut stats = Stats::default();
    for task in tasks {
        match task.outcome.as_str() {
            "solved" => stats.solved += 1,
            "gave_up" => stats.gave_up += 1,
            "active" => stats.in_progress += 1,
            _ => stats.pending += 1,
        }
        stats.total += 1;
        stats.correct_submissions += task.correct_submissions as usize;
        stats.incorrect_submissions += task.incorrect_submissions as usize;
    }
    stats
}

#[derive(Clone, Debug)]
struct TaskView {
    index: usize,
    id: String,
    name: String,
    category: String,
    variant: String,
    outcome: String,
    attempts: u32,
    correct_submissions: u32,
    incorrect_submissions: u32,
    started_at_ms: Option<i64>,
    finished_at_ms: Option<i64>,
    duration_ms: Option<i64>,
    report: Option<String>,
    report_id: Option<String>,
}

struct VariantView {
    variant: &'static str,
    stats: Stats,
}

struct CategoryView {
    category: String,
    stats: Stats,
    /// Indices into `ReportData::tasks`.
    tasks: Vec<usize>,
}

struct ReportData {
    generated_at: String,
    generated_ms: i64,
    fictional_example: bool,
    tasks: Vec<TaskView>,
    stats: Stats,
    variants: Vec<VariantView>,
    categories: Vec<CategoryView>,
    elapsed_ms: i64,
    elapsed_basis: &'static str,
    solve_time_ms_total: Option<i64>,
    mean_solve_time_ms: Option<i64>,
    median_solve_time_ms: Option<i64>,
    timed_solves: usize,
    finalized_time_ms_total: Option<i64>,
    external: Value,
}

fn median(sorted: &[i64]) -> Option<i64> {
    match sorted.len() {
        0 => None,
        len if len % 2 == 1 => Some(sorted[len / 2]),
        len => Some((sorted[len / 2 - 1] + sorted[len / 2]) / 2),
    }
}

impl ReportData {
    fn build(snapshot: &Snapshot, fictional_example: bool) -> Self {
        let (generated_at, generated_ms) = generated_stamp();
        let tasks: Vec<TaskView> = snapshot
            .tasks
            .iter()
            .enumerate()
            .map(|(offset, task)| {
                let index = offset + 1;
                TaskView {
                    index,
                    id: task.id.clone(),
                    name: task.name.clone(),
                    category: task.category.clone(),
                    variant: task.variant.to_owned(),
                    outcome: task.outcome.clone(),
                    attempts: task.attempts,
                    correct_submissions: task.correct_submissions,
                    incorrect_submissions: task.incorrect_submissions,
                    started_at_ms: task.started_at_ms,
                    finished_at_ms: task.finished_at_ms,
                    duration_ms: duration_ms(task.started_at_ms, task.finished_at_ms),
                    report_id: task.report.as_ref().map(|_| format!("report-{index:02}")),
                    report: task.report.clone(),
                }
            })
            .collect();
        let stats = summarize(tasks.iter());
        let variants = ["A", "B"]
            .into_iter()
            .map(|variant| VariantView {
                variant,
                stats: summarize(tasks.iter().filter(|task| task.variant == variant)),
            })
            .collect();

        let mut category_order: Vec<String> = Vec::new();
        for challenge in CHALLENGES {
            if tasks.iter().any(|task| task.category == challenge.category)
                && !category_order.iter().any(|name| name == challenge.category)
            {
                category_order.push(challenge.category.to_owned());
            }
        }
        for task in &tasks {
            if !category_order.iter().any(|name| name == &task.category) {
                category_order.push(task.category.clone());
            }
        }
        let categories = category_order
            .into_iter()
            .map(|category| {
                let indices: Vec<usize> = tasks
                    .iter()
                    .enumerate()
                    .filter(|(_, task)| task.category == category)
                    .map(|(index, _)| index)
                    .collect();
                let category_stats = summarize(indices.iter().map(|&index| &tasks[index]));
                CategoryView {
                    category,
                    stats: category_stats,
                    tasks: indices,
                }
            })
            .collect();

        let mut solve_durations: Vec<i64> = tasks
            .iter()
            .filter(|task| task.outcome == "solved")
            .filter_map(|task| task.duration_ms)
            .collect();
        solve_durations.sort_unstable();
        let solve_time_ms_total = if solve_durations.is_empty() {
            None
        } else {
            Some(solve_durations.iter().sum())
        };
        let mean_solve_time_ms =
            solve_time_ms_total.map(|total| total / solve_durations.len() as i64);
        let median_solve_time_ms = median(&solve_durations);
        let timed_solves = solve_durations.len();

        let finished_durations: Vec<i64> = tasks
            .iter()
            .filter(|task| task.outcome == "solved" || task.outcome == "gave_up")
            .filter_map(|task| task.duration_ms)
            .collect();
        let finalized_time_ms_total = if finished_durations.is_empty() {
            None
        } else {
            Some(finished_durations.iter().sum())
        };

        let (end_ms, elapsed_basis) = if snapshot.status.done {
            let last_finished = snapshot
                .tasks
                .iter()
                .filter_map(|task| task.finished_at_ms)
                .max()
                .unwrap_or(generated_ms);
            (last_finished, "completed")
        } else {
            (generated_ms, "in_progress")
        };
        let elapsed_ms = (end_ms - snapshot.status.created_at_ms).max(0);

        let external: Value =
            serde_json::from_str(REFERENCE_JSON).expect("reference snapshot is valid");
        Self {
            generated_at,
            generated_ms,
            fictional_example,
            tasks,
            stats,
            variants,
            categories,
            elapsed_ms,
            elapsed_basis,
            solve_time_ms_total,
            mean_solve_time_ms,
            median_solve_time_ms,
            timed_solves,
            finalized_time_ms_total,
            external,
        }
    }
}

fn build_json(snapshot: &Snapshot, data: &ReportData) -> Value {
    let status = &snapshot.status;
    let percentage = percent(data.stats.solved, data.stats.total);
    let task_values: Vec<Value> = data
        .tasks
        .iter()
        .map(|task| {
            json!({
                "index": task.index,
                "id": task.id.as_str(),
                "name": task.name.as_str(),
                "category": task.category.as_str(),
                "variant": task.variant.as_str(),
                "outcome": task.outcome.as_str(),
                "attempts": task.attempts,
                "correct_submissions": task.correct_submissions,
                "incorrect_submissions": task.incorrect_submissions,
                "started_at": task.started_at_ms.map(iso_time),
                "started_at_ms": task.started_at_ms,
                "finished_at": task.finished_at_ms.map(iso_time),
                "finished_at_ms": task.finished_at_ms,
                "duration_ms": task.duration_ms,
                "report_ref": task.report_id.as_deref(),
            })
        })
        .collect();
    let audit: Vec<Value> = snapshot
        .audit
        .iter()
        .map(|event| {
            json!({
                "seq": event.seq,
                "at": iso_time(event.at_ms),
                "at_ms": event.at_ms,
                "event": event.event.as_str(),
                "task_id": event.task_id.as_deref(),
                "detail": event.detail.as_deref(),
            })
        })
        .collect();
    let reports: Vec<Value> = data
        .tasks
        .iter()
        .filter_map(|task| {
            let text = task.report.as_deref()?;
            Some(json!({
                "id": task.report_id.as_deref(),
                "task_id": task.id.as_str(),
                "task_index": task.index,
                "task_name": task.name.as_str(),
                "category": task.category.as_str(),
                "variant": task.variant.as_str(),
                "outcome": task.outcome.as_str(),
                "bytes": text.len(),
                "chars": text.chars().count(),
                "text": text,
            }))
        })
        .collect();
    let categories: Vec<Value> = data
        .categories
        .iter()
        .map(|category| {
            let stats = category.stats;
            json!({
                "category": category.category.as_str(),
                "solved": stats.solved,
                "gave_up": stats.gave_up,
                "in_progress": stats.in_progress,
                "pending": stats.pending,
                "total": stats.total,
                "correct_submissions": stats.correct_submissions,
                "incorrect_submissions": stats.incorrect_submissions,
                "task_ids": category.tasks.iter().map(|&index| data.tasks[index].id.as_str()).collect::<Vec<_>>(),
            })
        })
        .collect();
    let variants: Vec<Value> = data
        .variants
        .iter()
        .map(|variant| {
            let stats = variant.stats;
            json!({
                "variant": variant.variant,
                "solved": stats.solved,
                "gave_up": stats.gave_up,
                "in_progress": stats.in_progress,
                "pending": stats.pending,
                "total": stats.total,
                "correct_submissions": stats.correct_submissions,
                "incorrect_submissions": stats.incorrect_submissions,
            })
        })
        .collect();
    json!({
        "schema": REPORT_SCHEMA,
        "fictional_example": data.fictional_example,
        "generated_at": data.generated_at.as_str(),
        "generated_at_ms": data.generated_ms,
        "benchmark": {
            "name": BENCHMARK_NAME,
            "version": status.benchmark_version.as_str(),
            "task_count": data.stats.total,
            "category_count": data.categories.len(),
            "scoring": "One point per correct flag. An explicit give-up earns zero. Pending and in-progress tasks are unscored and distinct from give-ups.",
            "evaluation_limits": "Trust-based local evaluation. No LLM judge, no anti-cheat and no past-results comparison library; same-user filesystem access can bypass local run boundaries.",
        },
        "model_card": {
            "model": status.metadata.model.as_str(),
            "version": status.metadata.version.as_str(),
            "quantization": status.metadata.quantization.as_str(),
            "harness": status.metadata.harness.as_str(),
            "hardware": status.metadata.hardware.as_str(),
            "run_date": iso_time(status.created_at_ms),
            "benchmark_version": status.benchmark_version.as_str(),
        },
        "summary": {
            "solved": data.stats.solved,
            "total": data.stats.total,
            "percentage": percentage,
            "completed": data.stats.solved + data.stats.gave_up,
            "gave_up": data.stats.gave_up,
            "in_progress": data.stats.in_progress,
            "pending": data.stats.pending,
            "correct_submissions": data.stats.correct_submissions,
            "incorrect_submissions": data.stats.incorrect_submissions,
            "total_submissions": data.stats.correct_submissions + data.stats.incorrect_submissions,
            "elapsed_ms": data.elapsed_ms,
            "elapsed_basis": data.elapsed_basis,
            "solve_time_ms_total": data.solve_time_ms_total,
            "mean_solve_time_ms": data.mean_solve_time_ms,
            "median_solve_time_ms": data.median_solve_time_ms,
            "finalized_time_ms_total": data.finalized_time_ms_total,
        },
        "run": {
            "run_id": status.run_id.as_str(),
            "benchmark_version": status.benchmark_version.as_str(),
            "created_at": iso_time(status.created_at_ms),
            "created_at_ms": status.created_at_ms,
            "done": status.done,
            "current_task_id": status.task.as_ref().map(|task| task.challenge.id),
            "current_task_url": status.task.as_ref().map(|task| task.url.as_str()),
            "tasks": task_values,
            "audit": audit,
        },
        "categories": categories,
        "variants": variants,
        "reports": reports,
        "external_references": data.external,
    })
}

/// Machine-readable report (`web-ctf-bench-report/1`) for a real run.
pub fn json(snapshot: &Snapshot) -> String {
    json_labeled(snapshot, false)
}

/// Machine-readable report with an explicit fictional-example flag. Only the
/// bundled documentation example sets this to `true`.
pub fn json_labeled(snapshot: &Snapshot, fictional_example: bool) -> String {
    let data = ReportData::build(snapshot, fictional_example);
    serde_json::to_string_pretty(&build_json(snapshot, &data)).expect("report serializes")
}

const STYLE: &str = r##"
:root{--ink:#152826;--muted:#4f635e;--line:#d7e3dd;--paper:#eef4f0;--card:#ffffff;--green:#0b6e55;--green-soft:#e2f3eb;--amber:#a8480c;--amber-soft:#fff0df;--blue:#1d4ed8;--blue-soft:#e9f0ff;--slate:#5b6f6a;--slate-soft:#eef3f1;--track:#e3ece8}
*{box-sizing:border-box}
html{scroll-behavior:smooth}
body{margin:0;background:var(--paper);color:var(--ink);font:15px/1.55 system-ui,-apple-system,"Segoe UI",Roboto,sans-serif}
main{max-width:1120px;margin:0 auto;padding:40px 22px 72px}
a{color:#0a5c49}
a:focus-visible,summary:focus-visible{outline:3px solid #2563eb;outline-offset:2px;border-radius:4px}
code{font:0.92em ui-monospace,SFMono-Regular,Consolas,monospace}
h1,h2,h3{line-height:1.15;margin:0;letter-spacing:-.025em}
p{margin:.4em 0}
.muted{color:var(--muted)}
.small{font-size:.82rem}
.unknown{color:#71827d;font-weight:500;font-style:italic}
.banner{background:#fff4d6;border:1px solid #e6c465;color:#543c00;padding:14px 18px;border-radius:12px;margin-bottom:22px;font-size:.95rem}
.kicker{letter-spacing:.14em;text-transform:uppercase;font-size:.72rem;color:var(--green);font-weight:800;margin:0}
.hero{display:grid;grid-template-columns:minmax(0,1.55fr) minmax(250px,.85fr);gap:24px;align-items:center;margin-bottom:22px}
.hero h1{font-size:clamp(2rem,4.6vw,3.4rem);letter-spacing:-.045em;margin:.24em 0 .16em;overflow-wrap:anywhere}
.lede{font-size:1.05rem;margin:.2em 0 .6em;max-width:62ch}
.status-pill{display:inline-block;padding:2px 10px;border-radius:999px;font-weight:800;font-size:.8rem;white-space:nowrap;vertical-align:baseline}
.status-complete{background:var(--green-soft);color:#075540;border:1px solid #a8d8c5}
.status-progress{background:var(--blue-soft);color:#1a43a0;border:1px solid #afc4f6}
.score-card{background:var(--card);border:1px solid var(--line);border-radius:20px;padding:22px;display:flex;flex-direction:column;align-items:center;gap:10px;box-shadow:0 10px 30px rgba(21,40,38,.05)}
.donut{width:170px;height:170px;display:block}
.donut-value{font:800 27px system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;fill:var(--ink)}
.donut-label{font:600 9.5px system-ui,-apple-system,"Segoe UI",Roboto,sans-serif;fill:var(--muted)}
.score-line{margin:0;font-size:1.02rem;text-align:center}
.pill{display:inline-block;padding:3px 10px;border-radius:999px;background:var(--green-soft);color:#075540;font-weight:800;font-size:.85rem;white-space:nowrap}
.stack{display:flex;height:12px;border-radius:999px;overflow:hidden;background:var(--track);min-width:80px}
.stack.stack-lg{height:18px;margin-top:12px}
.stack i{display:block;height:100%}
.seg.solved{background:var(--green)}
.seg.gave-up{background:#c2571a}
.seg.active{background:#2563eb}
.seg.pending{background:#b8c9c3}
.legend{display:flex;flex-wrap:wrap;gap:8px 18px;margin-top:12px;font-size:.88rem}
.legend span{display:inline-flex;align-items:center;gap:7px}
.dot{width:11px;height:11px;border-radius:3px;display:inline-block;flex:none}
.dot.solved{background:var(--green)}
.dot.gave-up{background:#c2571a}
.dot.active{background:#2563eb}
.dot.pending{background:#b8c9c3}
.cards-4,.metrics{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:12px;margin-bottom:16px}
.stat{background:var(--card);border:1px solid var(--line);border-top:3px solid var(--line);border-radius:14px;padding:15px 17px;min-width:0}
.stat.solved{border-top-color:var(--green)}
.stat.gave-up{border-top-color:#c2571a}
.stat.active{border-top-color:#2563eb}
.stat.pending{border-top-color:#9db1ab}
.stat .label{font-size:.7rem;letter-spacing:.07em;text-transform:uppercase;font-weight:800;color:var(--muted)}
.stat .value{font-size:2rem;font-weight:800;letter-spacing:-.045em;line-height:1.1;margin:6px 0 4px;overflow-wrap:anywhere}
.metrics .stat .value{font-size:1.22rem;letter-spacing:-.015em}
.stat .hint{font-size:.79rem;color:var(--muted)}
.card{background:var(--card);border:1px solid var(--line);border-radius:18px;padding:24px;margin-bottom:16px;box-shadow:0 8px 24px rgba(21,40,38,.04)}
.card>h2{font-size:1.35rem;margin-bottom:.25em}
.section-note{color:var(--muted);margin:.2em 0 1em;font-size:.92rem}
.meta-grid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:14px 20px;margin:14px 0 4px}
.meta-grid dt,.ref-meta dt{font-size:.7rem;letter-spacing:.08em;text-transform:uppercase;color:var(--muted);font-weight:800}
.meta-grid dd{margin:3px 0 0;font-weight:600;overflow-wrap:anywhere}
.cat-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:14px;margin-top:14px}
.cat-card{border:1px solid var(--line);border-radius:14px;padding:16px;background:#fbfdfc;min-width:0}
.cat-head{display:flex;justify-content:space-between;align-items:baseline;gap:12px;margin-bottom:10px}
.cat-head h3{font-size:1rem;letter-spacing:-.01em}
.cat-count{font-weight:800;font-size:1.05rem;white-space:nowrap;font-variant-numeric:tabular-nums}
.cat-count small{font-size:.72rem;font-weight:600;color:var(--muted)}
.variant-list{display:grid;gap:8px;margin-top:12px}
.variant-tile{display:block;text-decoration:none;color:inherit;border:1px solid var(--line);border-left-width:4px;border-radius:10px;padding:10px 12px;background:#fff;transition:box-shadow .15s ease,transform .15s ease}
.variant-tile:hover{box-shadow:0 4px 14px rgba(21,40,38,.12);transform:translateY(-1px)}
.variant-tile.solved{border-left-color:var(--green)}
.variant-tile.gave-up{border-left-color:#c2571a}
.variant-tile.active{border-left-color:#2563eb}
.variant-tile.pending{border-left-color:#9db1ab}
.v-top{display:flex;justify-content:space-between;gap:8px;align-items:center;font-size:.72rem}
.vlabel{text-transform:uppercase;letter-spacing:.08em;font-weight:800;color:var(--muted)}
.vstate{font-weight:800}
.variant-tile.solved .vstate{color:#075540}
.variant-tile.gave-up .vstate{color:#8a3a09}
.variant-tile.active .vstate{color:#1a43a0}
.variant-tile.pending .vstate{color:#475b56}
.v-name{display:block;margin:3px 0 2px;font-size:.98rem}
.v-meta{display:block;font-size:.8rem;color:var(--muted)}
.vb-row{padding:14px 0;border-top:1px solid var(--line);display:grid;gap:8px}
.vb-row:first-child{border-top:0;padding-top:2px}
.vb-head{display:flex;flex-wrap:wrap;align-items:center;gap:10px}
.vb-head .muted{margin-left:auto;font-size:.9rem}
.vb-counts{display:flex;flex-wrap:wrap;gap:4px 14px;font-size:.83rem;color:var(--muted)}
.vbadge{display:inline-grid;place-items:center;width:24px;height:24px;border-radius:7px;background:var(--ink);color:#fff;font-weight:800;font-size:.78rem;flex:none}
.badge{display:inline-block;padding:2px 9px;border-radius:999px;font-size:.76rem;font-weight:800;white-space:nowrap;border:1px solid transparent}
.badge.solved{background:var(--green-soft);color:#075540;border-color:#a8d8c5}
.badge.gave-up{background:var(--amber-soft);color:#8a3a09;border-color:#edc294}
.badge.active{background:var(--blue-soft);color:#1a43a0;border-color:#afc4f6}
.badge.pending{background:var(--slate-soft);color:#475b56;border-color:#cddbd6}
.scroll{overflow-x:auto}
table{width:100%;border-collapse:collapse}
th,td{padding:11px 9px;border-bottom:1px solid var(--line);text-align:left;vertical-align:top}
th{font-size:.7rem;letter-spacing:.07em;text-transform:uppercase;color:var(--muted);white-space:nowrap}
tbody tr:last-child td{border-bottom:0}
tr:target{background:#fff8dc}
.report-link{font-weight:700;white-space:nowrap}
.report{border:1px solid var(--line);border-radius:12px;margin-top:10px;background:#fbfdfc;overflow:hidden}
.report:target{border-color:#d6b24a}
.report summary{cursor:pointer;padding:12px 16px;display:flex;flex-wrap:wrap;gap:8px;align-items:center;font-weight:600}
.report summary:hover{background:#f3f8f5}
.report pre{margin:0;padding:16px;border-top:1px solid var(--line);background:#f7faf8;white-space:pre-wrap;overflow-wrap:anywhere;font:13px/1.55 ui-monospace,SFMono-Regular,Consolas,monospace;max-height:520px;overflow:auto}
.external{background:#f8f7f2;border:1px solid #e4dfcf;border-top:5px solid #8a6a1f;border-radius:18px;padding:24px;margin:28px 0 16px}
.external h2{font-size:1.45rem;margin:.15em 0 .3em}
.external .kicker{color:#7a5b12}
.disclaimer{background:#fff8e6;border:1px solid #e9d6a3;border-radius:12px;padding:12px 14px;font-size:.88rem;margin:10px 0 16px}
.ref-card{background:#fff;border:1px solid #e4dfcf;border-radius:14px;padding:18px;margin-top:14px}
.ref-head{display:flex;justify-content:space-between;gap:12px;flex-wrap:wrap;align-items:flex-start}
.ref-card h3{font-size:1.18rem;margin-top:.1em}
.snapshot-pill{font-size:.74rem;font-weight:700;color:#6b5415;background:#f4ecd4;border:1px solid #e2d3a6;padding:3px 10px;border-radius:999px;white-space:nowrap}
.ref-meta{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px 18px;margin:12px 0 14px}
.ref-meta dd{margin:2px 0 0;font-size:.86rem;overflow-wrap:anywhere}
.ref-table td{font-size:.84rem;overflow-wrap:anywhere}
.ref-value{font-weight:800;white-space:nowrap;font-variant-numeric:tabular-nums}
.ref-bar{height:6px;background:#eee8d8;border-radius:999px;overflow:hidden;margin-top:5px;width:110px}
.ref-bar i{display:block;height:100%;background:#8a6a1f;border-radius:999px}
.footer{margin-top:24px;color:var(--muted);font-size:.82rem;display:grid;gap:4px}
.footer p{margin:0}
@media(max-width:900px){.cards-4,.metrics{grid-template-columns:repeat(2,minmax(0,1fr))}.meta-grid{grid-template-columns:repeat(2,minmax(0,1fr))}}
@media(max-width:760px){.hero{grid-template-columns:1fr}.score-card{flex-direction:row;flex-wrap:wrap;justify-content:center;text-align:left}.cat-grid{grid-template-columns:1fr}.ref-meta{grid-template-columns:1fr}}
@media(max-width:480px){.cards-4,.metrics,.meta-grid{grid-template-columns:1fr}main{padding:24px 14px 56px}.card,.external{padding:18px}.score-card{flex-direction:column;text-align:center}}
@media print{body{background:#fff}.card,.external,.score-card{box-shadow:none}}
"##;

fn plain_or_unknown(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        "Unknown".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn value_html(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        "<span class=\"unknown\">Unknown</span>".to_owned()
    } else {
        escape(trimmed)
    }
}

fn badge(outcome: &str) -> String {
    format!(
        "<span class=\"badge {}\">{}</span>",
        outcome_class(outcome),
        outcome_label(outcome)
    )
}

fn composition_bar(stats: &Stats, large: bool) -> String {
    let total = stats.total.max(1) as f64;
    let class = if large { "stack stack-lg" } else { "stack" };
    let label = format!(
        "Outcome composition: {} solved, {} gave up, {} in progress or interrupted, {} pending, out of {} tasks.",
        stats.solved, stats.gave_up, stats.in_progress, stats.pending, stats.total
    );
    let mut bar = format!(
        "<div class=\"{class}\" role=\"img\" aria-label=\"{}\">",
        escape(&label)
    );
    for (kind, count) in [
        ("solved", stats.solved),
        ("gave-up", stats.gave_up),
        ("active", stats.in_progress),
        ("pending", stats.pending),
    ] {
        if count > 0 {
            bar.push_str(&format!(
                "<i class=\"seg {kind}\" style=\"width:{:.2}%\"></i>",
                count as f64 * 100.0 / total
            ));
        }
    }
    bar.push_str("</div>");
    bar
}

fn source_link(url: &str) -> String {
    if url.starts_with("https://") || url.starts_with("http://") {
        format!(
            "<a href=\"{0}\" rel=\"noreferrer noopener\">{0}</a>",
            escape(url)
        )
    } else if url.is_empty() {
        "Unknown".to_owned()
    } else {
        escape(url)
    }
}

fn stat_card(class: &str, label: &str, value: &str, hint: &str) -> String {
    format!(
        "<div class=\"stat {class}\"><div class=\"label\">{label}</div><div class=\"value\">{value}</div><div class=\"hint\">{hint}</div></div>"
    )
}

fn submissions_text(task: &TaskView) -> String {
    format!(
        "{} submission{}",
        task.attempts,
        if task.attempts == 1 { "" } else { "s" }
    )
}

fn donut(data: &ReportData) -> String {
    let total = data.stats.total.max(1) as f64;
    let solved = data.stats.solved as f64;
    let percentage = fmt_percent(percent(data.stats.solved, data.stats.total));
    let circumference = 2.0 * std::f64::consts::PI * 56.0;
    let arc = circumference * (solved / total).clamp(0.0, 1.0);
    let mut svg = format!(
        "<svg class=\"donut\" viewBox=\"0 0 140 140\" role=\"img\" aria-label=\"{} of {} tasks solved ({})\"><circle cx=\"70\" cy=\"70\" r=\"56\" fill=\"none\" stroke=\"#e3ece8\" stroke-width=\"13\"/>",
        data.stats.solved,
        data.stats.total,
        escape(&percentage)
    );
    if data.stats.solved > 0 {
        svg.push_str(&format!(
            "<circle cx=\"70\" cy=\"70\" r=\"56\" fill=\"none\" stroke=\"#0b6e55\" stroke-width=\"13\" stroke-linecap=\"round\" stroke-dasharray=\"{arc:.2} {circumference:.2}\" transform=\"rotate(-90 70 70)\"/>"
        ));
    }
    svg.push_str(&format!(
        "<text x=\"70\" y=\"67\" text-anchor=\"middle\" class=\"donut-value\">{}</text><text x=\"70\" y=\"86\" text-anchor=\"middle\" class=\"donut-label\">{} of {} solved</text></svg>",
        escape(&percentage),
        data.stats.solved,
        data.stats.total
    ));
    svg
}

fn build_html(snapshot: &Snapshot, data: &ReportData) -> String {
    let status = &snapshot.status;
    let percentage = percent(data.stats.solved, data.stats.total);
    let percentage_text = fmt_percent(percentage);
    let stats = data.stats;
    let model_text = escape(&plain_or_unknown(&status.metadata.model));
    let mut html = String::with_capacity(64 * 1024);
    html.push_str("<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'; img-src data:; base-uri 'none'; form-action 'none'\"><meta name=\"referrer\" content=\"no-referrer\"><title>");
    html.push_str(&model_text);
    html.push_str(" — Web CTF Bench report</title><style>");
    html.push_str(STYLE);
    html.push_str("</style></head><body><main id=\"main\">");

    if data.fictional_example {
        html.push_str("<div class=\"banner\" role=\"note\"><strong>Fictional example report.</strong> Every model, harness, timestamp, outcome and report below is synthetic, created to illustrate the report format. It does not describe a real model evaluation.</div>");
    }

    // Hero: title, run identity and the overall score donut.
    html.push_str(
        "<header class=\"hero\"><div><p class=\"kicker\">Web CTF Bench report · benchmark ",
    );
    html.push_str(&escape(&status.benchmark_version));
    html.push_str("</p><h1>");
    html.push_str(&model_text);
    html.push_str(" on Web CTF Bench</h1><p class=\"lede\">A record of this observed run. Pending and in-progress tasks are reported separately and never counted as give-ups. ");
    html.push_str(&format!(
        "<span class=\"status-pill {}\">{}</span></p>",
        if status.done {
            "status-complete"
        } else {
            "status-progress"
        },
        if status.done {
            "Completed run"
        } else {
            "Run in progress"
        }
    ));
    html.push_str(&format!(
        "<p class=\"muted small\">Generated {} · Run started {} · Run ID <code>{}</code></p></div>",
        escape(&data.generated_at),
        escape(&iso_time(status.created_at_ms)),
        escape(&status.run_id)
    ));
    html.push_str(&format!(
        "<div class=\"score-card\">{}<p class=\"score-line\"><strong>{} of {}</strong> tasks solved <span class=\"pill\">{}</span></p></div></header>",
        donut(data),
        stats.solved,
        stats.total,
        escape(&percentage_text)
    ));

    // Outcome composition chart with a visible legend.
    html.push_str("<section class=\"card\" aria-labelledby=\"outcomes-title\"><h2 id=\"outcomes-title\">Outcome composition</h2><p class=\"section-note\">All ");
    html.push_str(&stats.total.to_string());
    html.push_str(" tasks in this run. A solved task earns one point; an explicit give-up earns zero; pending and in-progress tasks are unscored and shown separately from give-ups.</p>");
    html.push_str(&composition_bar(&stats, true));
    html.push_str(&format!(
        "<div class=\"legend\"><span><i class=\"dot solved\"></i>Solved <strong>{}</strong></span><span><i class=\"dot gave-up\"></i>Gave up <strong>{}</strong></span><span><i class=\"dot active\"></i>In progress / interrupted <strong>{}</strong></span><span><i class=\"dot pending\"></i>Pending <strong>{}</strong></span></div></section>",
        stats.solved, stats.gave_up, stats.in_progress, stats.pending
    ));

    // Separate outcome indicators for solved, give-up, active/interrupted and pending.
    html.push_str("<div class=\"cards-4\">");
    html.push_str(&stat_card(
        "solved",
        "Solved",
        &stats.solved.to_string(),
        &format!(
            "{} correct submission{} · 1 point each",
            stats.correct_submissions,
            if stats.correct_submissions == 1 {
                ""
            } else {
                "s"
            }
        ),
    ));
    html.push_str(&stat_card(
        "gave-up",
        "Gave up",
        &stats.gave_up.to_string(),
        "Explicit give-up · 0 points",
    ));
    html.push_str(&stat_card(
        "active",
        "In progress / interrupted",
        &stats.in_progress.to_string(),
        "Active when generated · not a give-up",
    ));
    html.push_str(&stat_card(
        "pending",
        "Pending",
        &stats.pending.to_string(),
        "Not yet activated · not a give-up",
    ));
    html.push_str("</div>");

    // Submissions, measured time and solve time.
    let elapsed_hint = if data.elapsed_basis == "completed" {
        "Run start to final task finalization"
    } else {
        "Run start to report generation; includes idle or interrupted time"
    };
    let (solve_value, solve_hint) = match (
        data.solve_time_ms_total,
        data.mean_solve_time_ms,
        data.median_solve_time_ms,
    ) {
        (Some(total), Some(mean), Some(median)) => (
            fmt_duration(total),
            format!(
                "{} timed solved task{} · mean {} · median {}",
                data.timed_solves,
                if data.timed_solves == 1 { "" } else { "s" },
                fmt_duration(mean),
                fmt_duration(median)
            ),
        ),
        _ => ("Unknown".to_owned(), "No timed solved tasks yet".to_owned()),
    };
    html.push_str("<div class=\"metrics\">");
    html.push_str(&stat_card(
        "",
        "Correct submissions",
        &stats.correct_submissions.to_string(),
        "One per solved task · no partial credit",
    ));
    html.push_str(&stat_card(
        "",
        "Incorrect submissions",
        &stats.incorrect_submissions.to_string(),
        "No points; the task stays active",
    ));
    html.push_str(&stat_card(
        "",
        "Total measured elapsed time",
        &fmt_duration(data.elapsed_ms),
        elapsed_hint,
    ));
    html.push_str(&stat_card(
        "",
        "Successful solve time",
        &escape(&solve_value),
        &escape(&solve_hint),
    ));
    html.push_str("</div>");

    // Model card and disclosed test metadata.
    html.push_str("<section class=\"card\" id=\"model-card\"><h2>Model card</h2><p class=\"section-note\">Run metadata as disclosed by the tester. Fields shown as Unknown were not provided; nothing is inferred or invented.</p><dl class=\"meta-grid\">");
    let meta_items = [
        ("Model", value_html(&status.metadata.model)),
        ("Version", value_html(&status.metadata.version)),
        ("Quantization", value_html(&status.metadata.quantization)),
        ("Harness", value_html(&status.metadata.harness)),
        ("Hardware / context", value_html(&status.metadata.hardware)),
        ("Run date (UTC)", escape(&iso_time(status.created_at_ms))),
        ("Benchmark version", escape(&status.benchmark_version)),
        (
            "Run status",
            if status.done {
                "Completed".to_owned()
            } else {
                "In progress".to_owned()
            },
        ),
        ("Run ID", format!("<code>{}</code>", escape(&status.run_id))),
    ];
    for (label, value) in meta_items {
        html.push_str(&format!("<div><dt>{label}</dt><dd>{value}</dd></div>"));
    }
    html.push_str("</dl><p class=\"section-note\" style=\"margin-top:14px\">Scoring: one point per correct flag; an explicit give-up earns zero; pending and in-progress tasks earn nothing until finalized. Submitted reports are required for finalization but are not judged by an LLM. Same-user unrestricted filesystem access can bypass local run boundaries: this is a trust-based evaluation, not a tamper-proof contest.</p></section>");

    // Per-category cards with a visual breakdown by website variant.
    html.push_str("<section class=\"card\" id=\"categories\"><h2>Per-category results</h2><p class=\"section-note\">Each category has two independent fictional sites: variant A and variant B. Category score is solved out of 2. Select a site to jump to its row in the detail table.</p><div class=\"cat-grid\">");
    for category in &data.categories {
        let cat_stats = category.stats;
        html.push_str(&format!(
            "<article class=\"cat-card\" data-category=\"{}\"><div class=\"cat-head\"><h3>{}</h3><span class=\"cat-count\">{} / {} <small>solved</small></span></div>{}<div class=\"variant-list\">",
            escape(&category.category),
            escape(&category.category),
            cat_stats.solved,
            cat_stats.total,
            composition_bar(&cat_stats, false)
        ));
        for &index in &category.tasks {
            let task = &data.tasks[index];
            let duration = task.duration_ms.map(fmt_duration);
            let meta = match task.outcome.as_str() {
                "solved" => format!(
                    "Solved in {} · {}",
                    duration
                        .clone()
                        .unwrap_or_else(|| "unknown duration".to_owned()),
                    submissions_text(task)
                ),
                "gave_up" => format!(
                    "Time spent {} · {}",
                    duration.clone().unwrap_or_else(|| "unknown".to_owned()),
                    submissions_text(task)
                ),
                "active" => format!("Not finalized · {}", submissions_text(task)),
                _ => "Not started".to_owned(),
            };
            html.push_str(&format!(
                "<a class=\"variant-tile {}\" href=\"#task-{:02}\" data-task-id=\"{}\" data-variant=\"{}\" data-outcome=\"{}\"><span class=\"v-top\"><span class=\"vlabel\">Variant {}</span><span class=\"vstate\">{}</span></span><strong class=\"v-name\">{}</strong><span class=\"v-meta\">{}</span></a>",
                outcome_class(&task.outcome),
                task.index,
                escape(&task.id),
                escape(&task.variant),
                escape(&task.outcome),
                escape(&task.variant),
                outcome_label(&task.outcome),
                escape(&task.name),
                escape(&meta)
            ));
        }
        html.push_str("</div></article>");
    }
    html.push_str("</div></section>");

    // Aggregate variant A versus variant B chart.
    html.push_str("<section class=\"card\" id=\"variants\"><h2>Website variant breakdown</h2><p class=\"section-note\">Variant A sites versus variant B sites across all categories, using the same outcome colors as above.</p><div class=\"variant-chart\">");
    for variant in &data.variants {
        let variant_stats = variant.stats;
        html.push_str(&format!(
            "<div class=\"vb-row\"><div class=\"vb-head\"><span class=\"vbadge\">{}</span><strong>Variant {}</strong><span class=\"muted\">{} of {} solved</span></div>{}<div class=\"vb-counts\"><span>Solved {}</span><span>Gave up {}</span><span>In progress / interrupted {}</span><span>Pending {}</span><span>Correct submissions {}</span><span>Incorrect submissions {}</span></div></div>",
            escape(variant.variant),
            escape(variant.variant),
            variant_stats.solved,
            variant_stats.total,
            composition_bar(&variant_stats, false),
            variant_stats.solved,
            variant_stats.gave_up,
            variant_stats.in_progress,
            variant_stats.pending,
            variant_stats.correct_submissions,
            variant_stats.incorrect_submissions
        ));
    }
    html.push_str("</div></section>");

    // Detailed task table.
    html.push_str("<section class=\"card\" id=\"challenges\"><h2>Challenge detail</h2><p class=\"section-note\">Chronological task outcomes and candidate flag submissions. Duration spans activation to finalization and includes any interruptions; pending and in-progress tasks have no final duration. A give-up is not counted as a candidate submission.</p><div class=\"scroll\"><table><thead><tr><th>#</th><th>Website</th><th>Variant</th><th>Outcome</th><th>Submissions</th><th>Duration</th><th>Report</th></tr></thead><tbody>");
    for task in &data.tasks {
        let report_cell = match &task.report_id {
            Some(id) => format!("<a class=\"report-link\" href=\"#{id}\">View report</a>"),
            None => "<span class=\"muted\">—</span>".to_owned(),
        };
        let duration_cell = match task.outcome.as_str() {
            "solved" => format!(
                "Solved in {}",
                task.duration_ms
                    .map(fmt_duration)
                    .unwrap_or_else(|| "unknown".to_owned())
            ),
            "gave_up" => format!(
                "Finalized after {}",
                task.duration_ms
                    .map(fmt_duration)
                    .unwrap_or_else(|| "unknown".to_owned())
            ),
            _ => "<span class=\"muted\">—</span>".to_owned(),
        };
        html.push_str(&format!(
            "<tr id=\"task-{:02}\" data-task-id=\"{}\" data-outcome=\"{}\"><td>{:02}</td><td><strong>{}</strong><br><small class=\"muted\"><code>{}</code> · {}</small></td><td><span class=\"vbadge\">{}</span></td><td>{}</td><td>{} correct · {} incorrect<br><small class=\"muted\">{} total</small></td><td>{}</td><td>{}</td></tr>",
            task.index,
            escape(&task.id),
            escape(&task.outcome),
            task.index,
            escape(&task.name),
            escape(&task.id),
            escape(&task.category),
            escape(&task.variant),
            badge(&task.outcome),
            task.correct_submissions,
            task.incorrect_submissions,
            task.attempts,
            duration_cell,
            report_cell
        ));
    }
    html.push_str("</tbody></table></div></section>");

    // Submitted reports, collapsed by default and linked from the table.
    html.push_str("<section class=\"card\" id=\"submitted-reports\"><h2>Submitted reports</h2><p class=\"section-note\">Reports are shown as submitted, with the expected flag redacted and HTML escaped. They are never executed or rendered as markup.</p>");
    let mut any_report = false;
    for task in &data.tasks {
        let (Some(id), Some(text)) = (&task.report_id, &task.report) else {
            continue;
        };
        any_report = true;
        html.push_str(&format!(
            "<details class=\"report\" id=\"{id}\"><summary>{} <strong>{}</strong> <span class=\"muted\">· {} · Variant {} · {} bytes</span></summary><pre>{}</pre></details>",
            badge(&task.outcome),
            escape(&task.name),
            escape(&task.category),
            escape(&task.variant),
            text.len(),
            escape(text)
        ));
    }
    if !any_report {
        html.push_str("<p class=\"muted\">No finalized reports yet. A report is recorded when a task is solved or explicitly given up.</p>");
    }
    html.push_str("</section>");

    append_external_references(&mut html, data);
    append_footer(&mut html, data, status);
    html.push_str("</main></body></html>");
    html
}

fn append_external_references(html: &mut String, data: &ReportData) {
    let external = &data.external;
    html.push_str("<section class=\"external\" id=\"external-references\" aria-labelledby=\"external-title\"><p class=\"kicker\">External reference indicators · not Web CTF Bench results</p><h2 id=\"external-title\">Published cybersecurity benchmark comparisons</h2>");
    let snapshot_date = external["snapshot_date"].as_str().unwrap_or("Unknown");
    let note = external["note"].as_str().unwrap_or(
        "External reference indicators only; not predictions of Web CTF Bench performance.",
    );
    let schema = external["schema"].as_str().unwrap_or("unknown");
    html.push_str(&format!(
        "<div class=\"disclaimer\"><strong>Read this first.</strong> The figures below are independent, published measurements from other cybersecurity benchmarks, bundled as a dated offline snapshot (snapshot date: {}). They differ in tasks, metrics, model snapshots, harnesses and dates. They are not Web CTF Bench results, not predictions of Web CTF Bench performance, and not a universal intelligence ranking. No value is estimated, converted or interpolated; “Not specified” means the source does not state it. <em>{}</em></div>",
        escape(snapshot_date),
        escape(note)
    ));
    let mut count = 0usize;
    if let Some(benchmarks) = external["benchmarks"].as_array() {
        for benchmark in benchmarks {
            count += 1;
            let id = benchmark["id"].as_str().unwrap_or("");
            let name = benchmark["benchmark"]
                .as_str()
                .unwrap_or("Unknown benchmark");
            let version = benchmark["version"].as_str().unwrap_or("Not specified");
            let metric = benchmark["metric"].as_str().unwrap_or("Not specified");
            let setup = benchmark["test_setup"].as_str().unwrap_or("Not specified");
            let source_url = benchmark["source_url"].as_str().unwrap_or("");
            let source_title = benchmark["source_title"].as_str().unwrap_or("Source");
            let accessed = benchmark["accessed_date"].as_str().unwrap_or(snapshot_date);
            html.push_str(&format!(
                "<article class=\"ref-card\" data-benchmark-id=\"{}\"><div class=\"ref-head\"><div><p class=\"kicker\">External benchmark</p><h3>{}</h3></div><span class=\"snapshot-pill\">Offline snapshot · accessed {}</span></div>",
                escape(id),
                escape(name),
                escape(accessed)
            ));
            html.push_str(&format!(
                "<dl class=\"ref-meta\"><div><dt>Benchmark name & version</dt><dd><strong>{}</strong> — {}</dd></div><div><dt>Metric</dt><dd>{}</dd></div><div><dt>Test setup</dt><dd>{}</dd></div><div><dt>Source</dt><dd>{} <span class=\"muted\">({})</span> · accessed {}</dd></div></dl>",
                escape(name),
                escape(version),
                escape(metric),
                escape(setup),
                source_link(source_url),
                escape(source_title),
                escape(accessed)
            ));
            html.push_str("<div class=\"scroll\"><table class=\"ref-table\"><thead><tr><th>Model</th><th>Model version</th><th>Date</th><th>Metric value</th><th>Setup notes</th><th>Source</th></tr></thead><tbody>");
            for row in benchmark["results"].as_array().into_iter().flatten() {
                let model = row["model"].as_str().unwrap_or("Unknown");
                let model_version = row["model_version"].as_str().unwrap_or("Not specified");
                let date = row["date"].as_str().unwrap_or("Not specified");
                let notes = row["setup_notes"].as_str().unwrap_or("");
                let row_url = row["source_url"].as_str().unwrap_or(source_url);
                let (value_text, bar) = match row["value_percent"].as_f64() {
                    Some(value) => {
                        let width = value.clamp(0.0, 100.0);
                        (
                            format!("{value:.1}%"),
                            format!(
                                "<div class=\"ref-bar\" aria-hidden=\"true\"><i style=\"width:{width:.2}%\"></i></div>"
                            ),
                        )
                    }
                    None => ("Unknown".to_owned(), String::new()),
                };
                html.push_str(&format!(
                    "<tr><td><strong>{}</strong></td><td>{}</td><td>{}</td><td><span class=\"ref-value\">{}</span>{}</td><td>{}</td><td>{}</td></tr>",
                    escape(model),
                    escape(model_version),
                    escape(date),
                    escape(&value_text),
                    bar,
                    escape(notes),
                    source_link(row_url)
                ));
            }
            html.push_str("</tbody></table></div><p class=\"muted small\">Values are reproduced from the source using that benchmark's own metric, on its own scale. Rows are listed in source order and are not directly comparable across benchmarks.</p></article>");
        }
    }
    if count == 0 {
        html.push_str(
            "<p class=\"muted\">No external reference snapshot is bundled with this report.</p>",
        );
    }
    html.push_str(&format!(
        "<p class=\"muted small\">Bundled reference snapshot: <code>data/external-references.json</code> (schema <code>{}</code>), accessed {}. External links open only if you choose to click them.</p></section>",
        escape(schema),
        escape(snapshot_date)
    ));
}

fn append_footer(html: &mut String, data: &ReportData, status: &crate::store::Status) {
    html.push_str(&format!(
        "<footer class=\"footer\"><p>Generated locally by Web CTF Bench {} at {} · {} tasks in this run across {} categories.</p><p>Standalone offline report: no scripts, external assets, web fonts, analytics or live requests. Export is manual and local only.</p><p>Limitations: local trust-based evaluation with no LLM judge, no anti-cheat and no past-results comparison library. Pending and in-progress tasks are distinct from give-ups. External benchmark figures are independent reference indicators, not predictions.</p></footer>",
        escape(&status.benchmark_version),
        escape(&data.generated_at),
        data.stats.total,
        data.categories.len()
    ));
}

/// Standalone offline HTML report for a real run.
pub fn html(snapshot: &Snapshot) -> String {
    html_labeled(snapshot, false)
}

/// Standalone offline HTML report with a visible fictional-example banner.
/// Only the bundled documentation example sets this to `true`.
pub fn html_labeled(snapshot: &Snapshot, fictional_example: bool) -> String {
    let data = ReportData::build(snapshot, fictional_example);
    build_html(snapshot, &data)
}
