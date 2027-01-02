+++
title = "GitHub stacked pull requests: how they work and what breaks"
slug = "github-stacked-pull-requests"
description = "How to create, review and merge GitHub stacked pull requests, the CI setting that makes review bots reread every layer, and how 403 projects use them."
author = "Nitpick team"
date = "2026-12-29"
+++

A stack is a chain of pull requests where each one builds on the one below. Reviewers see one small change at a time, and GitHub merges the chain from the bottom up.

We make [Nitpick](/), an AI code reviewer, so we wanted to know what a stack does to reviews and CI. On December 29, 2026 we built several in a private test repository. Three things to know first:

- **Squash merges work.** GitHub rebased the remaining layers for us. The same change as ordinary chained pull requests ended in a conflict.
- **A review job in GitHub Actions can read too much.** In a stack, `GITHUB_BASE_REF` is `main`, not the layer below. A job that diffs against it gets every lower layer again.
- **Old merge scripts fail.** GitHub's usual merge API refuses stacked pull requests.

## Create a stack

You need the [GitHub CLI](https://cli.github.com/) 2.90 or later and its stack extension:

```sh
gh extension install github/gh-stack
```

If you already have branches that build on each other, list them from bottom to top:

```sh
gh stack init db-schema api ui
gh stack submit --auto --open
```

That pushed our three branches, opened three pull requests and linked them. Without `--auto`, you get an editor for titles and descriptions. Without `--open`, `--auto` creates drafts.

Starting from nothing? Run `gh stack init db-schema`, commit, then `gh stack add api` for the next layer. If your branch is one big pile, [split it first](/blog/pull-request-size).

You don't need the extension. On the website, set each pull request's base to the branch below it and choose **Create stack**. If your open pull requests already form a chain, GitHub [offers to link them](https://docs.github.com/en/pull-requests/how-tos/create-pull-requests/creating-stacked-pull-requests). We used the command line and the API, so we haven't tried those buttons.

All branches must be in the same repository, so stacks don't work from forks. GitHub's docs say there's [nothing to turn on](https://docs.github.com/en/pull-requests/tutorials/roll-out-stacked-prs).

## Change a lower layer

Fix the problem in the layer it belongs to, then move the others on top of it:

```sh
gh stack checkout db-schema
# edit and commit
gh stack rebase
gh stack push
```

Don't skip the rebase. We pushed a fix to the bottom layer only, and GitHub's API still called every pull request in the stack clean. The merge then failed with "Stack needs to be rebased".

If the rebase hits a conflict, fix the files, run `git add`, then `gh stack rebase --continue`. To go back to where you started, use `gh stack rebase --abort`.

## Merge it

Pick a layer, and GitHub merges it along with everything below. To squash the whole stack:

```sh
gh stack merge --yes --squash
```

Each pull request became its own commit on `main`. If you merge only the lower layers, run `gh stack sync` afterwards to update your local branches.

To see what the stack feature adds, we took two changes to the same file and squash-merged only the first:

| | Second pull request afterwards |
| --- | --- |
| In a stack | Moved to `main`, rebased, one commit, ready to merge |
| Ordinary chain | Still aimed at the old branch. After we changed its base to `main`, it had a conflict |

A few limits:

- **A closed layer blocks the ones above it.** Reopen it, or unstack and build the stack again.
- **Check signatures if you require them.** GitHub's docs disagree on whether its own rebase signs commits. Ours were unsigned before and after. The page on [managing stacks](https://docs.github.com/en/pull-requests/how-tos/create-pull-requests/managing-stacked-pull-requests) says to rebase from the command line if you need signatures.
- **Bots need the newer merge API.** The usual endpoint answered with a 403: "Merging stacked PRs via this endpoint is not supported." Scripts have to call [`merge-async`](https://docs.github.com/en/rest/pulls/pulls#merge-a-pull-request-asynchronously).

## Check your CI and review bots

GitHub treats every layer as if it targets the branch the whole stack will merge into, usually `main`. Your branch rules and required checks then cover all of them. It also changes what a workflow sees.

### Diff against the right base

This is what a workflow got on the second layer of our stack. That layer only adds `two.txt`:

| Value | Result | Files in the diff |
| --- | --- | --- |
| `GITHUB_BASE_REF` | `main` | `base.txt`, `one.txt`, `two.txt` |
| `github.event.pull_request.base.ref` | `layer-1` | `two.txt` |

For tests, `main` is usually what you want. For a review, it can mean paying to read the lower layers again and getting comments about code that belongs to another pull request. Look for it in your workflows:

```sh
git grep -nE 'GITHUB_BASE_REF|github\.base_ref' -- .github
```

Check any scripts outside `.github` as well. A review step should compare with the branch below:

```yaml
- uses: actions/checkout@v6
  with:
    fetch-depth: 0
- env:
    BASE_REF: ${{ github.event.pull_request.base.ref }}
    HEAD_SHA: ${{ github.event.pull_request.head.sha }}
  run: git diff "origin/$BASE_REF...$HEAD_SHA"
```

This showed only the layer's own files in all 18 runs we checked, including after three rebases and a merge. Avoid `base.sha` here. After each rebase, one run still got the old commit and its diff included the bottom layer.

If you use someone else's action or app, open a stack and see which files it comments on.

### Listen for `stacked`

Before linking, a workflow limited to `branches: [main]` ran only on the bottom pull request. Linking started it on the others, through an event type called `stacked`. Our [trigger checker](/tools/github-actions-trigger-checker) shows which line of a workflow starts or stops it.

A workflow that lists its own `types` can miss that. Ours had `opened`, `synchronize`, `reopened` and `ready_for_review`, and in three of four stacks it didn't run on the upper layers when they were linked. Adding `stacked` to the list fixed it:

```yaml
on:
  pull_request:
    branches: [main]
    types: [opened, synchronize, reopened, ready_for_review, stacked]
```

The cost is some repeat runs. The bottom pull request runs a second time when the stack is linked.

### Expect more runs

After we merged the bottom of a three-layer stack, GitHub rebased the other two and every check on them ran again. After a push, a middle layer sometimes ran twice. An AI reviewer that runs on each push can do the same, and [some charge per review](/blog/copilot-code-review-cost). Merging finished layers together avoids those extra rounds.

For slow jobs, GitHub shows [how to run them only on the top or bottom layer](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/optimizing-ci-for-stacked-pull-requests). A `paths` filter also works per layer: in our test it looked at the layer's own files, not the whole stack. Don't put one on a workflow with a required check, though. A skipped workflow [leaves that check pending](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax#onpushpull_requestpull_request_targetpathspaths-ignore) and blocks the merge.

## How projects use stacks

We checked 1,579 active public repositories with at least 21,000 stars. **403 of them, or 26%, have used a stack**, and together they've made 14,784.

- **Most stacks are short.** Of the 3,787 created in November, 48% had two pull requests and 19% had three. Only 3% had ten or more. Another 6% now show a single pull request, perhaps because the rest were taken out.
- **Most get merged.** By December 29, 77% of November's stacks had merged completely and 12% still had something open.
- **Many land at once.** Of the fully merged stacks with at least two pull requests, 44% did it within two minutes from first to last. For 18%, it took more than a day.
- **Use grew quickly.** There were 385 new stacks in July and 3,787 in November. December was heading for slightly fewer.

One project, PostHog, made 15% of all of these. Counting at most 20 November stacks per project gives nearly the same picture: 46% had two pull requests and 77% merged completely.

To see the sizes in your own repository, replace `OWNER/REPO`:

```sh
gh api --paginate "repos/OWNER/REPO/stacks?per_page=100" \
  --jq '.[].pull_requests | length' | sort -n | uniq -c
```

The first column is the number of stacks and the second is their size.

## When a stack is worth it

Use one when the second change needs the first and you don't want to wait for a review in between. A schema, then the API, then the page is a good example. It also suits a coding agent that would otherwise hand you 2,000 lines, as long as you agree on the layers before it starts.

Skip it when the changes don't depend on each other. Separate pull requests can merge in any order, and a slow review on one doesn't hold up the rest. Skip it for contributions from forks too.

If you also want a review inbox and AI reviews in the same tool, Graphite is built around stacking. Our [Graphite comparison](/blog/nitpick-vs-graphite) covers what it costs.

## Where Nitpick fits

Nitpick asks GitHub for the files in each pull request, so in a stack the diff it reviews is one layer. That comes from our code; we didn't run a review on a stack for this guide. With automatic reviews on, new commits get a new review, including after a rebase.

The hosted beta is free and opens by invitation: [join the waitlist](/waitlist). To run a reviewer yourself today, see the [open source options](/blog/open-source-ai-code-review).

## How we tested

We used `gh stack` 0.3.0 and small text files in a private repository on a personal account, with squash merges only. We didn't test merge queues, required reviews, conflicts between layers or `pull_request_target`. GitHub's [reference page](https://docs.github.com/en/pull-requests/reference/stacked-pull-requests) covers how the first two should behave.

For the counts, we read every stack GitHub's API returned for public repositories with at least 21,000 stars that weren't archived and had a push after November 28, 2026. These are popular projects, so smaller teams may differ. A stack that was taken apart may be missing or look shorter than it was.
