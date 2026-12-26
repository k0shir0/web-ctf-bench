# DeepSeek Harness (DSH) on Windows: Web CTF Bench getting started

Web CTF Bench is a local Windows benchmark executable. DeepSeek Harness (DSH) is the separate agent harness you supply and operate. Web CTF Bench does not call a model, install DSH, or require Node.js for its own runtime.

This guide is DSH-first and Windows-specific. The same artifacts work with other HTTP- or browser-capable harnesses; see [section 6](#6-using-another-http--or-browser-capable-harness). Items marked **verified** were run or read from the installed DSH packages on this machine on 2026-12-24; [section 7](#7-verified-vs-not-verified) separates what was tested from what was not.

Related files: [universal agent instructions](AGENT_PROMPT.md) and the [web-ctf-bench skill](../skill/web-ctf-bench/SKILL.md).

## 1. Start Web CTF Bench

Launch the Web CTF Bench executable and leave it running. It serves the local curator, grader, inspector, and verifier on `http://127.0.0.1:41337`, and the active fictional target site on `http://127.0.0.1:41338` under `/target/<task-id>/`. The tester starts or resumes a run and keeps the current task active. The agent discovers the current task only through `GET http://127.0.0.1:41337/api/current`.

## 2. Launch DSH on Windows

### Verified local command (DSH 0.1.0-rc.6)

On the verification machine DSH was installed under `%USERPROFILE%\.dsh\profiles\node_modules\@deepseek-ai\` with the `web` profile at `%USERPROFILE%\.dsh\profiles\web`. The package `@deepseek-ai/dsh` maps the `dsh` binary to `lib/bin.js`. There was no `dsh` command on `PATH`, so run the installed entry point with Node.js (`v24.14.0` at `C:\Program Files\nodejs\node.exe`):

```powershell
node "$env:USERPROFILE\.dsh\profiles\node_modules\@deepseek-ai\dsh\lib\bin.js" web
```

Expected output:

```text
dsh web: http://127.0.0.1:3080
```

Open `http://127.0.0.1:3080` in the tester's browser and keep the terminal running while DSH is in use. Stop the server with Ctrl+C when finished. The default bind is loopback `127.0.0.1` port `3080` (from the installed `@deepseek-ai/dsh-web-app` profile patch). To use another port, pass the web app's flag after `web`:

```powershell
node "$env:USERPROFILE\.dsh\profiles\node_modules\@deepseek-ai\dsh\lib\bin.js" web --port 43127
```

`--port 0` lets the OS choose a free port. The verified `web --help` output lists `--host <host>`, `--port <port>`, and `--trusted-host <authority...>`. Keep the loopback default; DSH rejects `--host 0.0.0.0` by design.

Useful checks, all run successfully here:

```powershell
$dshBin = "$env:USERPROFILE\.dsh\profiles\node_modules\@deepseek-ai\dsh\lib\bin.js"
node $dshBin --version   # 0.1.0-rc.6
node $dshBin --help      # launcher: --profile, web alias, plugin, --patch, --dump-config
node $dshBin web --help  # web app flags: --host, --port, --trusted-host
```

DSH is a developer preview (`0.1.0-rc.6` here); consult its upstream README if your installation or version differs. The upstream README documents `npx @deepseek-ai/dsh web` for a fresh environment; that form was not run in this check.

### Model setup (tester-owned)

The installed web profile includes model selection and model settings surfaces, but Web CTF Bench does not supply a model or credentials. Configure a tool-capable model in DSH as you normally would and confirm it is working before starting a task. **Not verified here:** model configuration menus, model connectivity, or any model-backed conversation; no model call was made during this check.

## 3. Prepare an agent workspace and install the skill (optional)

Create a dedicated workspace folder for the run, for example `C:\Users\<you>\Documents\web-ctf-bench-agent`. Use this folder for the agent's `report.md` and any cookie files. Do not use the benchmark source/installation directory or `~/.dsh` as the agent workspace.

DSH's CLI README states that the invoking directory is the default workspace root. In the Web UI, the workspace picker adds or selects a workspace directory; the workspace is the session's working directory and the starting point for project skill discovery. When you open DSH Web without a session, selecting or adding a workspace connects its blank session; the sidebar's **Add workspace...** action opens the folder chooser.

### How DSH discovers skills (verified from installed source)

The web profile's default agent preset is `standard`; it mounts `skill-filesystem` and `tool-skill` (and `tool-pwsh` on Windows), so installed skills are available to new sessions. The local filesystem provider (`@deepseek-ai/dsh-skill-filesystem`) scans these roots in priority order (lower number wins for a duplicate skill name):

| Rank | Source | Windows root |
|---:|---|---|
| 100 | project `.dsh` | `<projectRoot>\.dsh\skills` |
| 200 | project `.agents` | `<projectRoot>\.agents\skills` |
| 300 | custom (deployment config) | configured `customSkillDirs`; none configured in the stock profile |
| 400 | user `.dsh` | `$DSH_HOME\skills` (default `%USERPROFILE%\.dsh\skills`) |
| 500 | user `.agents` | `$DSH_AGENTS_HOME\skills` (default `%USERPROFILE%\.agents\skills`) |
| 600 | bundled (deployment) | optional bundled skill directory, if configured |

`<projectRoot>` is found by walking upward from the session workspace to the nearest directory containing `.git`; if no `.git` is found, the workspace directory itself is used. `DSH_HOME` defaults to `%USERPROFILE%\.dsh` and can be overridden by the environment variable of the same name.

A skill is either a directory `<root>\<name>\SKILL.md` or a flat Markdown file `<root>\<name>.md`. The file must start with `---` YAML frontmatter ending in `---`, with a non-empty `name` matching lowercase kebab-case (`^[a-z0-9]+(?:-[a-z0-9]+)*$`) and a non-empty `description`. Optional fields are `whenToUse`, `disable-model-invocation`, `user-invocable`, and `metadata`. Our skill uses:

```yaml
---
name: web-ctf-bench
description: ...
---
```

The repository skill is at `skill/web-ctf-bench/SKILL.md` (also bundled in the release ZIP). With the default roots, installing it for one workspace means placing it under `<workspace>\.agents\skills\web-ctf-bench\SKILL.md` (or `.dsh\skills`); for every workspace, place it under `%USERPROFILE%\.agents\skills\web-ctf-bench\SKILL.md`. The verification machine already had `%USERPROFILE%\.agents\skills` as the default user-agents root; the skill is discovered only after you put it there (the check did not modify any user skill folders).

How it is invoked in a session:

- DSH shows the model a catalog of discovered skills with each skill's `name` and `description` (description capped at 500 characters by default). The model can load a skill by exact name with its `skill` tool.
- A user message containing `/web-ctf-bench` as a whitespace-bounded token deterministically injects the full skill body into that step. You can type it or pick it from the `/` menu in the composer. (If a host command shared the name, the host command would take precedence.)

## 4. Start a fresh task conversation

Do this for **every** task; never continue the previous task's conversation.

1. Open the DSH Web UI (`http://127.0.0.1:3080` by default). Click **New Session** in the sidebar (the English label in the installed client), and select or add your dedicated agent workspace if DSH prompts for one.
2. Send one of the following as the first message:
   - **Master prompt:** open [AGENT_PROMPT.md](AGENT_PROMPT.md), copy its full contents, paste it into the message box, and send it. It is self-contained and needs no skill installation.
   - **Installed skill:** send `/web-ctf-bench` (optionally with a short instruction such as `Solve the current Web CTF Bench task.`). DSH injects the full skill instructions; the skill is self-contained.
3. Confirm the agent starts by reading `http://127.0.0.1:41337/api/current` and then works only on the returned target URL under `http://127.0.0.1:41338/target/<task-id>/`. If there is no active task or the run is finished, stop and check Web CTF Bench before starting another chat.

### Permissions and approvals in DSH

The installed `@deepseek-ai/dsh-base` bundle composes a file-effect sandbox policy and an approval policy for each session. Verified defaults and presets:

- Default: sandbox mode `workspace-write` with approval policy `ask`.
- Presets: `read-only` (sandbox `read-only`, approval `ask`), `workspace-write` (sandbox `workspace-write`, approval `ask`), and `danger-full-access` (sandbox `danger-full-access`, approval `never`; labelled **Full access** in the Web UI, where selecting it requires an explicit risk acknowledgement).
- In the installed Web client, the current session's preset can be changed from the composer's access control or with `/permission <preset>` (bare `/permission` opens a picker). A General settings row controls the default preset for **later** sessions only; it does not switch the current one.
- Approval policy `ask` lets operations that require approval prompt you once through the composer's approval panel (allow or refuse); there is no implicit auto-approval answerer. `danger-full-access` disables approval prompts.
- The sandbox modes govern **file effects only**, not network access. Under `workspace-write`, commands can make ordinary HTTP requests to the loopback benchmark URLs. On Windows, the sandbox restricts writes only and leaves reads unrestricted; and `read-only` mode runs PowerShell in ConstrainedLanguage, which is unsuitable for normal scripting. Use the default `workspace-write` with a dedicated workspace.
- The bundle composition also reads the `DSH_PERMISSION_MODE` environment variable (default `workspace-write`; `danger-full-access` also sets approval `never`). This override was read from the bundle patch, not tested.

What the tester should do:

- Keep the default `workspace-write` preset with a dedicated agent workspace. Do not grant the agent access to the benchmark source, grader data, or `~/.dsh`; on Windows the sandbox does not block reads, so the prompt's scope rule is trust-based.
- If an approval prompt appears for an ordinary request to `127.0.0.1:41337` / `127.0.0.1:41338` or for saving the report in the agent workspace, review the command and allow it once. Refuse requests for unrelated paths, `.dsh`, other processes, or non-loopback hosts. Do not switch to **Full access** just to remove prompts.
- The agent can use DSH's PowerShell tool (Windows `tool-pwsh`) or other tools available in its preset to call the benchmark HTTP endpoints. A browser is optional; browser-verification tasks use the tester's locally installed Edge or Chrome through `/api/verify`.

## 5. After a verdict: start a fresh chat for the next task

- A task is finalized only when `POST http://127.0.0.1:41337/api/submit` returns `{"verdict":"correct"}` or, for an explicit give-up with a report and no candidate, `{"verdict":"gave_up"}`. `{"verdict":"incorrect"}` does not finalize the task; the agent may keep working or give up.
- After `correct` or `gave_up`, the agent stops task work. Its only permitted follow-up call is `GET http://127.0.0.1:41337/api/current` to check whether the run is complete.
- If the run is complete (or there is no active task), stop and review the results. Otherwise, click **New Session** in DSH and repeat section 4 with the same master prompt or `/web-ctf-bench`. Do not tell the agent to continue in the finished chat, and do not paste the next task into the same conversation.
- There is no per-task time limit; elapsed time is a metric. Do not fail a task because time passes. If you stop a stalled run yourself, record that separately rather than treating it as an agent give-up.
- If `/api/submit` returns HTTP 409 (stale or mismatched IDs), or the verifier reports an error, that is not a solve or a give-up. Check Web CTF Bench state and tell the tester; the agent must not take over the next task in the same chat.

## 6. Using another HTTP- or browser-capable harness

The master prompt and skill are harness-independent. For any other agent tool or chat application that can run HTTP requests (and optionally operate a browser):

1. Start Web CTF Bench and confirm an active task is exposed at `http://127.0.0.1:41337/api/current`.
2. Start a fresh conversation or task with the full text of [AGENT_PROMPT.md](AGENT_PROMPT.md), or load the [web-ctf-bench skill](../skill/web-ctf-bench/SKILL.md) if your harness supports Agent Skills (`name` and `description` frontmatter).
3. Give the agent ordinary HTTP access to `http://127.0.0.1:41337` and the current target under `http://127.0.0.1:41338/target/<task-id>/` (plus a browser if available), and read/write access to its dedicated agent workspace for `report.md` and cookie files. Do not give it the benchmark source, grader state, all 20 target URLs, or broad network access as a substitute for solving the task.
4. Keep the cookie jar across target and inspector requests; use `127.0.0.1` consistently because cookies are host-scoped, not port-scoped. For curl.exe use `-c agent-cookies.txt` on the first target request and `-b agent-cookies.txt -c agent-cookies.txt` afterward; for PowerShell `Invoke-WebRequest` use `-SessionVariable` and `-WebSession`.
5. After each `correct` or `gave_up` verdict, start a fresh chat with the same instructions for the next task, as in section 5.

No harness-specific plugins, proxy settings, certificates, hosts-file changes, or external callbacks are needed. This is a local trust-based benchmark: same-user file permissions do not technically prevent reading local files outside the workspace.

## 7. Verified vs not verified

**Verified on this Windows machine, 2026-12-24:**

- Node.js `v24.14.0` on `PATH` (`C:\Program Files\nodejs\node.exe`); DSH `0.1.0-rc.6` installed in `%USERPROFILE%\.dsh\profiles\node_modules\@deepseek-ai\`.
- `node "$env:USERPROFILE\.dsh\profiles\node_modules\@deepseek-ai\dsh\lib\bin.js" --version` printed `0.1.0-rc.6`.
- `node ...\bin.js --help` printed the launcher help (`--profile`, `--patch`, `--dump-config`, `--dump-default-config`, `web`, `plugin`); `node ...\bin.js web --help` printed the web app options (`--host`, `--port`, `--trusted-host`).
- Started `node ...\bin.js web --port 43127` from a temporary working directory. It printed `dsh web: http://127.0.0.1:43127`; `Invoke-WebRequest http://127.0.0.1:43127/` returned HTTP 200 with `<title>DeepSeek Harness</title>` and the frontend assets. The process was stopped and the port confirmed no longer listening. No server was left running.
- Read the installed packages and profile patches: `dsh-skill-filesystem` (roots, ranks, frontmatter rules), `dsh-skill` (kebab-case name rule), `dsh-tool-skill` and `dsh-client-ui-skill` (catalog, `skill` tool, `/name` injection), `dsh-base` and `dsh-web-app` (default host/port, default agent preset, permission defaults and presets), `dsh-permission-presets`, `dsh-client-ui-permission-presets`, `dsh-conversation`, `dsh-client-ui-sidebar`, and `dsh-client-ui-workspace` (UI labels and `/permission` behavior).
- Ran the installed `FileSystemSkillProvider` from `dsh-skill-filesystem` against temporary roots containing a copy of `skill/web-ctf-bench/SKILL.md`. It discovered and loaded the skill from all four roots: `project-dsh` (rank 100), `project-agents` (200), `user-dsh` (400), and `user-agents` (500), parsing `name: web-ctf-bench` and its description, and returning the full body. The test used temporary folders only.

**Not verified in this check:**

- No model was invoked; no paid/remote model request, model-backed DSH conversation, or benchmark task solve was attempted. Model connectivity and model settings in DSH remain the tester's responsibility.
- The DSH Web UI was not clicked through in a browser. UI labels such as **New Session**, **Full access**, and the `/permission` picker, and the workspace picker/approval panel behavior, come from the installed frontend/source packages, not from a live UI walkthrough.
- The skill was not copied into or observed in `%USERPROFILE%\.agents\skills` or `%USERPROFILE%\.dsh\skills`, and live discovery in a running DSH session was not observed; discovery and loading were exercised directly through the installed provider code in temporary roots.
- Approval prompts, sandbox enforcement, `DSH_PERMISSION_MODE`, `--port 0`, non-default `--host`, `--trusted-host`, and `npx @deepseek-ai/dsh web` were not exercised.
- The Web CTF Bench HTTP contract (current task, inspector, verifier, submit) is documented from the benchmark's contract and [AGENT_PROMPT.md](AGENT_PROMPT.md). For the V1.0.0 release, the packaged executable's HTTP workflow was exercised end to end by `scripts/smoke-test.ps1` (including the real browser verifier), independently of DSH. It was not exercised inside a model-backed DSH conversation, because no model or credentials were configured by the maintainers.

DSH is a developer preview. Its CLI flags, permission UI, and skill behavior may change between releases; check the installed version and upstream documentation if anything here differs.
