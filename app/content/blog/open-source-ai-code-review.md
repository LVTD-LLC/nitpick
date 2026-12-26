+++
title = "Open source AI code review tools you can self-host in 2026"
slug = "open-source-ai-code-review"
description = "Six open source AI code reviewers for GitHub, compared on license, what you have to run, where your code goes and what happens on fork PRs."
author = "Nitpick team"
date = "2026-12-22"
+++

Six AI code reviewers for GitHub have code you can read and run yourself: PR-Agent, Open Code Review, Gito, Claude Code Action, Kodus and Nitpick's command-line runner. They differ most in what you have to operate. Four run as a CI job, one is a stack of services on a server, and ours is a single command.

We make [Nitpick](/), so read our entry with that in mind. Everything below comes from each project's own repository or docs, read on December 22, 2026. We compared setup and boundaries, not review quality. We haven't benchmarked these tools against each other.

## The short version

| Tool | License | What you run | Models | Fork PRs |
| --- | --- | --- | --- | --- |
| **PR-Agent** | MIT | GitHub Action, CLI, Docker or webhook server | Most providers, plus Ollama | Need the `pull_request_target` setup |
| **Open Code Review** | Apache 2.0 | CLI or GitHub Action | OpenAI- or Anthropic-compatible endpoints, plus Ollama | Sample workflow uses `pull_request_target` |
| **Gito** | MIT | GitHub Action or CLI | Most providers, plus local models | Sample workflow gets no model key |
| **Claude Code Action** | MIT | GitHub Action on your runner | Claude only | Skipped unless you opt in |
| **Kodus** | AGPL 3.0, with separate terms for enterprise files | Docker services on a server | Your own key, or a model you host | Uses webhooks, not Actions |
| **Nitpick runner** | MIT | One command | OpenRouter, or a Pi install | Refused |

## Fork PRs changed on December 2

If your repository is public, check this before you pick a tool.

A normal `pull_request` workflow doesn't get your secrets when the PR comes from a fork. No secrets means no model key, so the reviewer can't run. The usual workaround was `pull_request_target`, which runs in the context of your repository and can read its secrets.

