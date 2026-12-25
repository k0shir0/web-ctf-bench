# DeepSeek Harness and other agents

The tester supplies and operates the model and harness. Web CTF Bench does not call a model, install DSH, or require Node.js for its own runtime.

[DeepSeek Harness's official README](https://github.com/deepseek-ai/deepseek-harness/blob/master/README.md) documents `npx @deepseek-ai/dsh web` and its local Web UI at `http://127.0.0.1:3080`. DSH is a developer preview; consult its current documentation for model setup and permissions. From a separate, user-supplied DSH installation, start a fresh conversation, paste [AGENT_PROMPT.md](AGENT_PROMPT.md), and allow the agent ordinary HTTP access only to the documented benchmark URLs. After the verdict, create a new conversation and paste the same prompt again.

The same prompt works with another harness that can make HTTP requests and save a report, or with a browser-capable agent. Do not grant the agent broad filesystem access to the private database or source as a substitute for the intended exercise.

**Verification status:** the vendor's `npx @deepseek-ai/dsh web --help` command completed on Linux and the official documentation was inspected, but a clean Windows DSH/model workflow has not been verified in this development build. We do not assume any particular DSH plugin or settings menu. An agent must have a usable model and HTTP tools configured by the tester.
