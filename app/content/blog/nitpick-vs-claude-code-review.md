+++
title = "Nitpick vs Claude Code Review: cost, setup and limits"
slug = "nitpick-vs-claude-code-review"
description = "What Claude Code Review costs, how it differs from /code-review and ultrareview, and when Nitpick is the better fit for GitHub pull requests."
author = "Nitpick team"
date = "2026-12-23"
+++

Claude Code Review is Anthropic's managed reviewer for GitHub pull requests. Several agents read the change, a second step checks what they found, and the results land as inline comments. You need a Claude Team or Enterprise plan, and every review is billed on top of it.

We make [Nitpick](/), a smaller GitHub reviewer that also finds first and verifies second. This comparison uses Anthropic's docs and pricing page as we read them on December 23, 2026. We compared cost, setup and limits. We haven't benchmarked the two on review quality.

## Our take

Pick **Claude Code Review** if your company already has a Claude Team or Enterprise plan and wants detailed inline findings without running anything. It handles GitHub Enterprise Server and can review fork PRs on request. Nitpick does neither.

Pick **Nitpick** if you don't want a Claude organization plan, you want to choose the model, or you want one summary with a 1–5 merge safety score. The hosted version is a free beta that opens by invitation. The command-line runner works today.

If you only want Claude to check your own branch, you may need neither. Run `/code-review` in Claude Code.

## Claude has four ways to review a PR

The names are close, and the bills are not.

| Option | Who can use it | What starts it | How you pay |
| --- | --- | --- | --- |
| **Code Review** | Team and Enterprise | A new PR, a push or an `@claude review` comment | Usage credits, separate from your plan's included usage |
| **`/code-review`** | Any plan | You, in a Claude Code session | Counts toward your normal plan usage or API bill |
| **`/code-review ultra`** (ultrareview) | Claude.ai accounts; some compliance settings block it | You, from Claude Code | Three one-time free runs on Pro, Max and Ultra, then typically $5 to $25 per review |
| **Claude Code GitHub Action** | Anyone with a Claude API key, subscription token or supported cloud provider | Your workflow | API tokens or your subscription, plus GitHub Actions minutes |

The rest of this page is about the first one. Ultrareview is a research preview, so its price may change. We cover the Action in our guide to [open source AI code review tools](/blog/open-source-ai-code-review).

## Side by side

| | Nitpick | Claude Code Review |
| --- | --- | --- |
| Price | Free on default models; your own OpenRouter key for others | Token usage, billed as usage credits |
| Plan needed | None; the hosted beta is by invitation | Claude Team or Enterprise |
| Model choice | Any OpenRouter model with your key; separate reviewer and verifier | Chosen by Anthropic; you pick Quick, Standard or Deep |
| Checks its own findings | Yes, in a second pass | Yes, in a verification step |
| Output on the PR | Hosted: one summary updated per push, plus inline comments you can turn off | Inline comments, a review summary and a check run |
| Severity or score | 1–5 merge safety score | Important, [Nit](/blog/what-does-nit-mean-in-code-review) or Pre-existing on each finding |
| Can fail CI by itself | The runner exits 1 on a score of 1 to 3 | No; the check run ends as neutral |
| Fork PRs | Not supported | Skipped automatically; a maintainer can request one |
| Git hosts | GitHub.com | GitHub.com and GitHub Enterprise Server |
| Review rules | `.nitpick/review.md` and `AGENTS.md`, read as context (up to 4 KB each) | `REVIEW.md`, `CLAUDE.md`, `AGENTS.md` |
| Run without the vendor | MIT runner, no Nitpick account | No; use the GitHub Action instead |

## What Claude Code Review costs

There is no fixed price per review. Anthropic's [cost page](https://code.claude.com/docs/en/code-review-costs) says the bill depends on the review level, the size of the change, the code around it and how many possible issues need checking. It gives no typical figure. The $5 to $25 range you may have seen is for ultrareview.

