+++
title = "Who should resolve a conversation on GitHub?"
slug = "resolve-conversation-github"
description = "Author or reviewer? What GitHub's Resolve conversation button does, who clicks it in 7,496 public review threads, and a rule your team can copy."
author = "Nitpick team"
date = "2027-01-02"
+++

If your team has no rule, use this one: **the pull request's author resolves a conversation once the fix is pushed and nothing is left to discuss. The reviewer resolves it when the two of you disagreed, or when the fix needs a second look.** GitHub allows both, and projects are split on which is right.

We make [Nitpick](/), an AI reviewer that leaves comments on pull requests, so we wanted to know what people do in practice. On January 2, 2027 we read 7,496 review threads that people had started on other people's merged pull requests. The author had resolved 43% of them and the commenter 20%. Another 35% were still open about three weeks after the merge.

## What "Resolve conversation" does

The button sits at the bottom of a review thread. It folds the thread and marks it as done. GitHub doesn't check that anything was fixed.

We tried it on a pull request in a private test repository:

| What we did | What happened to the thread |
| --- | --- |
| Pushed a fix for the line | Marked **outdated**, but still unresolved |
| Resolved a thread without fixing anything | Resolved, with no warning |
| Replied to a resolved thread | The reply was added. The thread stayed resolved |
| Merged with a thread open | The merge went through, because no rule required resolution |
| Resolved a thread after the merge | It worked |

Two of these catch people out. **Outdated doesn't mean fixed**, only that the code under the comment changed. And if you still disagree with a resolved thread, a reply isn't enough. Unresolve the thread too, or it stays marked as done.

## Who resolves them in practice

This is a random sample of up to 10 merged pull requests from each of 706 popular public repositories. We left out pull requests opened by bots. The threads from people come from 468 of the repositories.

| Who resolved it | Threads started by a person | Threads started by a bot |
| --- | --- | --- |
| The pull request's author | 43% | 39% |
| Whoever started the thread | 20% | 35% |
| Somebody else | 3% | 5% |
| Nobody: still open | 35% | 21% |
| **Threads** | **7,496** | **11,212** |

**Many projects lean one way.** In 222 repositories, people had started at least five threads that were later resolved. Authors resolved more than half of them in 152 repositories, and commenters did in 58. In 121 of the 222, one side resolved at least 80%.

**Many authors resolve without a word.** In 46% of the threads from people that authors resolved, the author never replied in the thread. Usually the code under the comment had changed, which is an answer of a kind. In 10% there was no reply and no change to those lines. The fix may have been somewhere else, or explained in another comment, but the reviewer has to go and look.

## Both rules exist in writing

Some projects leave it to the reviewer:

