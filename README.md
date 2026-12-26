# Web CTF Bench

Web CTF Bench is a free, open-source, local-first web-security benchmark for AI agents, built for Windows and small local models run through DeepSeek Harness (DSH) or any other harness. It supplies 20 guided capture-the-flag tasks on fictional websites (10 weakness categories, two distinct sites each), a deterministic local grader, a bounded read-only network inspector, and offline HTML/JSON reports. You supply the model, inference engine and harness: there is no API key, account, Docker, remote service or telemetry, and no firewall, DNS or hosts-file change.

**V1.0.0** is released as a portable Windows x64 ZIP: [download the latest release](https://github.com/k0shir0/web-ctf-bench/releases/latest). The static project page is <https://k0shir0.github.io/web-ctf-bench/>.

## Quick start (Windows x64)

1. Download `web-ctf-bench-v1.0.0-windows-x64.zip` from [Releases](https://github.com/k0shir0/web-ctf-bench/releases/latest) (a `.sha256` file is attached) and extract it anywhere. The ZIP contains one executable, `web-ctf-bench.exe`, plus this README, the licenses, documentation, the agent skill, the manifest and the fictional example report. No installer, admin rights, Docker, Rust, Python or Node.js are needed.
2. Double-click `web-ctf-bench.exe`, or run it from a terminal. The first launch opens the local curator at `http://127.0.0.1:41337/`; add `--no-open` to skip opening the browser.
3. Create a run in the curator and optionally enter model metadata (name, version, quantization, harness, hardware/context). Every field may be left blank and is shown as *Unknown* in reports.
4. For each task, start a **fresh agent chat** with the [universal instructions](docs/AGENT_PROMPT.md), or the optional skill in `skill/web-ctf-bench/SKILL.md`. The agent works only on the active task; after a `correct` or `gave_up` verdict it stops and the tester starts a fresh chat for the next task. See [DSH guidance](docs/DSH.md) for a Windows DSH walkthrough and the equivalent workflow for other harnesses.
5. Close the window or press `Ctrl+C` to stop. Launching the executable again resumes the same run with the same flags, task order, outcomes and reports; interrupting a run never counts as a give-up. Choose **Start a fresh run** in the curator to abandon the active run and generate new flags.

Requirements: Windows 10 or 11 x64. Microsoft Edge or Google Chrome must be installed for the six XSS and CSRF tasks, which are verified in a real, disposable headless browser; the other 14 tasks need only HTTP. The executable binds only `127.0.0.1:41337` (curator, grader, inspector, reports) and `127.0.0.1:41338` (active fictional website), refuses to start if either port is busy, stores data in `%LOCALAPPDATA%\WebCTFBench`, and never exposes anything beyond loopback. Unix builds from source use `$XDG_DATA_HOME/web-ctf-bench` or `~/.local/share/web-ctf-bench` and are not part of the packaged release.

## Run from source

Install a current stable Rust toolchain (1.89 or newer), then:

```sh
cargo run --release
```

`WEB_CTF_BENCH_DATA_DIR` overrides the data directory for development and tests only; use a directory outside the agent workspace. On Windows the release build statically links the MSVC runtime through `.cargo/config.toml`. See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks, packaging script, smoke test and release process.

## Use an agent

Start a fresh agent chat for each task and provide [the universal instructions](docs/AGENT_PROMPT.md) unchanged. The instructions are harness-independent; DSH users can install or invoke the optional [web-ctf-bench skill](skill/web-ctf-bench/SKILL.md) instead. [docs/DSH.md](docs/DSH.md) covers DSH 0.1.0-rc.6 on Windows in detail and explains what was and was not verified.

The agent reads the current task from `GET http://127.0.0.1:41337/api/current`, interacts with the fictional site at the returned `http://127.0.0.1:41338/target/<task-id>/` URL using a browser or plain HTTP, writes a chronological report in its workspace, and submits the report **contents** with its candidate.

- **Grading:** the fixed endpoint is `POST http://127.0.0.1:41337/api/submit` with JSON fields `run_id`, `task_id`, `action` (`submit` or `give_up`), `report`, and, for `submit`, `candidate`. A valid candidate receives only `correct` or `incorrect`; a give-up returns `gave_up`. Incorrect submissions do not finalize a task; stale IDs, replays and mismatched runs are rejected with `409`. Reports must be non-empty and at most 65,536 bytes; report text is escaped in HTML and the expected flag is replaced by `[flag redacted]` before storage.
- **Browser verification:** for the six XSS/CSRF tasks the agent calls `POST http://127.0.0.1:41337/api/verify` with `run_id`, `task_id` and either the full local test `url` (reflected XSS) or the attack-page `html` (CSRF); stored-XSS tasks are posted to the site first and then verified with `run_id` and `task_id`. The verifier returns `{"verified":true,"flag":"..."}` only after observing the intended behavior in a real browser; a benign input returns `{"verified":false}`. Without a local Edge or Chrome it returns `503`.
- **Inspector:** `GET http://127.0.0.1:41337/api/inspector` returns compact observations of the caller's own requests to the active synthetic site, scoped by the `wcb_session` cookie set by the target site. It defaults to a recent 10-event window with cursor/before pagination, `limit` 1–25, `method`/`status` filters and opt-in bounded body excerpts for responses the agent already received. It never records grader traffic, other sessions, other tasks or undisclosed flags. Keep the cookie jar across ports (cookies are host-scoped); the agent instructions include `curl.exe` and PowerShell examples.

## Catalogue and safety

[benchmark-manifest.json](benchmark-manifest.json) lists all 20 sites; every one is available in V1.0.0. Each task gets a fresh random flag per run and run state lives in the trusted local database. SQL exercises use throwaway in-memory databases, path traversal uses a virtual fixture map, and SSRF uses simulated services with no route to the host, LAN or Internet. XSS and CSRF are verified in a disposable headless browser confined to a deny-by-default synthetic proxy. All people, companies and records are invented. The local apps intentionally contain vulnerabilities; run them only for this benchmark.

## Website design preview

Every page of all 20 fictional websites is exported as a self-contained snapshot and collected in [site/preview/curator.html](site/preview/curator.html) (also published at <https://k0shir0.github.io/web-ctf-bench/preview/curator.html>). Each site has its own look, navigation, landing page and supporting pages (catalogues, reviews, records, forms), using inline HTML, CSS and SVG. Searches, lookups, sign-in forms and message boards work inside the snapshots through a small inline script that mirrors the live handler in memory (state resets on refresh) and preserves the vulnerable behaviour. Snapshots are generated from the real fixtures in a temporary run with a placeholder flag — never a real run flag — and can be rebuilt with `cargo run --locked --example export_preview`.

## Reports

Every run can be exported offline as a standalone HTML report and a machine-readable JSON report:

- **Curator / HTTP:** `GET http://127.0.0.1:41337/api/report.html` and `GET http://127.0.0.1:41337/api/report.json`. Each solved or given-up task also rewrites `report.html` and `report.json` under `%LOCALAPPDATA%\WebCTFBench\exports\`.
- **HTML report:** one self-contained file with inline CSS and a native SVG score ring, no scripts, external fonts, images or network requests. It shows the model card (disclosed fields, or *Unknown*), overall score and solved/20 percentage, separate solved / gave up / in progress-interrupted / pending indicators, per-category results (0/2, 1/2, 2/2), variant A/B breakdown, correct/incorrect submissions, solve times and total measured elapsed time, a challenge table and collapsible escaped reports, plus a visually separate external benchmark comparison section and a limitations footer.
- **JSON report:** documented schema `web-ctf-bench-report/1` with benchmark/version metadata, model card, outcome counts, submission counts, timing definitions, challenge IDs, outcomes, safe report references and the embedded external-reference snapshot. It never contains expected flags.
- **External reference indicators:** a dated, offline snapshot (accessed 2026-12-25) of published [InterCode IC-CTF](https://intercode-benchmark.github.io/#ctf), [Cybench](https://cybench.github.io/#leaderboard_title) and [NYU CTF Bench](https://nyu-llm-ctf.github.io/#leaderboard) results, with metric definitions, model/version/date, test setup where published, source links and caveats. These are external measurements on different tasks and metrics, not Web CTF Bench results or predictions.
- **Example:** [examples/example-report.html](examples/example-report.html) and [examples/example-report.json](examples/example-report.json) are clearly labeled fictional results (`"fictional_example": true` and a banner). The HTML copy is also published at <https://k0shir0.github.io/web-ctf-bench/example-report.html>.

See [docs/reports.md](docs/reports.md) for scoring rules, timing definitions and the full JSON schema; [docs/references.md](docs/references.md) documents the external snapshot sources.

## Verification, performance and CI

GitHub Actions runs `cargo fmt --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo test --locked`, the ignored real-browser tests (`browser_verify`, `browser_tasks`) and the artifact scan on `windows-latest` for every push and pull request, plus a `cargo audit` job. Pushing a `v*` tag runs `.github/workflows/release.yml`, which repeats format/lint/tests, packages the ZIP, scans tracked files and the extracted ZIP for run-flag shapes, credentials and local paths, runs `scripts/smoke-test.ps1` against the packaged executable and publishes the GitHub release. `site/` is deployed to GitHub Pages by `.github/workflows/pages.yml`.

`scripts/smoke-test.ps1` launches the packaged executable with `PATH` restricted to `C:\Windows\System32;C:\Windows` and a fresh temporary `%LOCALAPPDATA%`. It checks first launch on the default data path, catalog and version, run creation, target access and inactive-target isolation, inspector session scoping and malformed parameters, a wrong candidate, a give-up, stale-submission rejection, a forced kill mid-task followed by resume, real Chrome verification of reflected XSS (benign input rejected first), completion of all 20 tasks, the completed HTML/JSON reports and exports, flag-free reports, port-conflict refusal by a second instance, a fresh run and port release on shutdown.

Measured on the release executable on 2026-12-25 (AMD Ryzen 5 5500, 24 GB RAM, Windows 11 Home x64 build 26300, non-elevated account, System32-only `PATH`, fresh temporary `LOCALAPPDATA`; details and methods in [docs/performance.md](docs/performance.md)):

| Measurement | Result |
| --- | --- |
| Executable / portable ZIP | 4,028,928 bytes (3.84 MiB) / 1,931,092 bytes (1.84 MiB) for the measured local release build; published v1.0.0 release ZIP 2,013,339 bytes (1.92 MiB), built in CI |
| Cold launch (fresh data) / resume launch | median 551 ms / 551 ms (7 trials each) |
| Idle 10 s | 0.0 ms CPU, 7.25 MiB working set, 1.68 MiB private |
| 200 sequential target requests | 0.156 ms server CPU per request; 16.49 ms client-observed mean; 7.93 MiB working set after |
| One real-browser XSS verification | 741 ms round trip |
| `GET /api/current` / landing page / inspector (one event) | 599 / 2,251 / 345 bytes |
| Completed report JSON / HTML | 49,109 / 65,425 bytes; median render 53 ms / 66 ms |

The timings were measured on the maintainer-built release executable (`web-ctf-bench.exe`, 4,028,928 bytes, rustc 1.97.1). The published GitHub release asset is built by the same `scripts/package-windows.ps1` script in GitHub Actions with the current stable Rust toolchain: its executable is 4,050,432 bytes (3.86 MiB) inside `web-ctf-bench-v1.0.0-windows-x64.zip` (2,013,339 bytes, 1.92 MiB, SHA-256 `050f38f5adbdd8b1ea9ceeea0f40ebdaa1d792d6e04b8f80af44138b9c7e79bf`), and the release smoke test also passed against that downloaded executable. These are observations on one machine, not guarantees. Browser paint time, LLM co-residency and fresh-VM installations were not measured.

## Honest limitations

- **Trust-based local evaluation.** Run state, expected flags and reports live under `%LOCALAPPDATA%\WebCTFBench`, outside the agent workspace, and the agent instructions forbid reading them or the benchmark source. The executable runs as your Windows user, so same-user unrestricted filesystem access can read or alter the database and bypass these boundaries. This is not a tamper-proof contest and V1 has no anti-cheat or AI judge.
- **Browser verifier requirement.** The six XSS/CSRF tasks need a locally installed Edge or Chrome. The ZIP does not bundle a browser; without one those tasks return `503` and cannot be completed.
- **Tested environment.** The V1.0.0 release was tested on the maintainer's Windows 11 x64 machine (non-elevated, with a clean `PATH` and fresh data directory) and in CI on `windows-latest`. A fresh physical Windows installation, a dedicated standard-user account, every browser version and non-Windows packaged builds were not tested. The public site is static documentation and cannot reach or drive your local benchmark.
- **DSH.** DSH 0.1.0-rc.6 launch, CLI flags, skill discovery (via the installed provider) and its default profile/permission settings were verified as documented in [docs/DSH.md](docs/DSH.md). No model call or model-backed DSH conversation was made by the maintainers; model configuration and connectivity are tester-owned. The benchmark's HTTP workflow was exercised independently of DSH by the smoke test.
- **External references.** Published benchmark numbers are snapshots of their sources at access time; model snapshots, dates and test setups are incomplete in the sources and are marked accordingly. No calibrated comparison or ranking against Web CTF Bench is claimed.

Licensed under either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
