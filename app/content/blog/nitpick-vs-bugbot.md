+++
title = "Nitpick vs Cursor Bugbot: a Bugbot alternative outside Cursor"
slug = "nitpick-vs-bugbot"
description = "Cursor is now Grok Build. Which plans include Bugbot, what it costs, and when Nitpick is the better AI code reviewer for GitHub pull requests."
author = "Nitpick team"
date = "2026-12-15"
updated = "2026-12-24"
+++

Bugbot is Cursor's PR reviewer. It reads the diff, leaves line comments with a severity, and gives you a link that opens the fix in your editor. If your team lives in Cursor, that loop is hard to beat.

**Cursor is now called Grok Build.** Its docs and pricing have moved to Grok's sites, and new customers buy different plans. Bugbot keeps its name, its GitHub check is still called `Cursor Bugbot`, and `cursor review` still starts a review. We use "Cursor" below where the old name is clearer.

Nitpick is editor-agnostic: a GitHub App that posts one updated summary per PR, with a 1–5 merge safety score, from models you choose. Here's how they compare, based on Bugbot's docs and plan pages as of December 24, 2026.

## Our take

Pick **Bugbot** if your developers already work in Cursor and you want review findings one click from a fix. It also covers GitLab, Bitbucket and Azure DevOps.

Pick **Nitpick** if your team uses a mix of editors and agents, you want to choose the model doing the review, and you'd rather pay the model's price than a reviewer's usage rate.

## Side by side

| | Nitpick | Cursor Bugbot |
| --- | --- | --- |
| Pricing | Free on default models; your own OpenRouter key for others | New customers: Premium at $30/month or higher, then prepaid credit |
| Free option | Free beta by invitation; MIT CLI runner | None; Free and Plus don't include Bugbot |
| Git hosts | GitHub | GitHub, GitLab, Bitbucket, Azure DevOps |
| Editor tie-in | None; any editor or agent | "Fix in" links open findings in Grok Build |
| Model choice | Any OpenRouter model with your key; separate reviewer and verifier | Effort levels (usage-based plans) |
| Output on the PR | One sticky summary updated per push; inline comments optional | Inline comments with severity, plus a check run |
| Merge signal | 1–5 merge safety score; CLI exit codes for CI | Check status; can fail on unresolved findings |
| Learning | No | Learns rules from merged and closed PRs |
| Autofix | Suggested fix in the review | Bugbot Autofix (billed as Cloud Agent usage) |
| Run without the vendor | MIT runner, no account needed | No |

## Pricing

Bugbot is usage-based, and it comes with some plans only. On December 24, 2026, the [plan page](https://docs.grok.com/build/agents-window/models-and-pricing) and [price list](https://docs.grok.com/x-subscription/pricing) showed:

| Plan for new customers | Price per month | Bugbot |
| --- | --- | --- |
| Free and Plus | $0 and $8 | Not included |
| Premium | $30 | Included |
| Super and Ultra | $100 and $200 | Included |
| Teams | From $30 per seat | Billed from the team's prepaid credit |

On an individual plan, each review first draws on your included usage. That's one weekly pool shared with Grok and Grok Build, so heavy coding leaves less for reviews. After that, reviews bill from prepaid credit. Learning runs count as usage too, and Autofix bills as Cloud Agent usage.

Already on Cursor Pro, Pro+ or Ultra? Those legacy plans keep working and include Bugbot. Compare before you switch, because switching is permanent.

Nitpick's hosted beta is free and opens by invitation from the [waitlist](/waitlist). Default GitHub reviews there run on shared free models, with no API key or card. To use any other model, add your own OpenRouter key and pay that model's price directly. At the time of writing, Nitpick adds no fee on top. Free models have rate limits, and Nitpick never switches you to a paid model on its own. You can show each review's reported cost on the PR.

## Why teams pick Nitpick over Bugbot

**No editor lock-in.** Half your team on VS Code, a few on JetBrains, agents opening PRs from the CLI? Nitpick doesn't care where the code came from.

**Pick the model.** Bugbot lets you trade effort for cost. Nitpick lets you pick the actual model for finding issues and a separate one for verifying them.

**A score, not just a check.** One summary leads with a 1–5 score and the lines worth checking, updated on each push. The CLI turns that score into exit codes for CI.

**Something you can run yourself.** The MIT runner reviews a PR from your machine without a Nitpick account.

## Where Bugbot wins

**The fix loop.** Findings that open straight into Grok Build, plus Autofix, close the gap between "found" and "fixed" faster than anything Nitpick offers.

**More Git hosts.** GitLab, Bitbucket and Azure DevOps are supported. Nitpick is GitHub-only.

**Learned rules.** Bugbot learns from merged PRs and from `@cursor remember`. Nitpick doesn't learn from history.

## FAQ

**How much does Cursor Bugbot cost?**

New customers need at least the $30 Premium plan. Reviews use that plan's included usage first, then prepaid credit. There is no fixed price per review. Bugbot's [product page](https://cursor.com/bugbot) puts the average at $1.00 to $1.50. Teams pay from $30 per seat, with reviews billed from prepaid credit. Older Cursor plans keep their own terms.

**Does Bugbot work without Cursor?**

Yes. Reviews appear on your Git host. On an individual plan, the docs say Bugbot runs only on PRs you author. A team plan covers everyone who contributes to its enabled private repositories. The "Fix in" links are built for Grok Build's apps, the new name for Cursor's.

**Is Bugbot still called Cursor Bugbot?**

On GitHub, yes: its check is named `Cursor Bugbot`. The product around it is now Grok Build.

**What's a good Cursor Bugbot alternative?**

GitHub Copilot code review if you're on Copilot, CodeRabbit for breadth, or Nitpick for a simple GitHub reviewer with your own models. See the [full roundup](/blog/best-ai-code-review-tools).

## Try it on one PR

[Join the waitlist](/waitlist) for the hosted beta. To try one PR today, [run the open source runner](/blog/open-source-ai-code-review) from your terminal. Comparing more tools? Read [Nitpick vs GitHub Copilot code review](/blog/nitpick-vs-copilot-code-review) and [Nitpick vs CodeRabbit](/blog/nitpick-vs-coderabbit).
