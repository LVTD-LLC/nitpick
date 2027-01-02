+++
title = "How to review AI-generated code: six checks you can run"
slug = "review-ai-generated-code"
description = "Six checks for reviewing AI-generated code, with commands and real output from a sample pull request that passed its tests and was still wrong."
author = "Nitpick team"
date = "2026-12-22"
+++

To review AI-generated code, check the tests before you trust them. A coding agent often writes the code and its tests in the same pull request, so a green run can mean only that the two agree with each other.

Here's the order we suggest:

1. Compare the changed files with the task.
2. Look for tests that were loosened, skipped or deleted.
3. Run the old tests against the new code. They should pass.
4. Run the new tests against the old code. At least one should fail.
5. Break an important line on purpose. A test should fail.
6. Search for code the agent wrote twice.

Then read the main path yourself, with the original request next to you.

## The pull request we'll review

We make [Nitpick](/), an AI code reviewer, but you don't need it for any of this. You need Git and a test command.

The example is a small Python shop. The task was: "Expired coupons still work. Ignore them. A coupon is valid through its last day." We wrote the pull request ourselves and planted four mistakes that are easy to miss in a diff. It isn't output from a particular agent.

This is the new code:

```python
def discount_cents(total, percent):
    return round(total * percent / 100)


def apply_coupon(total, coupon, today):
    """Return the new total in cents."""
    if today >= coupon["last_day"]:
        return total
    if total < coupon["minimum"]:
        return total
    return total - discount_cents(total, coupon["percent"])
```

And this is the test run:

```text
.....                                                [100%]
5 passed in 0.02s
```

It looks finished. All four mistakes are still in there.

We ran every command below on December 22, 2026, with Python 3.14 and pytest 9.2, and trimmed the longer output. Start from a clean checkout of the pull request branch, and swap in your own folders and test command:

```sh
base=$(git merge-base origin/main HEAD)
```

**These checks run the pull request's code.** If it comes from someone you don't know, use a throwaway container with no credentials in it.

## 1. Compare the changed files with the task

```sh
git diff --stat "$base" HEAD
```

```text
 shop/coupons.py       |  7 +++++--
 tests/test_coupons.py | 10 +++++++++-
```

Two files for a coupon fix is about right. Slow down if you see CI workflows, lockfiles, test settings or folders the task never mentioned. On GitHub, a CODEOWNERS file can ask the right person whenever those files change. Our [CODEOWNERS validator](/tools/codeowners-validator) shows who owns a path before you rely on it.