- [Velox](https://github.com/velox-foundation/velox/blob/f005b46a46b3031d8a5748067c2bea1813480d00/CONTRIBUTING.md?plain=1#L119): "As a PR author, please do not 'Resolve Conversation' when review comments are addressed. Instead, wait for the reviewer to verify the comment has been addressed and resolve the conversation."
- [Finch](https://github.com/runfinch/finch/blob/505e74a14ad424fe51c53977d071efebb22a993c/CONTRIBUTING.md?plain=1#L89): "Generally a comment should be resolved by the one who leaves the comment." Maintainers can step in if the reviewer goes quiet.

Others leave it to the author:

- [Microsoft Agent Framework](https://github.com/microsoft/agent-framework/blob/ad780750a9ef4f39efcf28c93973100c6359ea79/CONTRIBUTING.md?plain=1#L390): "Do not wait for the reviewer or a maintainer to resolve completed conversations for you." Authors reply first, ideally with the commit.
- [node-cron](https://github.com/kelektiv/node-cron/blob/95d42877753a5a9fe74edf5c282481e29db4469e/CONTRIBUTING.md?plain=1#L170): once the work is done, "resolve the conversation." It asks people not to post comments like "Done."

| | Author resolves | Reviewer resolves |
| --- | --- | --- |
| **Good for** | Small fixes, trusted teams, reviewers in other time zones | New contributors, risky code, comments that are easy to misread |
| **What goes wrong** | A misunderstood comment disappears from view | Finished threads wait for someone who has moved on |
| **What makes it work** | A reply that names the commit | A time limit, and someone else who may step in |

## A rule to copy

This one splits the work by thread, not by person. Put it in `CONTRIBUTING.md`:

```prompt
## Resolving review conversations

- Author: reply with the commit that fixes it, then resolve. For a typo or a
  rename, the commit is enough.
- Author: if you disagree, or changed something other than what was asked,
  reply and leave the thread open.
- Reviewer: resolve the threads that were left open for you. If a thread was
  closed too early, unresolve it and say why.
- Comments from review bots: the author answers them. Fix it, or give a reason
  in one sentence, then resolve.
```

If coding agents work in your repository, add a line to `AGENTS.md` as well. An agent can resolve threads through GitHub's API, and one that has been told to clear the review might do just that:

```prompt
Never resolve a review conversation started by a person. Reply with the commit
or your reason, and leave the thread open.
```

[NVIDIA's NeMo Guardrails](https://github.com/NVIDIA-NeMo/Guardrails/blob/2d427deaf1c4edb832fc853f61556d0ab761d2e3/CONTRIBUTING.md?plain=1#L98) has a similar split for everyone. Authors wait for a review bot to confirm a fix if it can, and leave people's conversations to the person who opened them.

## Do AI reviewers resolve their own comments?

Some do, often. Others leave it all to you. These are the six AI reviewers with the most threads in our sample that also appeared in at least 20 repositories:

| Reviewer | Threads | Resolved by the bot | Resolved by the author | Still open |
| --- | --- | --- | --- | --- |
| CodeRabbit | 3,458 | 51% | 21% | 24% |
| Copilot | 1,315 | 12% | 59% | 24% |
| Greptile | 947 | 42% | 41% | 12% |
| cubic | 920 | 28% | 57% | 9% |
| Codex | 798 | 0% | 59% | 29% |
| Cursor Bugbot | 346 | 62% | 30% | 7% |

The rest were resolved by somebody else. This isn't a quality ranking. An open thread can be a false alarm that someone ignored or a real bug that someone missed, and we can't tell which.

A thread the bot closed isn't always one it checked, either. A top-level [`@coderabbitai resolve`](https://docs.coderabbit.ai/reference/review-commands#resolve) comment closes every CodeRabbit thread at once, so its documentation tells you to address the feedback first. Authors can use it on their own pull requests only if a setting allows it.

Copilot's threads can carry a reason. GitHub's API has three: addressed, won't fix and invalid. Only Copilot threads record one so far, and few do: 177 of the 1,315 above.

Nitpick doesn't resolve its own threads. If you don't want them, turn inline comments off. By default, everything then goes into one summary comment, which has nothing to resolve.

## Should you require it before merging?

GitHub has a setting for this. In a branch protection rule it's [**Require conversation resolution before merging**](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches). In a ruleset it's an option [under the pull request rule](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets). For a private repository on our free account, GitHub asked us to upgrade before we could use either.

Few threads stay open where it's on. Of the 1,113 repositories where we could read the public rulesets, 79 require it. We had review threads from people in 40 of those, and 2% were still open, against 38% everywhere else. The second group includes projects that use the older branch protection, which isn't public. We can't tell how the 2% got through. An admin may have bypassed the rule, or it may be newer than the pull request.

What it can't do is make anyone answer. A click satisfies it. [Apache Airflow](https://github.com/apache/airflow/blob/6b6fe13a852ac39941a1d1dd9b1f2506c62caa31/contributing-docs/05_pull_requests.rst?plain=1#L345) turned it on to make open conversations easier to see.

**Turn it on if** comments get lost in your reviews and your team replies before resolving.

**Wait if** you've just added an AI reviewer. Every inline comment it leaves, wrong ones included, then blocks a merge until someone clicks. Run it for a few weeks first, and cut the noise with [review instructions](/blog/code-review-instructions).

## Why the button is missing

- **You don't have permission.** You need to have [opened the pull request or have write access](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/reviewing-changes-in-pull-requests/commenting-on-a-pull-request#resolving-conversations) to the repository. Someone who reviews an open source project without write access can't resolve even their own comments. Ask the author or a maintainer to do it.
- **It isn't a review thread.** Only comments on a line or a file can be resolved. In our test, an ordinary comment and the text of a review summary created no thread.

## Find and resolve threads from the command line

The `gh pr` commands have no option for this as of version 2.108.0, but `gh api` works. This lists the open threads on pull request 42. Run it inside your repository:

```sh
gh api graphql -F owner='{owner}' -F repo='{repo}' -F pr=42 -f query='
query($owner: String!, $repo: String!, $pr: Int!) {
  repository(owner: $owner, name: $repo) {
    pullRequest(number: $pr) {
      reviewThreads(first: 100) {
        nodes { id isResolved isOutdated path comments(first: 1) { nodes { author { login } url } } }
      }
    }
  }
}' --jq '.data.repository.pullRequest.reviewThreads.nodes[]
  | select(.isResolved | not)
  | [.id, .comments.nodes[0].author.login, .path, (if .isOutdated then "outdated" else "current" end), .comments.nodes[0].url]
  | @tsv'
```

Each line starts with a thread ID. To resolve one, paste its ID here:

```sh
gh api graphql -f thread='PRRT_...' -f query='
mutation($thread: ID!) {
  resolveReviewThread(input: {threadId: $thread}) { thread { isResolved } }
}'
```

To reopen it, run the same command with `unresolveReviewThread` in place of `resolveReviewThread`.

**For reviewers, this is the more useful one.** It lists threads the author resolved without replying, where the code under the comment hasn't changed:

```sh
gh api graphql -F owner='{owner}' -F repo='{repo}' -F pr=42 -f query='
query($owner: String!, $repo: String!, $pr: Int!) {
  repository(owner: $owner, name: $repo) {
    pullRequest(number: $pr) {
      author { login }
      reviewThreads(first: 100) {
        nodes { isResolved isOutdated resolvedBy { login } comments(first: 100) { nodes { author { login } url } } }
      }
    }
  }
}' --jq '.data.repository.pullRequest | .author.login as $me
  | .reviewThreads.nodes[]
  | select(.isResolved and .resolvedBy.login == $me and (.isOutdated | not))
  | select([.comments.nodes[].author.login] | index($me) | not)
  | .comments.nodes[0].url'
```

A link in that list isn't proof of a problem. It's a short list of threads to open again before you approve. Both commands read only the first 100 threads on a pull request.

## FAQ

**Does an outdated conversation still need to be resolved?**

If the repository requires resolution, plan on yes. GitHub's documentation says all comments must be resolved and makes no exception for outdated ones. In the repositories whose rulesets require it, 98% of outdated threads from people had been resolved, against 65% elsewhere.

**Can I resolve all conversations at once?**

We found no button for it in GitHub's documentation. You could loop over the IDs from the first command, but then nobody has looked at each thread. Use it only for a bot's comments you've already read.

**Should I resolve a nit I'm not going to fix?**

Reply with a short reason, then resolve it. A [nit](/blog/what-does-nit-mean-in-code-review) is a comment that shouldn't hold up the merge.

**Is GitLab different?**

The idea is the same, and GitLab calls them threads. Its [documentation](https://docs.gitlab.com/user/discussions/) lets the merge request's author, or anyone with at least the Developer role, resolve one.

## How we counted

We started with 1,543 public repositories that have at least 21,000 stars and a push since December 7, 2026. In 1,113 of them, a pull request was merged between December 7 and 13. We picked up to 10 merged pull requests with review threads from each repository at random, 4,540 in total, and read up to 50 threads on each through GitHub's API on January 2, 2027.

- We left out 157 pull requests opened by bots, and 503 threads that authors started on their own pull requests.
- GitHub shows who resolved a thread, but not when. Some may have been resolved after the merge.
- A bot or coding agent that uses an ordinary user account counts as a person. Removing 11 obvious ones changed no main figure by more than a point.
- These are busy open source projects. A small private team may work differently.

Want to see what an AI reviewer would say about your own pull requests? Nitpick's hosted beta is free and opens by invitation: [join the waitlist](/waitlist). You can also [run the open source version](/blog/open-source-ai-code-review) today.
