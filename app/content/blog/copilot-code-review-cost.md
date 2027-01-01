+++
title = "What GitHub Copilot code review costs, and why reviews fail"
slug = "copilot-code-review-cost"
description = "Copilot code review costs about $0.25, $1.50 or $10 per review. See what each plan covers, how to cap spending, and what 3,440 public results show."
author = "Nitpick team"
date = "2026-12-28"
updated = "2026-12-30"
+++

A GitHub Copilot code review costs about **$1.50** at the default setting. GitHub's own averages are $0.25 for Lite, $1.50 for Balanced and $10 for Max. Private repositories also use GitHub Actions minutes.

Many requests never get a review. We make [Nitpick](/), another AI code reviewer, and on December 28, 2026 we looked at 3,440 results that Copilot had posted on public pull requests. In 1,366 of them, or 40%, there was no review. Copilot only said that the person who asked had insufficient quota. We can't tell whether they had used up their credits or never had any for code review.

Two default settings also affect the cost. Since December 30, organizations on Copilot Business or Enterprise with paid usage turned on pay for licensed members' reviews, unless an owner chose otherwise. On January 14, the default effort changes.

## Price per review

Copilot charges in AI credits, and one credit is $0.01. These are [GitHub's estimates](https://docs.github.com/en/copilot/reference/copilot-billing/models-and-pricing), read on December 28, 2026:

| Effort | Typical range | Average |
| --- | --- | --- |
| Lite | $0.05 to $1 | $0.25 |
| Balanced (default) | $0.25 to $5 | $1.50 |
| Max | $1.50 to $25 | $10 |

There's a fourth setting, Adaptive, which picks one of the three for each pull request. Larger pull requests and longer [custom instructions](/blog/code-review-instructions) cost more. GitHub chooses the model and doesn't say which one it used.

You pay for every review, not for every pull request. If Copilot reviews each push, five pushes can mean five more charges.

## How many reviews your plan covers

This is what you'd get if you spent every included credit on reviews, using GitHub's averages:

| Plan | Credits a month | Lite | Balanced | Max |
| --- | --- | --- | --- | --- |
| Pro, $10 | 1,500 | 60 | 10 | 1 |
| Pro+, $39 | 7,000 | 280 | 46 | 7 |
| Max, $100 | 20,000 | 800 | 133 | 20 |
| Business, $19 per seat | 1,900 per seat | 76 | 12 | 1 |
| Enterprise, $39 per seat | 3,900 per seat | 156 | 26 | 3 |

Expect fewer in practice. Copilot Chat, the CLI and the cloud agent use the same credits. Business and Enterprise credits go into one shared pool. The individual plans' totals include a "flex" part that GitHub says can change.

Copilot Free doesn't include pull request reviews, only a review of selected code in VS Code. Copilot Student is free for verified students and does. Some older annual Pro and Pro+ subscriptions still count premium requests instead, so this table doesn't apply to them.

## What we found on public pull requests

We took 2,420 public pull requests opened between December 7 and 13, 2026 where Copilot had posted as a reviewer. It had posted 3,440 times.

| What Copilot posted | Times | Share |
| --- | --- | --- |
| A review | 2,008 | 58% |
| "Insufficient remaining quota" | 1,366 | 40% |
| No reviewable files, or another error | 66 | 2% |

**About half of these pull requests got only the quota message.** That was 1,255 of 2,420.

**Personal projects got it most.** The message made up 59% of Copilot's posts in repositories owned by a person, and 26% in those owned by an organization.

**It wasn't one bad week.** We repeated the count with two smaller samples. The message was 34% of 1,614 posts on pull requests from December 1–3, and 40% of 1,045 from November 24–30. Credits reset on December 1, yet the message made up 38% of that day's posts, so running out isn't the whole story.

**Most reviews ran at Balanced.** Of the 2,008 that worked, 81% were Balanced, 15% Lite and 4% Max. With GitHub's averages, that mix comes to about $1.65 per review.

**A few busy pull requests cost the most.** Of the pull requests that got a review, 71% got exactly one. The 6% with five or more reviews made up about 32% of the estimated cost.

These dollar figures are estimates from GitHub's averages. We can't see anyone's bill.

## Fix "insufficient remaining quota"

The message starts: "Copilot was unable to review this pull request because the user who requested the review has insufficient remaining quota."

It's about the person who asked, not the repository. For automatic reviews, that's usually the author of the pull request. First check that their plan includes pull request reviews. Copilot Free doesn't. Then you can:

1. **Ask again at Lite**, if some credits are left. Most of these messages suggest a lower effort level. On average, Lite uses a sixth of the credits of Balanced.
2. **Allow extra spending.** On an individual plan, set a budget for additional usage. In an organization, an admin controls this.
3. **Let the organization pay.** An owner can bill reviews by licensed members to the organization that owns the repository. Since December 30 that's the default where paid usage is on and nobody made a choice.
4. **Wait for the reset.** Credits return on the first day of the month at 00:00 UTC. Unused ones don't carry over.

## Three dates to know

- **December 30, 2026: organizations pay by default.** This affects Copilot Business and Enterprise. If nobody chose who pays for reviews by licensed members, [the bill moved from the member to the organization](https://github.blog/changelog/2026-11-25-copilot-code-review-billing-will-default-to-the-organization/). To go back, an owner selects **Member**. GitHub said accounts without paid usage turned on would be set to Member.
- **December 31, 2026: a discount ends.** The 30% discount on automatic reviews at Adaptive effort lasts through 23:59 Pacific time that day.
- **January 14, 2027: the default effort becomes Adaptive.** [GitHub's announcement](https://github.blog/changelog/2026-12-15-copilot-code-review-max-adaptive-security-scans-and-holiday-discount/) says this applies only where nobody has set a level. Adaptive can choose Max unless you set a lower maximum.

The January change could go either way. Our sample had 172 Adaptive reviews: 48 Lite, 89 Balanced and 35 Max. At GitHub's averages that's about $2.90 each, against $1.50 for Balanced. Treat that as a rough hint. All 35 Max reviews came from 9 of the 40 accounts using Adaptive, and our two smaller samples came out higher, at $3.50 to $4.90.

## How to cap the cost

Start with the first two. They're in the repository's **Settings → Copilot → Code review**. Organizations have the same options.

1. **Set "Maximum review effort" to Balanced.** Then neither a person nor Adaptive can start a $10 review.
2. **Choose a default yourself.** Pick Lite or Balanced before January 14 and the new default won't apply. It isn't a cap: a level chosen for one review, or in someone's personal settings, comes first.
3. **Keep "Review new pushes" off.** It's in the ruleset that turns on automatic reviews and in each person's Copilot settings, and either one can switch it on. Without it, Copilot reviews a pull request once, and you can ask again when it matters.
4. **Set a budget that stops.** Turn on **Stop usage when budget limit is reached**. Without it, most budgets only warn you.

One detail is easy to miss: a pull request keeps the effort of its last review. If someone picked Max once, the next review there uses Max too, unless they choose another level or the maximum forbids it.

## Check your own repository

This counts what Copilot has posted since December 1, up to 60 posts per pull request. It needs the [GitHub CLI](https://cli.github.com/). Replace `OWNER/REPO` with yours:

```sh
gh api graphql --paginate \
  -f search='repo:OWNER/REPO is:pr reviewed-by:copilot-pull-request-reviewer[bot] updated:>=2026-12-01' \
  -f query='
query($search: String!, $endCursor: String) {
  search(query: $search, type: ISSUE, first: 25, after: $endCursor) {
    pageInfo { hasNextPage endCursor }
    nodes { ... on PullRequest {
      reviews(first: 60, author: "copilot-pull-request-reviewer[bot]") {
        nodes { body submittedAt }
      }
    } }
  }
}' --jq '.data.search.nodes[].reviews.nodes[]
  | select(.submittedAt >= "2026-12-01") | .body
  | if test("insufficient remaining quota") then "Out of quota"
    else (capture("Review effort: (?<e>[A-Za-z]+)").e // "Other") end' |
  sort | uniq -c
```

Multiply the counts by $0.25, $1.50 and $10 for a rough total. GitHub's search stops at 1,000 pull requests, so use a later date, in both places, for a very busy repository. For actual credit use, download the AI usage report from your billing settings. It breaks usage down by user and model.

## Is it worth it?

If you already pay for Copilot and open a few pull requests a week, yes, try it first. There's nothing to install, and Lite is cheap. Large teams that want a review on every push should do the math above before turning that on.

If you'd rather choose the model and pay for its tokens directly, that's how Nitpick works. The hosted beta is free, runs on shared free models by default and opens by invitation: [join the waitlist](/waitlist). Free models have rate limits too, and so does [CodeRabbit](/blog/coderabbit-rate-limit). Our [Nitpick and Copilot comparison](/blog/nitpick-vs-copilot-code-review) lists where each one is better, and the [tool roundup](/blog/best-ai-code-review-tools) has prices for seven others.

## How we counted

We picked 120 random minutes between December 7 and 13, 2026 (UTC) and used GitHub's API to fetch every public pull request opened in them that Copilot's reviewer had posted on. We read the results on December 28.

- **The sample** covers 1,731 repositories and 1,407 owners. Counting one random pull request per owner, the quota message was 44% of posts, so a few heavy users don't explain it.
- **The effort level** comes from the text of each review. We compared 140 of them with the level in GitHub's API, and all matched.
- **What's missing:** private repositories, reviews in an editor, and requests where Copilot posted nothing. Companies that pay for private code may see far fewer quota messages.
- **Later reviews count too.** Some came after December 13, including a few after the discount began on December 15. We didn't apply it.

## FAQ

**Is GitHub Copilot code review free?**

Usually not. Verified students get it with the free Copilot Student plan, and some teachers and open source maintainers get Copilot Pro for free. Copilot Free can't review pull requests. Paid plans include monthly credits, and each review uses some of them.

**Can I use it without a Copilot license?**

Yes, on GitHub.com, if your organization has Copilot Business or Enterprise and an admin allows it and turns on paid usage. The organization pays for those reviews.

**Does Copilot review every push?**

Only if someone turns on "Review new pushes". Each of those reviews uses credits again.

**Does it use GitHub Actions minutes?**

Yes, for gathering context, and they're billed separately from the credits. In private repositories they come out of your included minutes first. In public repositories, standard GitHub runners are free. Self-hosted runners don't use minutes.