Look up any new package before you install it. In a [study of 16 models](https://arxiv.org/abs/2406.10279) last revised in March 2025, an average of at least 5.2% of the packages suggested by commercial models didn't exist. Newer models may do better, but an attacker can register an invented name, so a package that exists still needs a look.

This check is easier when the task names its limits. [Djass's guide to AI-assisted development](https://djass.dev/docs/workflows/ai-assisted-development/) suggests giving the agent the files to touch and the non-goals up front. Those two lists are also what you review against.

## 2. Look for tests that got easier to pass

```sh
git diff "$base" HEAD -- tests |
  grep -E '^-.*(assert|def test_)|^\+.*(skip|xfail)'
```

```text
-    assert apply_coupon(1005, COUPON, TODAY) == 904
```

That pattern is for Python and pytest, so adjust it for your language. It also won't catch tests that were commented out or excluded in a config file.

Here, an exact assertion is gone. The replacement in the diff is `in (904, 905)`, so the test now accepts two answers. **That's mistake one.**

This isn't only a human habit. In June 2025, [METR reported](https://metr.org/blog/2025-06-05-recent-reward-hacking/) that recent models had modified tests or scoring code to get a higher score in its evaluations. That doesn't tell you how often it happens in everyday pull requests, but it's cheap to check.

## 3. Run the old tests against the new code

Put the old tests back for a moment:

```sh
git checkout "$base" -- tests
pytest -q
git checkout HEAD -- tests
```

```text
E   AssertionError: assert 905 == 904
1 failed, 2 passed in 0.01s
```

The new code charges a cent more than the old code on a $10.05 order. Nobody asked for that. The edited test was hiding it.

An old test can also fail because the task meant to change that behavior. Then the pull request should say so. Test files added by the pull request stay in place during this check, so look only at failures in tests that existed before.

## 4. Run the new tests against the old code

Now do the opposite. Keep the new tests and put the old code back:

```sh
git checkout "$base" -- shop
pytest -q -rA --tb=no
git checkout HEAD -- shop
```

```text
PASSED tests/test_coupons.py::test_takes_percent_off
PASSED tests/test_coupons.py::test_half_a_cent_rounds_up
PASSED tests/test_coupons.py::test_ignores_small_orders
PASSED tests/test_coupons.py::test_expired_coupon_on_small_order
FAILED tests/test_coupons.py::test_expired_coupon_is_ignored
```

The pull request added two tests. One fails on the old code, which is what you want: it catches the bug. The other, `test_expired_coupon_on_small_order`, passes with or without the fix. The order is too small for any coupon, so the expiry date never matters. **That's mistake two.** The test looks like coverage and proves nothing about the change.

GitHub's [guide to agent pull requests](https://github.blog/ai-and-ml/generative-ai/agent-pull-requests-are-everywhere-heres-how-to-review-them/) asks for the same evidence: a new test that fails on the old behavior.

Read the failure, too. An import error only shows that a function is new. You want a failed assertion.

After checks 3 and 4, run `git status --short`. It should print nothing. If the pull request deleted files, this swap can bring them back. In that case `git reset --hard` returns you to the clean checkout you started from.

## 5. Break an important line on purpose

Pick the condition that matters most and change it. Here that's the expiry check. You can edit the file by hand, or on Linux:

```sh
sed -i 's/today >=/today >/' shop/coupons.py
pytest -q
git checkout HEAD -- shop/coupons.py
```

```text
.....                                                [100%]
5 passed in 0.06s
```

Two different rules, and the tests accept both. So no test covers the last day itself. We tried it: on December 31, a $20.00 order with a 10% coupon that's valid through December 31 costs $20.00. It should cost $18.00. **That's mistake three**, and it's the bug a customer would report.

This is called mutation testing, and tools can do it for you. We ran [mutmut](https://github.com/boxed/mutmut) 3.10 on the same branch. It found the expiry gap, plus one we hadn't planted: no test covers an order of exactly the minimum amount.

You don't need to run it on the whole codebase. [Google's published approach](https://research.google/pubs/practical-mutation-testing-at-scale-a-view-from-google/) mutates only the changed code, during code review.

## 6. Search for code the agent wrote twice

The pull request adds a helper called `discount_cents`. Search for its key words:

```sh
git grep -nE 'def .*(percent|discount)' -- shop
```

```text
shop/coupons.py:1:def discount_cents(total, percent):
shop/money.py:1:def percent_of(cents, percent):
```

The shop already had `percent_of`, which rounds half a cent up. The new helper uses Python's `round`, which sends an exact half to the nearest even number. **That's mistake four**, and it's where the extra cent in check 3 came from. With a 10% coupon, the two helpers disagree on 50 of the 1,000 order totals from $10.00 to $19.99.

This one is common enough to have been studied. A [January 2026 paper on AI-generated pull requests](https://arxiv.org/abs/2601.21276) found that agents often miss chances to reuse code, while reviewers were more neutral or positive about their pull requests than about human ones. Its detailed redundancy analysis covered one Python repository, so treat it as a warning, not a rate for your codebase.

## Then read what the tests can't tell you

After six checks you know what the tests are worth. You still don't know if the code does what was asked.

Take one real input and follow it from start to finish. Ask what happens at the edges: zero, empty, the last day, the largest value, a user without permission. Then reread the request. "Valid through its last day" settles the `>=` question in seconds, but only if you have that sentence in front of you.

We fixed the code by using `percent_of` and changing the check to `today > coupon["last_day"]`. Then we restored the exact assertion and added a test for the last day. All six tests passed, the three original tests passed unchanged, and breaking the expiry line now made a test fail.

Two of those tests still pass on the old code. The last-day test should, because it guards a rule that already worked. The small-order test is harmless, so we left it in, but we wouldn't count it as evidence for the fix.

When you write up what you found, keep the must-fix bugs apart from the [nits](/blog/what-does-nit-mean-in-code-review), so the author knows what blocks the merge. If the author is an agent, decide first [who may resolve a review conversation](/blog/resolve-conversation-github).

## What to automate and what to keep

| Check | Good fit for CI | Needs a person when |
| --- | --- | --- |
| **1. Changed files** | Flag edits to workflows, lockfiles and test settings | The change is flagged |
| **2. Easier tests** | Flag removed assertions and new skips | Any test got weaker |
| **3. Old tests, new code** | Yes | Behavior was meant to change |
| **4. New tests, old code** | Yes, for bug fixes | Every new test passes on the old code |
| **5. Broken line** | Yes, with a mutation tool on changed files | A change survives in code that matters |
| **6. Duplicate code** | Partly | Two helpers look alike but behave differently |
| **Reading against the request** | No | Always |

An AI reviewer fits beside these checks, not in place of them. It can read every diff and point at lines like that `>=` before a person opens the pull request. Nitpick has one model propose findings and a second pass check them against the code. It never runs your code, so it can't do checks 3, 4 or 5 for you. It can also miss bugs.

If you want that first read on GitHub, [join the Nitpick waitlist](/waitlist). The hosted beta is free and opens by invitation. To try a reviewer today, compare the [open source tools you can run yourself](/blog/open-source-ai-code-review) or the [hosted AI code review tools](/blog/best-ai-code-review-tools).

## FAQ

**Can the same AI review the code it wrote?**

It can, and it may catch slips. But if it misread the request, it can make the same mistake again in the review. Start a fresh session or use a different model, and give it the original request along with the diff. Our [AI code review prompt](/blog/ai-code-review-prompt) is ready to paste. Keep a person on the final decision.

**Can I approve a pull request that Copilot wrote for me?**

You can, but it may not be enough to merge. [GitHub's docs](https://docs.github.com/en/copilot/how-tos/copilot-on-github/use-copilot-agents/review-copilot-output) say your approval of a Copilot pull request doesn't count toward required approvals, so another person has to approve it. By default, Actions workflows also wait for someone to approve them when Copilot pushes. Check that your tests ran at all. If they didn't, our [GitHub Actions trigger checker](/tools/github-actions-trigger-checker) shows which line of the workflow stopped them.

**What if the pull request is too big for this?**

Ask for a smaller one, or [split it without redoing the work](/blog/pull-request-size). GitHub's guide suggests doing that when you can't describe the purpose in one sentence. Split it by behavior and run these checks on each part.

**Do I need all six checks every time?**

No. For a typo or a docs change, check 1 is enough. For a bug fix, do at least 2, 3 and 4. Add 5 when the code handles money, permissions or data you can't get back.
