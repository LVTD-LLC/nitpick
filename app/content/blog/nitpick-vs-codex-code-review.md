+++
title = "Nitpick vs Codex code review: plans, limits and setup"
slug = "nitpick-vs-codex-code-review"
description = "Codex code review on GitHub: which ChatGPT plans include it, what counts against your limits, what the app can access, and when Nitpick fits better."
author = "Nitpick team"
date = "2026-12-24"
+++

Codex can review your GitHub pull requests. Comment `@codex review` on a PR, or turn on automatic reviews, and it posts a normal GitHub review. You need ChatGPT Plus, Pro, Business, Enterprise or Edu. Go isn't enough, and neither is an OpenAI API key on its own.

We make [Nitpick](/), a smaller GitHub reviewer that works without a ChatGPT plan. This comparison uses OpenAI's docs, pricing page and rate cards as we read them on December 24, 2026. We compared setup, cost and limits. We haven't benchmarked the two on review quality.

## Our take

Pick **Codex code review** if your team already pays for ChatGPT and wants a short list of serious problems on each PR. It adds no new vendor, and the same plan covers reviews in your terminal and editor.

Pick **Nitpick** if you don't want reviews tied to ChatGPT plans, you want to choose the model, or you want one summary with a 1–5 merge safety score. The hosted version is a free beta that opens by invitation. The command-line runner works today.

If you only want Codex to check your own branch, run `/review` in the Codex CLI. You don't need either GitHub app for that.

## Codex has four ways to review code

| Option | What starts it | How you pay |
| --- | --- | --- |
| **Code Review on GitHub** | `@codex review`, or automatically | Your ChatGPT plan's Code Review usage, then credits if your plan allows them |
| **Security Review** (research preview) | `@codex security review`, or automatically | Codex allowance or credits; Pro, Business, Enterprise and Edu, not Plus |
| **`/review` or `codex review`** | You, on local changes | Your plan's general Codex limits, or an API key |
| **Codex GitHub Action** | Your own workflow | OpenAI API tokens, plus GitHub Actions minutes |

The rest of this page is about the first one.

## Side by side

| | Nitpick | Codex code review |
| --- | --- | --- |
| Price | Free on default models; your own OpenRouter key for others | Part of ChatGPT plans from $20 a month, within usage limits |
| Plan needed | None; the hosted beta is by invitation | ChatGPT Plus, Pro, Business, Enterprise or Edu |
| Model choice | Any OpenRouter model with your key; separate reviewer and verifier | No model setting in the GitHub setup guide |
| What it reports | Findings that survive a second pass | P0 and P1 issues only |
| Output on the PR | Hosted: one summary updated per push, plus inline comments you can turn off | A standard GitHub review |
| Merge signal | 1–5 merge safety score | No score or check of its own |
| Can fail CI by itself | The runner exits 1 on a score of 1 to 3 | No; build that with the GitHub Action |
| Review rules | `.nitpick/review.md` and `AGENTS.md`, read as context (up to 4 KB each) | `AGENTS.md`, including nested files |
| Fork PRs | Not supported | Not covered in OpenAI's setup guide |
| Git hosts | GitHub.com | GitHub; GitLab in beta |
| Run without the vendor's plan | MIT runner, no Nitpick account | GitHub Action or CLI with an OpenAI API key |

## What Codex code review costs

There is no price per review. You pay for a ChatGPT plan, and reviews draw on its usage.

On December 24, OpenAI's [Codex pricing page](https://learn.chatgpt.com/docs/pricing) listed these plans:

| Plan | Price | Code review on GitHub |
| --- | --- | --- |
| Free and Go | $0 and $8 a month | Not listed |
| Plus | $20 a month | Yes |
| Pro | From $100 a month | Yes |
| Business | $25 per user a month, or $20 billed annually; two users minimum | Yes |
| Enterprise and Edu | Contact sales | Yes |
| API key only | API token prices | No |

Three details are easy to miss:

1. **GitHub reviews are counted as Code Review usage.** Reviews you run locally count toward your general Codex limits instead. The pricing page doesn't say how many GitHub reviews a plan includes, so check the usage page in your account.
2. **After the limit, credits can take over.** OpenAI's [rate card for Enterprise and Edu](https://help.openai.com/en/articles/11481834) lists GPT-5.3-Codex as the code review model, at 43.75 credits per million input tokens and 350 per million output tokens. The [card for Plus, Pro and Business](https://help.openai.com/en/articles/12642688) has the same rates for that model. At those rates, a review that reads 100,000 uncached tokens and writes 5,000 uses about 6 credits. That's our arithmetic, not a typical figure from OpenAI.
3. **Your trigger sets the count.** Take 60 PRs a month with four pushes each. Reviewing every push would mean about 240 reviews, against 60 if each PR is reviewed once. Check what **Review trigger** is set to before you turn on automatic reviews.

Nitpick's hosted beta is free. Default reviews run on shared free models, which have rate limits. For any other model you add an OpenRouter key and pay that model's price. Nitpick never moves you to a paid model on its own.

