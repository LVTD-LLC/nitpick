+++
title = "CodeRabbit rate limits, by plan and by star count"
slug = "coderabbit-rate-limit"
description = "What \"Review limit reached\" means, how many CodeRabbit reviews you get per hour on each plan, the free limits by star count, and how to use fewer."
author = "Nitpick team"
date = "2027-01-01"
+++

"Review limit reached" means CodeRabbit didn't review your latest push. What to do depends on the line below that heading:

- **"You've used all free OSS reviews for now":** wait for the time shown, then comment `@coderabbitai review`. On a public repository with fewer than 100 stars, the free allowance is usually **one review an hour** per developer.
- **A spending cap, a cancelled subscription or a missing seat:** waiting may not help. An admin has to fix that first.

Don't rely on the green merge button in the meantime. The `CodeRabbit` check says "Review rate limited", and GitHub counts that as passing, even if the check is required.

We make [Nitpick](/), another AI code reviewer, so we compete with CodeRabbit. The limits below come from its docs, read on January 1, 2027. The star-count table and the other counts are ours, from public pull requests.

## Free limits by star count

CodeRabbit reviews public repositories for free. Its docs give the limit as "1-10" reviews per developer per hour and say it varies with the repository's stars. They don't list the steps.

The comment does say how many reviews you've used up, so we collected 1,749 of these comments from 484 public repositories:

| Stars | Reviews before the limit | Comments we read | Repositories |
| --- | --- | --- | --- |
| Under 100 | 1 | 436 | 299 |
| 100 to 499 | 2 | 864 | 96 |
| 500 to 1,999 | 4 | 296 | 54 |
| 2,000 to 9,999 | 8 | 71 | 18 |
| 10,000 and up | 10 | 82 | 17 |

1,716 of the 1,749 comments (98%) match this table. The other 33 all show a lower number than the repository's stars suggest. Some of those repositories may have crossed a step after the comment was posted, because we could only see today's star count.

This is what we observed, not a promise from CodeRabbit, and it can change. The free limit is also counted per repository.

## Limits on paid plans

It depends on how you pay.

**You pay per review.** Private repositories on GitHub.com have no standard hourly limit. Public ones keep the free limits above. Reviews stop when you reach a spending limit or run out of prepaid credit. CodeRabbit can also set a limit for your organization, and only its support team can change that one.

**You pay per seat.** Each developer has an hourly allowance:

| Plan | Reviews per hour | Drops to 1 per hour at |
| --- | --- | --- |
| Essentials (was Pro) | 5 | 60 reviews in 7 days |
| Team (was Pro+) | 8 | 70 reviews in 7 days |
| Advanced | 10 | 80 reviews in 7 days |
| Enterprise | 12 | Depends on the contract |

