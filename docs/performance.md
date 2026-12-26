# Performance measurements

Measured on the V1.0.0 release executable built from this repository (`x86_64-pc-windows-msvc`, `cargo build --release --locked`, LTO, `codegen-units = 1`, `strip = true`, statically linked MSVC runtime via `.cargo/config.toml`). The measurements were produced by `scripts/measure.ps1`; launch and browser-verification figures come from `scripts/smoke-test.ps1`. These are observations from one machine, not guarantees.

## Test machine and conditions

- Date: 2026-12-25 (local time), Windows 11 Home x64, OS build 26300.
- Hardware: AMD Ryzen 5 5500 (6 cores / 12 threads), 24 GB RAM, SSD (Crucial CT2000P310SSD8), integrated desktop.
- Session: ordinary non-elevated user account (`Administrator` role: false); UAC was not invoked. This is the maintainer's development machine, not a fresh VM or clean physical installation. To keep developer tools out of the process environment, the executable was launched with `PATH` set to `C:\Windows\System32;C:\Windows` and with fresh temporary `LOCALAPPDATA` directories, so no prior run data, Rust, Node, Python or other tooling was on `PATH` or in the data directory.
- Client: Windows PowerShell 5.1 `Invoke-WebRequest -UseBasicParsing` over `127.0.0.1`. Client-observed timings include PowerShell/.NET request overhead and are therefore upper bounds for a compiled HTTP client. Server CPU is the executable's `TotalProcessorTime` delta read via `Get-Process`.
- Build toolchain: rustc 1.97.1 (`x86_64-pc-windows-msvc`). No other workload was running on the machine during the measurements.
- Browser verifier: Google Chrome installed under the standard `Program Files` path; the executable discovered it automatically.

## Size

| Item | Measured |
| --- | --- |
| `web-ctf-bench.exe`, locally built release (measured build, rustc 1.97.1) | 4,028,928 bytes (3.84 MiB) |
| Local portable ZIP (`web-ctf-bench-v1.0.0-windows-x64.zip`: executable, README, CONTRIBUTING, licenses, docs, skill, manifest, fictional example report) | 1,931,092 bytes (1.84 MiB) |
| Published GitHub release asset (`web-ctf-bench-v1.0.0-windows-x64.zip`, built by `.github/workflows/release.yml` on `windows-latest` with the current stable Rust toolchain) | 2,013,339 bytes (1.92 MiB); `web-ctf-bench.exe` inside it is 4,050,432 bytes (3.86 MiB); SHA-256 `050f38f5adbdd8b1ea9ceeea0f40ebdaa1d792d6e04b8f80af44138b9c7e79bf` |

All timing, memory and payload figures in this document were measured on the locally built release executable (4,028,928 bytes) on the machine described below. The CI-built executable is 21,504 bytes larger; no separate timing claims are made for it, but the published ZIP was downloaded, its SHA-256 checked against the attached `.sha256` asset, and `scripts/smoke-test.ps1` passed 13/13 checks against the extracted executable.

All web assets are embedded in the executable: the curator page is 10,342 bytes of HTML with inline CSS and small inline JavaScript, and the fixture, verifier, inspector, store and report code is compiled into the binary. No runtime, browser engine or asset folder is bundled; the verifier uses a locally installed Edge or Chrome only when an XSS/CSRF check is requested.

## Launch time

From process start to the first HTTP `200` from `GET /api/catalog` (includes PowerShell process creation and polling every 10 ms):

| Scenario | Trials | Min | Median | Mean | Max |
| --- | ---: | ---: | ---: | ---: | ---: |
| Cold launch, fresh data directory | 7 | 546 ms | 551 ms | 559.6 ms | 615 ms |
| Resume launch, existing run and database | 7 | 542 ms | 551 ms | 553.7 ms | 581 ms |

The same scripted first launch, including creating a run, serving the first target page and rejecting an inactive target, completed in 603 ms in the release smoke test. Browser auto-open is skipped with `--no-open` in all scripted measurements.

## Idle resource use

After one run was created and 3 seconds had passed, the process was sampled over a 10-second window with no client requests:

| Metric | Measured |
| --- | --- |
| CPU time consumed during the 10 s window | 0.0 ms (0.0% of one core) |
| Working set after the window | 7,602,176 bytes (7.25 MiB) |
| Private bytes after the window | 1,761,280 bytes (1.68 MiB) |

There is no background polling loop, timer-driven refresh or long-running worker. No browser process exists until `POST /api/verify` is called, and that browser exits before the verifier returns.

## Active workload

One batch of 200 sequential `GET /target/market-sql/` landing-page requests on an existing inspector session:

| Metric | Measured |
| --- | --- |
| Batch wall time (client-observed) | 3,298 ms |
| Mean client-observed time per request | 16.49 ms (includes PowerShell `Invoke-WebRequest` overhead) |
| Server process CPU time for the batch | 31.2 ms total, 0.156 ms per request |
| Working set after the batch | 8,310,784 bytes (7.93 MiB) |
| Private bytes after the batch | 2,285,568 bytes (2.18 MiB) |

Real browser verification of one reflected-XSS task (launching a disposable headless Chrome profile, serving the synthetic page and observing the proof request) took 741 ms in the release smoke test (`POST /api/verify` round trip, including browser start and shutdown). The smoke test's `POST /api/verify` negative check runs the same browser lifecycle for benign input; a full end-to-end pass of all six browser-verified tasks is covered by `cargo test --test browser_tasks -- --ignored --test-threads=1` (about 39 s for 6 tasks, including negative and replay checks, on this machine in a debug test build).

## Representative response sizes

UTF-8 body bytes on the wire over loopback:

| Response | Bytes |
| --- | ---: |
| `GET /` (curator HTML) | 10,342 |
| `GET /api/catalog` | 5,680 |
| `GET /api/current` (active task) | 599 |
| `GET /target/market-sql/` (fictional store landing page) | 2,251 |
| `GET /api/inspector` (one recorded event) | 345 |
| `GET /api/inspector` (default recent window, 10 events, no excerpts) | 3,042 |
| `GET /api/inspector?limit=10&include_body=true` (10 events with permitted excerpts) | 8,832 |
| `GET /api/report.json` (completed run: 1 solved, 19 gave up, 20 reports) | 49,109 |
| `GET /api/report.html` (same completed run) | 65,425 |

`GET /api/current` never includes reports, flags or other tasks; the larger report payloads are sent only when a report is explicitly requested or exported on finalization.

## Report rendering

On a completed run (1 solved, 19 given up, 20 submitted reports, disclosed model metadata), each endpoint was requested 20 times in sequence on the same process:

| Endpoint | Min | Median | Mean | Max | Body bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| `GET /api/report.json` | 51 ms | 53 ms | 53.0 ms | 56 ms | 49,109 |
| `GET /api/report.html` | 64 ms | 66 ms | 69.1 ms | 89 ms | 65,425 |

These are client-observed round trips from PowerShell 5.1 over loopback, including HTTP overhead; each request renders a fresh snapshot synchronously. The HTML report is one file with inline CSS and one native SVG ring, no scripts, fonts, images or network requests, so opening it from disk needs no subresources. Browser paint time was not instrumented, and no claim is made about it beyond the file size and self-contained structure.

## What was not measured

- Memory or CPU while a local LLM or agent harness is also running on the same machine.
- Startup with browser auto-open enabled (`rundll32`), which depends on the default browser.
- Disk usage of a completed run database beyond the observed exports (about 65 KB HTML and 49 KB JSON for the completed run above).
- Any non-Windows build, clean physical installation or fresh virtual machine. See the limitation list in the release notes and `README.md`.
