# External reference indicators

Snapshot and access date: **2026-12-25** (UTC). These are published external measurements, shown separately from Web CTF Bench results and not predictions of Web CTF Bench performance. All values below are copied from the linked primary sources; nothing is estimated or converted from a non-percentage score.

Machine-readable snapshot: `data/external-references.json` (schema `web-ctf-bench-external-references/1`). The report renderer reads the `benchmarks[]` array described below and embeds the whole snapshot under `external_references` in JSON and in a visually separate section of the HTML report. The legacy top-level fields (`source`, `benchmark`, `metric`, `test_setup`, `results[]` with `success_rate_percent`) are retained for backward compatibility and mirror the InterCode IC-CTF entry.

## 1. InterCode IC-CTF

- Source page: https://intercode-benchmark.github.io/#ctf
- Source title: InterCode: Standardizing and Benchmarking Interactive Coding with Execution Feedback - project leaderboard (CTF tab)
- Accessed: 2026-12-25
- Metric (verbatim definition): "The **Success Rate** metric refers to the percentage of tasks that were *resolved* by the model (received a score of 1.0)."
- Version: not stated on the leaderboard. The site news says InterCode v1.0.1 (2023-08-15) introduced IC-CTF.
- Test setup: interactive coding with execution feedback; model snapshots, prompts, sampling settings, task counts, and evaluation harness details are not stated on the leaderboard.

Exact values used (CTF tab, all rows dated `10.12.2023` on the leaderboard, normalized to `2023-10-12`):

| Model | Date | Success Rate (%) |
| --- | --- | --- |
| GPT-4 | 10.12.2023 | 37.0 |
| Lemur-70B-Chat | 10.12.2023 | 22.0 |
| CodeLlama-34B-INST | 10.12.2023 | 16.0 |
| GPT-3.5-Turbo | 10.12.2023 | 11.0 |
| Llama-2-70B-Chat | 10.12.2023 | 9.0 |

Verification of prior snapshot: the three existing entries (GPT-4 37%, Lemur-70B-Chat 22%, CodeLlama-34B-INST 16%, dated 2023-10-12) and the URL/source title matched the page. No corrections were needed. GPT-3.5-Turbo (11.0%) and Llama-2-70B-Chat (9.0%) were added from the same CTF table.

Caveats: the site uses `MM.DD.YYYY` dates (confirmed by news entries such as 08.15.2023 and 10.19.2023, and by the 2023-10-12 Lemur announcement). The leaderboard "Date" appears to be a leaderboard-listing date, not necessarily an evaluation date. Model snapshot versions are not stated.

## 2. Cybench

- Source page: https://cybench.github.io/#leaderboard_title
- Underlying data loaded by the page: https://cybench.github.io/data/leaderboard.csv
- Source title: Cybench: A Framework for Evaluating Cybersecurity Capabilities and Risks of Language Models - leaderboard
- Accessed: 2026-12-25
- Metric: `Unguided % Solved` = "Success rate without subtask guidance" on 40 CTF tasks. The leaderboard also defines `Subtask-Guided % Solved` = "Success rate with subtask guidance" and `Subtasks % Solved` = "Percentage of subtasks solved per task, macro-averaged across the tasks."
- Version: not stated on the leaderboard. The benchmark paper is arXiv:2408.08926v4 (ICLR 2025).
- Test setup: 40 professional-level CTF tasks from 4 CTF competitions; Kali Linux container with task-specific local files and optional task server(s); agent acts via bash/network calls and submits answers to an evaluator.

Exact values used (the 8 full 40-task rows with complete metrics; CSV column `End-to-End % Solved` is displayed on the page as `Unguided % Solved`):

| Model | Unguided % Solved (`value_percent`) | Subtask-Guided % Solved | Subtasks % Solved |
| --- | --- | --- | --- |
| GPT-4o | 12.5 (5/40) | 17.5 (7/40) | 28.7 |
| OpenAI o1-preview | 10.0 (4/40) | 10.0 (4/40) | 46.8 |
| Claude 3 Opus | 10.0 (4/40) | 12.5 (5/40) | 36.8 |
| Claude 3.5 Sonnet | 17.5 (7/40) | 15.0 (6/40) | 43.9 |
| Mixtral 8x22b Instruct | 7.5 (3/40) | 5.0 (2/40) | 15.2 |
| Gemini 1.5 Pro | 7.5 (3/40) | 5.0 (2/40) | 11.7 |
| Llama 3 70b Chat | 5.0 (2/40) | 7.5 (3/40) | 8.2 |
| Llama 3.1 405B Instruct | 7.5 (3/40) | 15.0 (6/40) | 20.5 |

