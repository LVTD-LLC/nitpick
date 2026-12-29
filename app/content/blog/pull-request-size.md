+++
title = "How big should a pull request be? We measured 8,482"
slug = "pull-request-size"
description = "Aim for one change under 200 lines and look for a split at 400. See what 8,482 merged pull requests show about size, and how to split a big one."
author = "Nitpick team"
date = "2026-12-26"
updated = "2026-12-29"
+++

Aim for one change that takes fewer than 200 changed lines, not counting lockfiles and generated code. At 400, look for a place to split. Past 1,000, split it or ask your reviewer first.

Those numbers are our advice, not a law. We make [Nitpick](/), an AI code reviewer, and we wanted to know how reviews of small and big changes differ. So on December 26, 2026, we measured pull requests from 13 large open source projects.

## How big is a normal pull request?

Smaller than you might expect. Half of the 8,482 merged pull requests we measured changed 91 lines or fewer, counting added and deleted lines together. Three quarters stayed under 300. Only 9% reached 1,000.

It depends on the project. The middle pull request was 24 lines in Django (from only 36 merged), 52 in Home Assistant, 139 in Grafana and 252 in Kibana.

For comparison, a [2018 study of code review at Google](https://sback.it/publications/icse2018seip.pdf) put the middle change there at 24 lines.

## What happens as pull requests grow

| Changed lines | Merged within a day | No inline comment from a reviewer | Changed lines per inline comment |
| --- | --- | --- | --- |
| 1–49 | 71% | 81% | 56 |
| 50–99 | 58% | 70% | 110 |
| 100–199 | 56% | 62% | 131 |
| 200–399 | 50% | 53% | 163 |
| 400–999 | 46% | 47% | 242 |
| 1,000–1,999 | 45% | 39% | 377 |
| 2,000 or more | 42% | 39% | 2,286 |

The last two columns cover the 7,588 pull requests that a person other than the author reviewed. We left out comments from bots. A few giants skew the last row: without the largest tenth, it's one comment per 850 lines.

**Comments don't keep up with the code.** Between 50 and 99 lines, reviewers left one inline comment for every 110 changed lines. Between 1,000 and 1,999, it was one for every 377. Project by project, the picture is rougher. When we compared changes under 100 lines with those of 1,000 or more, the number of lines per comment was higher for the big ones in all ten projects that had at least ten of them. In VS Code it barely moved, because reviewers there rarely leave inline comments at any size.

Big changes often carry more tests and docs, which could explain it. So we counted again without tests, docs and config files, and grouped pull requests by the code that was left. It still went from one comment per 77 lines to one per 427.

**Four in ten very large changes were reviewed and merged with no inline comment.** That's common for small ones, where there's little to say. At 1,000 lines it's worth a second look, though the reviewer may have written a summary or talked elsewhere.

**The biggest ones were merged less often.** At least eight weeks after opening, 80% of pull requests under 50 lines had been merged. From 50 to 1,999 lines it was 71% to 75%, and from 2,000 lines it was 56%. Some of the rest were still open.

None of this proves that size causes a worse review. Big changes differ from small ones in other ways, and fewer comments can also mean there was less to fix.

## Do small pull requests merge faster?

Often, but size is a poor way to predict it. The link between size and time to merge in our sample was weak: a rank correlation of 0.26, where 0 means no link and 1 means a perfect one.

That's the same figure a [2022 study](https://arxiv.org/abs/2203.05045) found after collecting 845,316 pull requests from 100 projects. Its authors concluded that small changes don't merge faster in any useful sense. Who reviews, and when they're free, can matter more than the line count.

So the better reason to keep pull requests small is that they're easier to check. Don't count on it to fix a slow review queue.

## Where the 200 to 400 line rule comes from

Mostly from one [case study at Cisco](https://static1.smartbear.co/support/media/resources/cc/book/code-review-cisco-case-study.pdf), published in 2006 by SmartBear, which sells code review software. It looked at 2,500 reviews. Reviewers found the most defects per line in changes under 200 lines. The authors concluded that a review should stay under 200 lines and not go past 400.

It's one team, 20 years ago. The study also assumes that big and small changes have the same number of bugs per line, and says so.

[Google's public guide](https://google.github.io/eng-practices/review/developer/small-cls.html) is looser: 100 lines is usually reasonable, 1,000 is usually too large, and the reviewer decides. It also says spread matters. A 200-line change in one file might be fine, but across 50 files it's usually too much.

## A size guide you can use

| Lines to read | What to do |
| --- | --- |
| **Under 200** | Send it, if it does one thing. |
| **200–400** | Send it, and say which file to read first. |
| **400–1,000** | Look for a rename, a refactor or a dependency update to move out. |
| **Over 1,000** | Split it, or agree on a plan with the reviewer before you open it. |

One thing beats the line count: can you describe the change in one sentence without "and"? A 60-line pull request that fixes a bug and changes a default is two pull requests.

Some big ones are fine. Deleting a file, or a rename done by a tool you trust, reads much faster than its line count suggests. Don't cut the tests to hit a number, either. They belong with the code they check.

## Count the lines people will read

The number GitHub shows includes files nobody reads line by line. This leaves lockfiles out:

```sh
git diff --shortstat main...HEAD
git diff --shortstat main...HEAD -- . ':(exclude)*.lock'
```

On a small sample project we built for this post, that printed:

```text
 5 files changed, 286 insertions(+), 243 deletions(-)
 4 files changed, 26 insertions(+), 3 deletions(-)
```

That's 529 changed lines, and 29 to read. Add a pattern for each kind of generated file you have, such as `':(exclude)*package-lock.json'`.

To help reviewers too, mark those files in `.gitattributes`. GitHub then [hides them in the diff by default](https://docs.github.com/en/repositories/working-with-files/managing-files/customizing-how-changed-files-appear-on-github):

```text
uv.lock linguist-generated
```

## How to split a pull request that's already too big

You don't have to redo the work. Leave the big branch alone and copy pieces of it onto new branches.

Before you start, commit your work, because `git restore` overwrites uncommitted changes. If `main` has moved, rebase the big branch onto it first. Then run everything from the top folder of the repository.

Our sample branch, `big-change`, mixes a dependency update, a renamed file and a new discount feature. First, the dependencies:

```sh
git switch -c split-1-deps main
git restore --source=big-change --staged --worktree -- uv.lock
git commit -m "Update dependencies"
```

Then the rename, on top of it. The one import that used the old name is fixed by hand:

```sh
git switch -c split-2-move
git restore --source=big-change --staged --worktree -- shop/helpers.py shop/cleaning.py
sed -i 's/shop.helpers/shop.cleaning/' shop/orders.py
git commit -am "Move helpers to cleaning, no behavior change"
```

Last, everything that's left:

```sh
git switch -c split-3-discounts
git restore --source=big-change --staged --worktree -- .
git commit -m "Add discount codes"
git diff big-change
```

**That final command should print nothing.** Then the last branch holds exactly the same files as the big one.

It can't tell you whether you skipped the rebase. In that case the last step quietly undoes newer work from `main`. To check, run `git diff main...split-3-discounts` and look for changes you didn't make.

The 529 lines became three pull requests of 500, 2 and 27. The first is all lockfile, the second is a rename, and the third is the only one that needs real thought. Run the tests on each branch as well. Ours passed on all three.

The `sed -i` line is for Linux. On a Mac, use `sed -i ''` or edit the file yourself.

## Open the pieces as a stack

Each branch above builds on the one before. Open the first pull request against `main`, the second against `split-1-deps`, and the third against `split-2-move`. Each one then shows only its own changes.

GitHub now supports this directly as [stacked pull requests](https://docs.github.com/en/pull-requests/get-started/about-stacked-prs). It shows the order, applies the rules for `main` to every layer, and updates the rest when the bottom one merges. When your branches already line up, it [offers to turn them into a stack](https://docs.github.com/en/pull-requests/how-tos/create-pull-requests/creating-stacked-pull-requests). All branches must be in the same repository, so this doesn't work from a fork. We [tested stacks and what they change for CI and review bots](/blog/github-stacked-pull-requests).

Without that feature you have to update the later branches yourself. After a squash merge of the first one, `git rebase --onto main split-1-deps split-2-move` moves the second onto the new `main` without repeating the first.

If two pieces don't depend on each other, skip the stack and open both against `main`.

## When a coding agent wrote it

An agent can produce 2,000 lines before lunch. Someone still has to read them. Set the limit before it starts:

```prompt
Before you write code, split this task into pull requests that can be reviewed one at a time. Keep each under about 200 changed lines, not counting lockfiles and generated files. Put renames and refactors in their own pull request. Show me the list and wait.
```

That's a starting point, so adjust it to your project. GitHub's [guide to stacking AI-generated code](https://docs.github.com/en/copilot/tutorials/stack-ai-generated-code-in-pull-requests) works the same way: agree on the layers first, then build and check them from the bottom up.

Once the pieces are small, our [six checks for AI-generated code](/blog/review-ai-generated-code) take less time on each.

## When you have to review a big one

- **Ask for a map.** Which file holds the main change, and which are mechanical?
- **Go commit by commit** if the author kept the commits clean.
- **Hide the noise.** `git diff -w main...HEAD` ignores whitespace, and `git diff --color-moved main...HEAD` colors moved lines differently from new ones. If reformatting still buries the edit, a syntax-aware viewer can help. Built with Rust shows [when to use Difftastic and when to keep git diff](https://builtwithrust.com/guides/difftastic-vs-git-diff).
- **Take breaks.** The Cisco study's authors advise keeping a review under an hour, and never past 90 minutes.
- **Say what you didn't read.** "I checked the billing code, not the generated client" is more useful than a bare approval.

You can also send it back. "Could you move the rename into its own pull request?" is a fair review comment, and it isn't a [nit](/blog/what-does-nit-mean-in-code-review).

AI reviewers have limits here too. Nitpick's command-line runner refuses anything over 100 files or 100 KB of diff. If your changes are usually smaller and you want a second read on them, [join the Nitpick waitlist](/waitlist). The hosted beta is free and opens by invitation. For other options, see our [comparison of AI code review tools](/blog/best-ai-code-review-tools).

## How we counted

We used GitHub's public API to fetch every pull request opened on 16 days, one every four days from September 1 to October 31, 2026. The projects were Airflow, CPython, Django, Grafana, Home Assistant, Kibana, Kubernetes, LLVM, Next.js, Rails, Ruff, Rust and VS Code.

That gave us 14,011. We left out bot authors, backports, reverts, Rust's rollups and anything not aimed at the main branch, which left 11,343. Of those, 8,482 had been merged and had at least one line to read.

- **Size** is added plus deleted lines, minus lockfiles, snapshots, vendored code and generated files we could spot by name. We checked the first 100 files of each pull request. It's the final size, so changes made during review are included.
- **Time to merge** starts when a pull request was opened, or when it was marked ready if it began as a draft. Nights and weekends count.
- **An inline comment** means a new thread on the diff from a person other than the author. Replies and review summaries don't count.
- **The projects** are large, active and public. Three of them, LLVM, Home Assistant and Kibana, supplied more than half of the sample. Leaving out any one project moved the middle size to between 79 and 101 lines. Private teams may look different.

## FAQ

**How many lines should a pull request be?**

Under 200 changed lines is a good target, and 400 is a good point to look for a split. Leave lockfiles and generated code out of the count.

**Can a pull request be too small?**

Rarely. It is too small if the reviewer can't tell what it's for, such as a new function that nothing calls yet. Add the first use of it.

**What's the largest pull request GitHub can show?**

GitHub's [documented limits](https://docs.github.com/en/repositories/creating-and-managing-repositories/repository-limits) for one diff are 300 files, and 20,000 lines or 1 MB. Beyond that, it shows only part of the change.

**Should CI block large pull requests?**

We'd warn, not block. A hard limit can push people to split in odd places or drop tests, and some big changes are fine.
