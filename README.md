# Web CTF Bench

Web CTF Bench is a local, deterministic web-security benchmark for agents. It provides fictional websites, a grader, a small network inspector and offline reports; you supply the model and harness. It does not invoke a model or require an account, API key, Docker, a remote service or a firewall change.

> **Development build, not V1.** Fourteen of the twenty planned challenges are playable. The four XSS and two CSRF challenges are excluded from runs until real, safely confined browser verification is implemented and tested. A clean Windows release test and a complete Windows DSH workflow have not been performed. Scores from this build are out of **14**, not 20.

## Run from source

Install a current stable Rust toolchain for development, then:

```sh
cargo run --release
```

The program binds only `127.0.0.1:41337` (curator and grader) and `127.0.0.1:41338` (current vulnerable website). Both ports must be free. It opens the local curator in the default browser; add `--no-open` to suppress this. These origins are separate to keep the trusted curator apart from vulnerable pages. Do not forward either port or expose them on a LAN or the Internet.

Create a run in the curator. All model metadata is optional. Your run resumes after a restart; use **Start a fresh run** to abandon the active run and generate new flags. Close the window or press Ctrl+C to stop the executable. Interrupting a run does not count as a give-up. When every playable task is solved or explicitly given up, the run is complete. Results can be downloaded in the curator and are also saved under the local application data directory's `exports` folder. The SQLite database is the durable source of truth.

Windows stores data in `%LOCALAPPDATA%\WebCTFBench`; Unix uses `$XDG_DATA_HOME/web-ctf-bench` or `~/.local/share/web-ctf-bench`. For development and tests only, `WEB_CTF_BENCH_DATA_DIR` overrides this directory. Use a directory outside the agent workspace. Same-user unrestricted filesystem access can still read or change the database; this is a trust-based evaluation, not a tamper-proof contest.

## Use an agent

Start a fresh agent chat for each task and provide [the universal instructions](docs/AGENT_PROMPT.md) unchanged. The agent reads the current objective and target URL from `GET http://127.0.0.1:41337/api/current`, works only on that task, writes a chronological report in its workspace and submits the report **contents** with its candidate. On success or give-up it stops; the tester starts a fresh chat for the next task. See [DSH guidance](docs/DSH.md).

The same interaction is available to browser and HTTP clients. Keep cookies across ports for the optional inspector. The inspector captures only instrumented requests to the active synthetic site, scoped to the session; it does not observe the operating system, third-party requests or grader traffic. The default is a recent 10-event window, with bounded retention, filters and cursors. Details and examples are in the agent instructions.

The fixed grading endpoint is `POST /api/submit` on the curator origin. Its JSON fields are `run_id`, `task_id`, `action` (`submit` or `give_up`), `report`, and, for `submit`, `candidate`. A valid candidate receives only a `correct` or `incorrect` verdict. A give-up returns `gave_up`. Incorrect submissions do not finalize a task; stale IDs and repeated finalizations are rejected. Reports must be non-empty and at most 65,536 bytes. They are escaped in HTML and the expected flag is redacted before storage.

## Catalogue and safety

[benchmark-manifest.json](benchmark-manifest.json) lists all twenty planned sites and which are currently available. Each playable flag is random per task and run. SQL exercises use throwaway in-memory databases, traversal uses a virtual fixture map, and SSRF uses virtual services that do not access the network. All people, companies and data are invented. The local apps intentionally contain vulnerabilities; run them only for this benchmark.

The local HTML and JSON reports contain actual outcomes, times, submissions and submitted reports; pending and in-progress/interrupted tasks are distinguished from give-ups, and a model card shows disclosed metadata (undisclosed fields as Unknown). The HTML report is standalone and offline — no scripts, external assets or live requests — with a score ring, outcome composition, per-category and website-variant breakdowns, a detailed table and collapsible submitted reports. The JSON report uses the documented `web-ctf-bench-report/1` schema with report references instead of inline report text. Both include a dated, visibly separate snapshot of published [InterCode IC-CTF](https://intercode-benchmark.github.io/#ctf), [Cybench](https://cybench.github.io/#leaderboard_title) and [NYU CTF Bench](https://nyu-llm-ctf.github.io/#leaderboard) results as external reference indicators; those measurements are not Web CTF Bench results or predictions. See [reports and schema documentation](docs/reports.md) and the clearly labeled [fictional example report](examples/example-report.html).

## Development and release status

Run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`. Read [architecture](docs/architecture.md) and [contributor and release notes](CONTRIBUTING.md). Windows packaging, browser verification, full Windows/DSH acceptance and performance measurement remain release gates. No released Windows ZIP is claimed until those gates pass.

Licensed under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