## How to turn on Codex reviews

You need push or admin permission on the repository to change its settings.

1. Connect the GitHub repository to Codex.
2. Open [Code review settings](https://chatgpt.com/settings/code-review), choose the repository and turn on **Automatic review** under **Review code**.
3. For automatic reviews of your own PRs, also turn on **Automatic review** under **Personal preferences** and pick a **Review trigger**.
4. To test it, comment `@codex review` on a PR. Codex reacts with 👀 and then posts its review.

If nothing happens, check both switches. OpenAI's [setup guide](https://learn.chatgpt.com/docs/third-party/github) lists the repository setting and the personal one as separate things to confirm. Also use the exact phrase: `@codex review`.

To add your own rules, put a `## Code Review Rules` section in `AGENTS.md`. Codex applies the root file and any closer one that covers the changed files. Nitpick reads the root `AGENTS.md` too, so short rules there can serve both. Our guide to [code review instructions](/blog/code-review-instructions) covers six other reviewers.

## A quiet review isn't an approval

Codex only flags P0 and P1 issues on GitHub. That keeps the noise down, but smaller bugs can pass without a comment. OpenAI says review rules don't replace tests, branch protection or required approvals.

Don't plan on making the review a required check. OpenAI's docs don't describe one, and its GitHub App has read-only access to checks and commit statuses, so it has no way to post one. If you want findings to block a merge, you have two options:

- Require conversation resolution in GitHub, so each review thread must be closed first.
- Run the [Codex GitHub Action](https://learn.chatgpt.com/docs/github-action) in your own workflow and decide there when the job fails.

Nitpick's hosted app doesn't post a check either. Its score is advice. To gate on it, use the runner's exit code: 0 for a score of 4 or 5, 1 for 1 to 3, and 2 when the review didn't run.

## What each GitHub App can do

Both apps publish their permissions through GitHub's public API, so you can check them before you install anything:

```sh
curl -s https://api.github.com/apps/chatgpt-codex-connector | jq .permissions
curl -s https://api.github.com/apps/nitpick-sh | jq .permissions
```

On December 24, 2026, this is what they asked for:

| Access | Nitpick | ChatGPT Codex Connector |
| --- | --- | --- |
| Write | Pull requests | Pull requests, contents, issues, actions, workflows |
| Read | Contents, metadata | Checks, commit statuses, emails, metadata |

One OpenAI app covers Codex's other GitHub work too, such as opening PRs, which helps explain the longer list. You can limit the app to selected repositories, but you can't accept only some of its permissions. If you only want reviews and your security team approves apps by permission, show them this table first.

## Where your code goes

Codex reviews run in OpenAI's cloud. OpenAI doesn't train on Business data by default. On personal plans such as Plus and Pro, conversations may be used to improve its models unless you turn that off in ChatGPT's data controls. Check that setting before you connect a private repository.

Nitpick's hosted service fetches the patch and a few short excerpts from GitHub, then sends them through OpenRouter to the model provider. The runner does the same from your machine, and can use a Pi model instead of OpenRouter. That provider's data policy applies, so read it before you send private code to a free model.

## Where Codex code review wins

**One plan for everything.** The plan that reviews your PRs also writes code, runs `/review` in your terminal and works in your editor.

**Security Review.** On Pro, Business, Enterprise and Edu you can add a deeper security pass with its own threat model and severity threshold. Nitpick has no separate security product.

**Rules close to the code.** Nested `AGENTS.md` files let each service carry its own review rules. Nitpick reads one shared set per repository.

**GitLab.** Codex reviews GitLab merge requests in beta. Nitpick is GitHub-only.

## FAQ

**Is Codex code review free?**

Not on GitHub. OpenAI lists it from ChatGPT Plus, at $20 a month. The Free and Go plans include limited Codex use in the desktop app.

**Can I use Codex code review with an API key?**

Not the GitHub integration. With a key you can run `codex review` locally or use the Codex GitHub Action, and pay API prices.

**What's the difference between `@codex review` and `/review`?**

`@codex review` is a comment on a pull request. Codex reviews the PR in the cloud and posts to GitHub. `/review` runs in your own Codex session, on uncommitted changes, a commit or your branch, and shows you the findings there.

**Can I use a GPT model in Nitpick?**

Yes, if OpenRouter offers it. Add your own OpenRouter key, pick the model and pay its price.

**Can I run both on the same PR?**

Yes. They're separate GitHub Apps. Once you have beta access, set Nitpick to manual, request a review from each on the same few PRs, and compare what they find.

## Try it on one PR

[Join the waitlist](/waitlist) for the hosted beta. To try one PR today, [run the open source runner](/blog/open-source-ai-code-review) from your terminal. Still comparing? Read [Nitpick vs Claude Code Review](/blog/nitpick-vs-claude-code-review) or the [full roundup of AI code review tools](/blog/best-ai-code-review-tools).