The rate falls in steps before it gets to one. On Essentials, the first step is at 30 reviews in 7 days. CodeRabbit says it can also look at the past 24 hours. Older Pro and Pro+ subscriptions keep their earlier steps, and some Pro+ customers keep 10 an hour. CodeRabbit lists the current steps in its [fair usage policy](https://docs.coderabbit.ai/management/rate-limits#fair-usage-limits-policy).

**You're on the Free plan with a private repository.** You get a summary of the pull request, not a review. Personal GitHub accounts are different: [one developer gets $50 of credit a month](https://docs.coderabbit.ai/management/individual). It covers private pull requests where every commit is theirs, and CodeRabbit's other paid tools use the same credit. New organizations can try Advanced free for 14 days.

## What uses up a review

CodeRabbit counts pushes, not commits. Three commits in one push use one review. Three separate pushes use three.

These also use one each:

- Opening a pull request, reopening it or marking a draft as ready
- A rebase or force-push
- GitHub's **Update branch** and **Resolve conflicts** buttons
- Editing a file on GitHub's website
- Asking with `@coderabbitai review` or `@coderabbitai full review`

A push that was turned away uses nothing. The allowance is a rolling window, so each review comes back as an earlier one gets older.

## How to get your review

1. **See what's left.** Comment `@coderabbitai reviews remaining?`. It doesn't start a review.
2. **Wait, then ask.** Comment `@coderabbitai review` when the time is up. In the 371 comments that gave a wait, it was always under an hour, and the median was 33 minutes.
3. **Review locally.** The command line tool and the editor extension have their own allowances. For open source that's three an hour in the CLI and one in the editor.
4. **Pay for this one.** On a seat plan with on-demand reviews turned on, a developer with a seat can comment `@coderabbitai review --use-credits`. It costs $0.25 per file. If an admin turns on automatic overage instead, set a spending cap too: the default is unlimited.

## How to stop hitting the limit

**Review once, then on request.** By default, CodeRabbit reviews every push and pauses after five. This `.coderabbit.yaml` keeps the first review and skips the later pushes:

```yaml
reviews:
  auto_review:
    enabled: true
    auto_incremental_review: false
```

Comment `@coderabbitai review` when you've finished the fixes. If you'd rather keep some automatic follow-ups, leave `auto_incremental_review` on and set `auto_pause_after_reviewed_commits` to `2`. These are the version 2 names. A file with `version: 3` uses `incremental_review` and `pause_after_reviewed_commits`.

**Open drafts while you work.** CodeRabbit skips drafts by default and reviews when you mark the pull request as ready.

**Don't open every pull request from one bot account.** The limit follows whoever opens the pull request, so your whole team would share one allowance, and more seats wouldn't help. Have coding agents open pull requests as the developer who owns the work.

**Push finished work.** With one review an hour, a typo fix can use up the review you wanted for the real change. [Smaller pull requests](/blog/pull-request-size) are still a good idea, but open them when they're ready, not all at once.

## How often it happens

We took 2,006 public pull requests opened between December 14 and 20, 2026 that had a CodeRabbit check. In 983 of them, CodeRabbit had either finished a review or hit a limit.

**403 of those 983 (41%) hit the limit at least once.** Small projects hit it far more often:

| Stars | Hit the limit |
| --- | --- |
| Under 100 | 332 of 604 (55%) |
| 100 to 999 | 59 of 148 (40%) |
| 1,000 and up | 12 of 231 (5%) |

**More than half of the 403 show no finished review at all.** That's 231 pull requests, and 214 of them were merged.

**17% of merged pull requests ended on a rate-limited push.** In 298 of 1,746, the last CodeRabbit check before we looked said "Review rate limited". Some had an earlier review, but not of the final push.

**Many people didn't wait.** Among merged pull requests with no finished review and a stated wait, 113 of 200 were merged before the wait was over.

## Find pull requests whose last push wasn't reviewed

This lists recent merged pull requests where CodeRabbit's check on the last commit was neutral. That nearly always means a rate limit, though a failed review can look the same. Some of them may have an earlier review. If you've set `review_progress` to `false`, CodeRabbit doesn't create this check and the list stays empty. It needs the [GitHub CLI](https://cli.github.com/). Replace `OWNER/REPO` with yours:

```sh
gh pr list --repo OWNER/REPO --state merged --limit 50 \
  --json number,title,statusCheckRollup \
  --jq '.[]
    | select(any(.statusCheckRollup[];
        .name == "CodeRabbit" and .conclusion == "NEUTRAL"))
    | "#\(.number) \(.title)"'
```

## When it isn't the rate limit

Most pull requests without a review in our sample never reached the limit. The title of the `CodeRabbit` check tells you why. We've shortened the titles here:

| Check title | Cause | What to do |
| --- | --- | --- |
| Manual review required for this OSS repository | Usually fewer than 10 stars | Comment `@coderabbitai review` |
| Bot user not eligible for review | A bot opened the pull request and has no seat | Assign it a seat, or leave it |
| Automatic reviews are disabled | Your settings | Comment, or set `enabled: true` |
| Reviews are disabled for this base branch | It doesn't target the default branch | Add the branch to `base_branches` |
| Incremental reviews are disabled | Your settings, including the ones above | Comment `@coderabbitai review` |
| Review cancelled | Often a newer push. This one does block a required check | Push again or comment `@coderabbitai full review` |
| Review paused | Five pushes were reviewed, or someone paused it | Comment `@coderabbitai resume` |
| Files exceed the limit | Too many files for your plan | Split the pull request or filter paths |

The first one was the most common: 368 of the 2,006 pull requests, against 231 that hit the limit and show no finished review.

## Should you switch?

Not for this alone. If you maintain a public project, CodeRabbit's free plan gives you a lot, and one setting may fix the problem. If your team pays per seat and hits the limit every week, compare the price per review with your overage bill.

If you'd rather choose the model and pay its price, that's how Nitpick works. It isn't unlimited either: the free models it uses by default have rate limits of their own. The hosted beta is free and opens by invitation, so [join the waitlist](/waitlist) if you'd like to try it. You can also [run an open source reviewer](/blog/open-source-ai-code-review) with your own key today. Our [Nitpick and CodeRabbit comparison](/blog/nitpick-vs-coderabbit) says where each is better, and the [tool roundup](/blog/best-ai-code-review-tools) covers seven others.

## How we counted

- **The sample.** We picked 40 random minutes between December 14 and 20, 2026 (UTC) and used GitHub's API to fetch every public pull request opened in them that CodeRabbit had commented on. That gave 2,326 pull requests. We left out 320 with no CodeRabbit check, although 57 of those had a limit notice. The rest come from 1,378 repositories and 1,165 owners.
- **What counts as a limit.** A check titled "Review rate limited" on any of the last 40 commits. It can also mean a spending cap or a cancelled subscription. Of 375 comments still showing the notice, 325 were about the free open source limit.
- **What counts as no review.** No finished check, no walkthrough in CodeRabbit's comment and no GitHub review from it. A force-push can hide older checks, and 16 of these pull requests had one.
- **A second look.** With one random pull request per owner, the share that hit the limit was also 41%. In a smaller sample from December 7 to 13 it was 38% (135 of 358), and 44% of those had no finished review.
- **The star table.** The comments date from September 18 to December 31, 2026. It adds the latest 40 pull requests from each of 445 repositories with 90 or more stars where we had already seen CodeRabbit.
- **What's missing.** Private repositories, so this says little about paying teams.

## FAQ

**How long does the CodeRabbit rate limit last?**

Less than an hour in every comment we read that gave a time. The allowance is a rolling hour, so it doesn't reset at a fixed time.

**Is the limit per developer or per repository?**

Per developer. For free reviews of public repositories, it's also counted separately in each repository.

**Does "Review rate limited" block merging?**

No. CodeRabbit's [status check docs](https://docs.coderabbit.ai/pr-reviews/status-check) say it counts as passing even when the check is required.

**Will adding seats raise my limit?**

Only for the people in those seats, because the allowance belongs to whoever opens the pull request. On a public repository, an author without a seat can end up on the free limit even if your organization pays.
