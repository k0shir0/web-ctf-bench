# Contributing and release checks

Work on the trusted runner (`src/store.rs`, `src/server.rs`, `src/report.rs`, `src/inspector.rs`, `src/verifier.rs`) and the intentionally vulnerable fixtures (`src/fixture.rs`, `src/fixtures_extra.rs`, `src/browser_fixtures.rs`) separately. Do not introduce real credentials, real customer data, host filesystem traversal, unrestricted outbound requests, external callbacks or non-loopback listeners. A new challenge must include positive, negative, flag-reachability, browser/HTTP and cross-task-isolation tests. Do not activate an XSS or CSRF task without a genuine, safely confined browser verifier and a tested HTTP-facing interface.

## Local checks

Run these before opening a pull request (CI runs the same checks on `windows-latest` plus a `cargo audit` job):

```powershell
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
cargo test --locked --test browser_verify -- --ignored --test-threads=1
cargo test --locked --test browser_tasks -- --ignored --test-threads=1
pwsh ./scripts/scan-artifacts.ps1 -SkipDist
cargo audit
```

The ignored browser tests need an installed Microsoft Edge or Google Chrome and free loopback ports `41337` and `41338`. The release executable finds Edge or Chrome under the standard `Program Files`/`%LOCALAPPDATA%` paths (or a `browser\chrome.exe` beside the executable); it does not bundle a browser.

## Packaging and smoke test

```powershell
pwsh ./scripts/package-windows.ps1
pwsh ./scripts/scan-artifacts.ps1
pwsh ./scripts/smoke-test.ps1 -Exe "dist/web-ctf-bench-v1.1.0-windows-x64/web-ctf-bench.exe"
```

`scripts/package-windows.ps1` runs `cargo build --release --locked` with the statically linked MSVC runtime configured in `.cargo/config.toml`, then writes `dist/web-ctf-bench-v<version>-windows-x64.zip` (one executable plus the README, licenses, docs, skill, manifest and fictional example report it references) and a matching `.sha256` file. `scripts/scan-artifacts.ps1` scans every tracked file and every extracted file in `dist\*.zip` for run-flag shapes, private keys, API/GitHub tokens and the maintainer's local user-profile path. `scripts/smoke-test.ps1` launches the packaged executable with a System32-only `PATH` and a fresh `%LOCALAPPDATA%` and exercises first launch, run creation, target access and isolation, the inspector, a wrong candidate, a give-up, a forced stop and resume, real browser verification, completion, HTML/JSON reports, exports, port-conflict refusal, a fresh run and shutdown.

## Release process

1. Bump the version in `Cargo.toml`, `src/catalog.rs` (`BENCHMARK_VERSION`) and `benchmark-manifest.json`, then run `cargo check` to refresh `Cargo.lock`.
2. Regenerate the bundled fictional example report: `cargo test --test report generate_example_reports -- --ignored --nocapture`, then copy `examples/example-report.html` to `site/example-report.html` for the public site.
3. Run the local checks above and `scripts/smoke-test.ps1` against the release executable. Re-measure the numbers in `docs/performance.md` on the release build and record the actual machine, date and method; do not carry forward stale numbers. Update `docs/release-notes/v<version>.md` if needed.
4. Commit on a release branch, open a pull request, and merge only after CI is green.
5. Tag `v<version>` and push the tag. `.github/workflows/release.yml` re-runs formatting, lint and tests, builds and scans the ZIP, smoke-tests the packaged executable (including the real browser verifier) and publishes a GitHub release with the ZIP and `.sha256`.
6. Download the published ZIP asset, run `scripts/smoke-test.ps1` against the extracted executable, and confirm the static site at `https://k0shir0.github.io/web-ctf-bench/` links to the release and still makes no live-service claims.

## Honest limits to keep documented

- The benchmark is a local trust-based evaluation. Same-user unrestricted filesystem access can read or alter `%LOCALAPPDATA%\WebCTFBench\state.db`; this is not a tamper-proof contest.
- The six XSS/CSRF tasks need a locally installed Edge or Chrome for the verifier. Without one they return a clear `503`; the other 14 tasks need only HTTP.
- Release artifacts are Windows x64. Other platforms can build from source, but no packaged non-Windows release or clean-machine test on another OS is claimed.
- Maintainers have not run a model-backed DeepSeek Harness conversation end to end; DSH app launch and skill discovery are verified separately from the benchmark's own HTTP workflow (see `docs/DSH.md`).
- Browser verification is tested against this machine's Chrome and against `windows-latest` CI runners; a clean physical Windows installation, a dedicated standard-user account and every browser version are not exhaustively tested. State exactly what was tested in release notes.