Since December 2, 2026, [GitHub blocks `pull_request_target` by default in public repositories](https://github.blog/changelog/2026-11-02-pull_request_target-blocked-by-default-december-2/). Private and internal repositories aren't affected. To keep using it, add a policy under **Settings → Actions → Policies** that allows the event for that one workflow file.

Before you allow it, read [GitHub's guidance on the event](https://docs.github.com/en/actions/reference/security/securely-using-pull_request_target). The danger is a job that holds your secrets and also builds, installs or tests code from the fork. A reviewer that only reads the diff avoids that, as long as no other step in the job runs the PR's code.

Watch for silent skips too. Claude Code Action's docs say a skipped fork PR still counts as a successful step, so a required check can pass without any review.

## The six tools

### PR-Agent

[PR-Agent](https://github.com/The-PR-Agent/pr-agent) started at Qodo and is now maintained by its community. It covers GitHub, GitLab, Bitbucket, Azure DevOps and Gitea, and answers commands such as `/review` and `/ask` in PR comments.

**Pick it if** you want the widest choice of Git hosts and models without running a server.

**Watch for:** the quick-start workflow points at `@main`. Pin a release instead. Its docs also say the local models they tested in January 2025 suited experiments better than production reviews.

### Open Code Review

[Open Code Review](https://github.com/alibaba/open-code-review) came out of Alibaba's internal reviewer. The `ocr` command reviews your working tree, a branch or a single commit, and can scan whole files. Its delegation mode hands the review to a coding agent you already use, so you don't need a separate model key.

**Pick it if** you want reviews on your own machine before a PR exists, and the same tool in CI.

**Watch for:** pinning the Action alone doesn't freeze its behavior, because it installs the latest CLI on each run. Set `ocr_version` as well.

### Gito

[Gito](https://github.com/Nayjest/Gito) is a Python tool that reviews PRs in GitHub Actions or a branch on your laptop. It works with hosted models and with local ones through Ollama, vLLM or llama.cpp. GitLab support is in beta.

**Pick it if** you want a small tool, a config file in your repository and the option to keep code on your network.

**Watch for:** the sample workflow uses `pull_request`, so it won't have your model key on fork PRs.

### Claude Code Action

[Claude Code Action](https://github.com/anthropics/claude-code-action) is a general Claude agent for GitHub, and code review is one of its recipes. The job runs on your GitHub runner. The model calls go to Anthropic, Amazon Bedrock, Google Vertex AI or Microsoft Foundry.

**Pick it if** your team already uses Claude and wants an agent that can also change code.

**Watch for:** you write the [review prompt](/blog/ai-code-review-prompt) and choose the allowed tools, so quality and permissions are yours to manage. Anthropic also sells a managed reviewer, which we cover in [Nitpick vs Claude Code Review](/blog/nitpick-vs-claude-code-review).

### Kodus

[Kodus](https://github.com/kodustech/kodus-ai) is the closest to a full hosted product: a dashboard, review rules in plain language and a code graph for cross-file context. Self-hosting means Docker on a server with at least 2 CPU cores, 8 GB of RAM and 60 GB of disk, plus PostgreSQL, MongoDB, RabbitMQ and an HTTPS webhook address.

**Pick it if** several teams will share it and someone can own the server.

**Watch for:** the free Community edition allows up to 10 rules and 3 plugins. Files marked as enterprise code have [their own license](https://github.com/kodustech/kodus-ai/blob/main/license.md). Self-hosted instances send an anonymous daily heartbeat unless you set `KODUS_TELEMETRY_DISABLED=true`.

### Nitpick's runner

[Nitpick's runner](https://github.com/LVTD-LLC/nitpick/tree/main/app/cli) reviews one pull request and exits. One model drafts findings and a second pass checks them against the code. You get JSON with a 1–5 merge safety score. Nothing is posted to GitHub unless you add `--post`.

**Pick it if** you want to try AI review on one PR without installing an app, or you want a score your own script can act on.

**Watch for:** it's the most limited tool here. It's GitHub-only, refuses fork PRs, stops at 100 files or 100 KB of diff ([how to split a big pull request](/blog/pull-request-size)), and has no ready-made GitHub Action. Only the runner is MIT licensed. The hosted dashboard and GitHub App have [separate terms](https://github.com/LVTD-LLC/nitpick/blob/main/LICENSE.md).

## Self-hosted doesn't always mean private

Running the reviewer yourself removes the review vendor. The model provider still receives your diff, and often some surrounding code.

To keep code on your own network, you need a model on your network too. PR-Agent, Open Code Review, Gito and Kodus all document a way to do that. Claude Code Action always calls a Claude provider. Nitpick's runner sends the patch and up to six short excerpts through OpenRouter, or to the provider you set up in Pi.

## Try one review from your terminal

This is the shortest path we can offer: no Nitpick account, no GitHub App and no comment on your PR. You need Linux, Rust, a C toolchain and CMake.

```sh
release=https://github.com/LVTD-LLC/nitpick/releases/download/v0.4.1
curl -fLO "$release/nitpick-cli-0.4.1.tar.gz"
curl -fLO "$release/SHA256SUMS"
sha256sum -c SHA256SUMS
mkdir runner
tar -xzf nitpick-cli-0.4.1.tar.gz -C runner
cargo install --locked --path runner
```

Set two secrets in your environment: `NITPICK_GITHUB_TOKEN`, a fine-grained token for one repository with read access to contents and pull requests, and `NITPICK_OPENROUTER_API_KEY`, a key with a spending cap. Then pick an open PR with nothing sensitive in it:

```sh
nitpick pr owner/repo 42
```

The default free model, Nemotron 3.5 Super VL, does both passes. If you installed v0.4.0, upgrade: OpenRouter stopped offering that release's default verifier for free. Free models have rate limits, so a busy period can mean waiting.

Exit code 0 means a score of 4 or 5, 1 means 1 to 3, and 2 means the review didn't run. A good score doesn't prove the tests are any good, so pair it with these [checks for AI-generated code](/blog/review-ai-generated-code). On December 22, 2026 we built v0.4.1 from that archive. Two reviews of one of our own PRs took 22 and 26 seconds on the default settings. Then we pointed it at a fork PR. It stopped with `only open same-repo PRs are supported` and exit code 2, before any model call.

The [self-hosting guide](https://github.com/LVTD-LLC/nitpick/blob/main/SELF_HOSTING.md) covers token scopes, publishing and upgrades.

## Which one should you pick?

- **Public repository with outside contributors:** PR-Agent or Open Code Review, with a policy that allows only that workflow.
- **Code can't leave your network:** Gito or PR-Agent with a local model. Choose Kodus if you also need a dashboard.
- **Already paying for Claude:** Claude Code Action.
- **Curious what AI review would say about one PR:** Nitpick's runner.
- **Don't want to run anything:** compare the [hosted AI code review tools](/blog/best-ai-code-review-tools) instead.

## FAQ

**Is there an open source CodeRabbit alternative?**

Yes. Kodus is the closest in shape, with a dashboard and review rules. PR-Agent is easier to run because it works as a GitHub Action. For the hosted comparison, see [Nitpick vs CodeRabbit](/blog/nitpick-vs-coderabbit).

**Is open source AI code review free?**

The software is. You still pay for model calls unless you use a free or local model, and for CI minutes or a server.

**Is Nitpick open source?**

The command-line runner is, under MIT. The hosted service's code is public to read but has separate terms. The hosted version is in a free beta, and you can [join the waitlist](/waitlist) if you'd rather not run it yourself.

**Is PR-Agent the same as Qodo?**

No. PR-Agent describes itself as a community-maintained legacy project of Qodo, separate from Qodo's commercial reviewer. We cover the commercial one in [Nitpick vs Qodo](/blog/nitpick-vs-qodo).
