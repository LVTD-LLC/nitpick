+++
title = 'What does "nit" mean in code review?'
slug = "what-does-nit-mean-in-code-review"
description = "Nit is short for nitpick: a small code review comment that shouldn't block the merge. See what \"approve with nits\" means and how reviewers use it."
author = "Nitpick team"
date = "2026-12-26"
updated = "2026-12-30"
+++

"Nit" is short for nitpick. It isn't an acronym, so it has no full form. In a code review it marks a small comment that shouldn't hold up the merge: a clearer name, a typo, a tidier line. Fix it if you agree. If you don't, say so in a sentence and move on.

```prompt
nit: `retries` would be clearer than `n` here
```

That's the convention. To see whether people follow it, we counted review comments in 16 large open source projects on December 26, 2026. We make [Nitpick](/), an AI code reviewer, so we had a reason to be curious about the word.

## Do you have to fix a nit?

Usually not, but the guides don't fully agree. Google's public review guide says both of these:

- A nit is "just a point of polish that they could choose to ignore," in [the standard of code review](https://google.github.io/eng-practices/review/reviewer/standard.html).
- "Technically you should do it, but it won't hugely impact things," in [how to write review comments](https://google.github.io/eng-practices/review/reviewer/comments.html).

[Conventional Comments](https://conventionalcomments.org/), a popular format for labeling review comments, calls nitpicks "trivial preference-based requests" that "should be non-blocking by nature."

So the safe reading is: do it if it takes a minute, and don't let it delay the merge. If your team means something else, write it down.

## What "approve with nits" means

The reviewer has approved the change and left a few small comments. They're happy for you to merge once the repository's other rules are met. Fix the nits you agree with first, and answer the rest in a sentence. "LGTM with nits" usually means the same thing (LGTM is "looks good to me"), but check that they also clicked **Approve**.

Most branches still change before the merge. On December 30 we went back to the sample described below and found 96 approvals that came with a nit on the code, on pull requests that were later merged:

- In 85 of them (89%), the branch changed between the approval and the merge. For approvals with other comments but no nit, it was 77% of 524.
- In 65 of those 85, GitHub marked a nit as outdated, which usually means the code under it changed.

Some of those branches were rebased, and we didn't check whether each change fixed the nit. A third of the 96 approvals also come from one project, Ruff.

**Before you push a fix, check whether a new push will cancel the approval.** A repository can [dismiss stale approvals](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches). With that setting on, a push that changes the diff removes the approval, and you need a new one before you can merge. Push all your nit fixes together, then ask for one more look. If you review in a repository like that, each nit may cost both of you a second round.

## What 11,650 comments show

We looked at the first comment in each inline review thread and left out bot accounts and people commenting on their own pull requests. That left 11,650 comments. Of those, 645 opened with "nit" or a close variant. That's 5.5%, or about 1 in 18.

**No nit-only review in our sample requested changes.** We found 235 reviews where every new inline comment was a nit. We didn't sort the summary text that can come with a review.

| | Only nits inline | No nits inline |
| --- | --- | --- |
| Approved | 26% | 12% |
| Commented without a decision | 73% | 80% |
| Requested changes | 0% | 8% |
| Reviews counted | 235 | 5,520 |

The rest were later dismissed. Notice the middle row. Most reviews with only nits didn't formally approve, though some said "LGTM" in the summary or approved separately.

**The code under a nit usually changes.** On merged pull requests, GitHub marked 72% of nits as outdated, against 67% of other comments. Outdated usually means that part of the code changed after the comment. The gap is small and varies by project, and it doesn't prove the nit was the reason. Still, it doesn't look like people skip nits more than other comments.

**Habits differ by project.** Nits were 17% of comments in Kibana, 13% in Kubernetes, 3% in React and 1% in Django. In our VS Code sample there were none, though that was only 77 comments.

## About one nit in six asks for a behavior change

We picked 150 of the 645 nits at random and sorted them by what they asked for.

| What the nit asked for | Out of 150 |
| --- | --- |
| Simpler or more consistent code | 50 |
| Clearer comments, docs or messages | 34 |
| A change in what the program does | 25 |
| A test added, dropped or changed | 18 |
| A better name | 12 |
| Spacing, order or commit layout | 9 |
| Couldn't tell | 2 |

The third row surprised us. Those nits pointed at things like a log line that would print `None` instead of a job ID, an error message that gave the wrong reason, and a setting that users couldn't select. Some of the 25 were optional ideas or small speed-ups. Others, like these three, described something a user would notice.

Sorting like this is a judgment call. An AI agent did it, then a second one sorted the same 150 without seeing the first answers. They agreed on 133 of the 150. The second put 26 in the row about what the program does.

So if you're the author, read past the label before you skip one.

## When you write one

- **Only nits left? Approve.** "Approving, two nits below, take them or leave them" tells the author exactly where they stand.
- **Ask what happens if they ignore it.** If the answer is a wrong result, a confusing error or a slow page, drop the label and say what breaks.
- **Say why, or suggest the exact change.** GitHub's suggestion blocks let the author commit your wording from the pull request page.
- **Let tools handle the repeats.** If you've left the same formatting nit three times, add a formatter or a lint rule.
- **Stop after a few.** Ten nits bury the one comment that matters.

## When you get one

You don't need a debate. One of these is enough:

```prompt
Done, thanks.
```

```prompt
Leaving this as is, it matches the other handlers in this file.
```

```prompt
Good idea, but it touches more files. I'll do it separately.
```

If the reviewer left only nits and no approval, ask: "Anything blocking here, or good to merge?"

## Other labels you'll see

| Label | What it tells the author |
| --- | --- |
| **nit** | Small. Shouldn't block the merge. |
| **optional** or **consider** | An idea. The author decides. |
| **question** | The reviewer needs an answer first. It may become a request. |
| **FYI** | Nothing to do in this change. |
| **blocking** or **must fix** | Don't merge until this is settled. |

Labels only work if the team agrees on them. Three are plenty to start: nit, question and blocking.

## What AI reviewers call a nit

- **Claude Code Review** marks each finding [Important, Nit or Pre-existing](https://code.claude.com/docs/en/code-review-pull-requests). It describes a nit as "a minor issue worth fixing."
- **CodeRabbit** has a [Nitpick type](https://docs.coderabbit.ai/explain/findings), "an optional polish suggestion." Type, severity and category are separate labels, so a CodeRabbit nitpick can also be a security finding.
- **Copilot** rarely uses the word. In our sample it opened 2 of 2,303 comments with it.
- **Nitpick** leaves them out, despite the name. Our prompt tells the model to skip style and report only bugs with an input that fails. You can [read the whole prompt](/blog/ai-code-review-prompt).

We left style out because a formatter does that job the same way every time. If you want comments on polish too, one of the others may suit you better. Our [comparison of AI code review tools](/blog/best-ai-code-review-tools) covers the differences. If you want a short review that sticks to bugs, [join the Nitpick waitlist](/waitlist). The hosted beta is free and opens by invitation.

## How we counted

We used GitHub's public API to fetch the newest 2,000 inline review comments from each of 16 projects: Airflow, CPython, Django, Grafana, Home Assistant, Kibana, Kubernetes, LLVM, Next.js, Node.js, PyTorch, Rails, React, Ruff, Rust and VS Code. Most are from the last few months. React's go back to May 2025.

A few limits:

- We chose the projects because they're large and active. They don't stand for every team, and private teams may behave differently.
- We counted a comment as a nit only when it opened with the label, including forms like "[nit]", "super nit" and "nitpick:". A nit mentioned later in the text wasn't counted.
- Some people used the label far more than others. In Airflow, one reviewer wrote 46 of the 102 nits.
- For approvals with nits, we compared the commit the reviewer approved with the last commit on the branch. The 96 come from 11 of the 16 projects and leave out approvals that were later dismissed.
- Some projects approve in other ways. Kubernetes reviewers approve with [comment commands](https://www.kubernetes.dev/docs/guide/owners/), so GitHub's approval figures run low. Leaving out any one project kept approvals between 22% and 32% for reviews with only nits, and between 9% and 13% for reviews with none.

## FAQ

**What is the full form of "nit" in code review?**

There isn't one. "Nit" is short for "nitpick," not an acronym.

**What do LGTM and PTAL mean?**

LGTM is "looks good to me": the reviewer is happy with the change. PTAL is "please take a look," or "please take another look" after an update.

**Is it rude to leave nits?**

Not by itself. The label is there to say "this one is minor." A long list of them on someone's first pull request can still feel harsh, so pick the ones worth their time.

**Can a nit block a merge?**

The label can't. An unresolved thread can, if the repository [requires every conversation to be resolved](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches) before merging. Reply, then resolve it. Teams differ on [who should resolve a conversation](/blog/resolve-conversation-github).