You also need the plan. On December 23, a standard Team seat was [$25 a month, or $20 billed annually](https://claude.com/pricing). The Team plan is for 2 to 150 people.

Check two defaults before you turn it on:

1. **Repositories you add start on "After every push".** Take 60 PRs a month with four pushes each. That's roughly 240 reviews, against 60 on "Once after PR creation". A push that leaves the diff unchanged, such as a clean rebase, can reuse the earlier result.
2. **Code Review has no monthly limit of its own until you set one.** Your organization's overall limit still applies.

To find your real number, set a limit first. Turn on a few repositories with "Once after PR creation" and let several reviews run. Then read **Avg $/run** in Claude's Code Review analytics and multiply it by your monthly PRs. If you'll review after every push, multiply again by your usual number of pushes per PR.

Nitpick's hosted beta is free. Default reviews run on shared free models, which have rate limits. For any other model you add an OpenRouter key and pay that model's price. Nitpick never moves you to a paid model on its own.

## A green check doesn't mean no bugs

Claude's check run ends as neutral even when it finds something Important, and GitHub counts neutral as passing. If you make it a required check, a PR with open findings can still merge.

There are three ways to turn findings into a gate:

- Require conversation resolution in GitHub, so each comment thread must be closed before merge.
- Read the severity counts from the check run in your own CI job. [Anthropic documents the command](https://code.claude.com/docs/en/code-review-pull-requests#read-the-result-from-a-script).
- Use Claude Approvals, which is in public beta. You enforce a policy file and make its check required. It can start extra billed reviews.

Nitpick's hosted app doesn't post a check run at all. Its score is advice. To gate on it, use the runner's exit code: 0 for a score of 4 or 5, 1 for 1 to 3, and 2 when the review didn't run.

## What each GitHub App can do

Both apps publish their permissions through GitHub's public API. You can check them before you install anything:

```sh
curl -s https://api.github.com/apps/claude | jq .permissions
curl -s https://api.github.com/apps/nitpick-sh | jq .permissions
```

On December 23, 2026, Nitpick asked for three: read access to contents and metadata, and write access to pull requests.

Claude's app asked for 15. Nine include write access, among them contents, workflows and repository hooks. Anthropic says one app serves all of Claude's GitHub features, and that a review itself has read-only access to your repository and doesn't push commits. GitHub won't let you accept only part of the list. If your security team approves apps by permission, show them this first.

## Where your code goes

Claude Code Review runs on Anthropic's infrastructure. It isn't available to organizations with Zero Data Retention, the HIPAA configuration or customer-managed encryption keys.

Nitpick's hosted service fetches the patch and a few short excerpts from GitHub, then sends them through OpenRouter to the model provider. The runner does the same from your machine, and can use a Pi model instead of OpenRouter. That provider's data policy applies, so read it before you send private code to a free model. Neither product builds or runs the code in your PR.

## Where Claude Code Review wins

**Depth.** Several agents work on each review, and you can raise the level to Deep. Nitpick makes two model calls and skips a PR over 100 files or 100 KB of diff.

**Follow-up.** It resolves its own comment threads when you fix the problem and reads replies to its earlier findings. Nitpick leaves its threads for you to resolve. Here's [how often six other AI reviewers close their own](/blog/resolve-conversation-github).

**Rules.** `REVIEW.md` can redefine severity, cap minor comments and add checks for a folder. Protect your default branch to use all of it. If you run more than one reviewer, see [which files each one reads](/blog/code-review-instructions).

**Bigger organizations.** It supports GitHub Enterprise Server, can cover a whole GitHub.com organization and shows the estimated cost per repository. Nitpick is young and has no enterprise controls.

## FAQ

**Is Claude Code Review free?**

No. The managed service needs a Team or Enterprise plan and bills each review as extra usage. The local `/code-review` command has no separate charge, but it uses your plan's limits or API budget.

**What's the difference between Claude Code Review and ultrareview?**

Code Review runs on your team's PRs and posts to GitHub. Ultrareview is a deeper review that you start from Claude Code, and it shows you the findings there. It can post them to a PR if you ask.

**Does Claude Code Review work with GitLab?**

The managed service doesn't. Anthropic documents a separate GitLab CI/CD setup, and `/code-review --comment` can post to a merge request.

**Can I use a Claude model in Nitpick?**

Yes, if OpenRouter offers it. Add your own OpenRouter key, pick the model and pay its price.

**Can I run both on the same PR?**

Yes. They're separate GitHub Apps. Once you have beta access, set both to manual, request a review from each on the same few PRs, and compare what they find.

## Try it on one PR

[Join the waitlist](/waitlist) for the hosted beta. To try one PR today, [run the open source runner](/blog/open-source-ai-code-review) from your terminal. Still comparing? Read [Nitpick vs Codex code review](/blog/nitpick-vs-codex-code-review), [Nitpick vs GitHub Copilot code review](/blog/nitpick-vs-copilot-code-review) or the [full roundup of AI code review tools](/blog/best-ai-code-review-tools).