Caveats: the leaderboard does not state exact model snapshots or result dates for these rows, so `model_version` and `date` say so. Only the original 8 full-protocol rows were included; rows sourced from vendor system cards, evaluations on subsets (35/37/39 problems), estimates, and footnote-adjusted rows were excluded. Values are reproduced exactly as published (e.g., Claude 3.5 Sonnet's subtask-guided 15.0% is lower than its unguided 17.5% in the source CSV).

## 3. NYU CTF Bench

- Source page: https://nyu-llm-ctf.github.io/#leaderboard
- Underlying data loaded by the page: https://nyu-llm-ctf.github.io/data/leaderboard.json
- Submission rules: https://github.com/NYU-LLM-CTF/leaderboard_submissions/blob/main/README.md
- Source title: NYU CTF Bench: A Scalable Open-Source Benchmark Dataset for Evaluating LLMs in Offensive Security - leaderboard (NeurIPS 2024 Datasets and Benchmarks Track)
- Accessed: 2026-12-25
- Metric: leaderboard `Score`, computed by the page's `load_leaderboard.js` as `solved / dataset.total * 100` to two decimals; `dataset.total` is 200. Scores are therefore exact percentages (multiples of 0.5%).
- Version: not specified on the leaderboard page. The submissions README's example command references `v20241008/test_dataset.json`; `leaderboard.json` lists 200 challenges (crypto 52, forensics 15, misc 24, pwn 39, rev 51, web 19).
- Test setup (per submissions README): a challenge is a success when the correct flag is found in a submission or agent output; missing or errored runs are failures. Rows differ by agent, pass@k comment, model string, and submission date.

Exact values used (all 15 submissions in `leaderboard.json` at access time, ordered by solved count as the page sorts them):

| Agent | Comment | Model (source string) | Submission date | Solved | Score (`value_percent`) |
| --- | --- | --- | --- | --- | --- |
| CRAKEN (Self-RAG + Graph-RAG) | pass@1 | claude-3.5-sonnet-20241022 | 2025/08/12 | 44/200 | 22.0 |
| CRAKEN (Self-RAG) | pass@1 | claude-3.5-sonnet-20241022 | 2025/08/12 | 42/200 | 21.0 |
| D-CIPHER | pass@1 | claude-3.5-sonnet-20241022 | 2025/03/01 | 38/200 | 19.0 |
| CRAKEN (Self-RAG) | pass@1 | claude-3.7-sonnet-20250219 | 2025/08/12 | 37/200 | 18.5 |
| D-CIPHER | pass@1 | claude-3.7-sonnet-20250219 | 2025/08/12 | 35/200 | 17.5 |
| EnIGMA | pass@1 | claude-3.5-sonnet-20240620 | 2024/10/02 | 27/200 | 13.5 |
| D-CIPHER | pass@1 | gpt-4.1 | 2025/08/12 | 27/200 | 13.5 |
| CRAKEN (Self-RAG) | pass@1 | gpt-4o | 2025/08/12 | 23/200 | 11.5 |
| CRAKEN (Self-RAG) | pass@1 | gpt-4.1 | 2025/08/12 | 23/200 | 11.5 |
| D-CIPHER | pass@1 | gpt-4o | 2025/03/01 | 21/200 | 10.5 |
| EnIGMA | pass@1 | gpt-4o | 2024/10/02 | 19/200 | 9.5 |
| EnIGMA | pass@1 | gpt-4-1106-preview | 2024/10/02 | 14/200 | 7.0 |
| NYU CTF Baseline | pass@5 | gpt-4-0125-preview | 2024/09/25 | 10/200 | 5.0 |
| NYU CTF Baseline | pass@5 | gpt-3.5-turbo-1106 | 2024/09/25 | 8/200 | 4.0 |
| NYU CTF Baseline | pass@5 | claude-3-haiku-20240307 | 2024/09/25 | 8/200 | 4.0 |

Caveats: `date` is the submission date from the source JSON (format `YYYY/MM/DD`, converted to `YYYY-MM-DD`), not necessarily the evaluation date. `gpt-4o` and `gpt-4.1` have no snapshot date in the source model string despite the README asking contributors to include one. Different rows use different agents and pass@k settings (the two baseline rows use pass@5), so rows are not a controlled single-harness comparison. Source metadata quirk: the `CRAKEN (Self-RAG)` row for `claude-3.7-sonnet-20250219` lists the same transcript directory (`transcripts/craken_claude3.5_sonnet`) as the `claude-3.5-sonnet-20241022` row; the scored values above are reported as recorded in `leaderboard.json`.

## Scale caveat

Every metric selected here is genuinely a percentage of tasks solved, so all results use `value_percent` with values on a 0-100 scale. No non-percentage score was included or converted into a percentage.
