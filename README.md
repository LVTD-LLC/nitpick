<p align="center"><img src="app/assets/logo.png" width="72" alt=""></p>
<h1 align="center">Nitpick</h1>
<p align="center"><strong>AI code review for GitHub pull requests</strong><br>
A merge safety score, the lines worth checking, and a suggested fix.</p>
<p align="center">
  <a href="https://nitpick.sh/sign-up"><strong>Try Nitpick</strong></a> ·
  <a href="SELF_HOSTING.md">Run it yourself</a> ·
  <a href="app/cli/README.md">CLI</a> ·
  <a href="https://github.com/LVTD-LLC/nitpick/releases">Releases</a>
</p>

<p align="center"><img src="docs/review.png" width="608" alt="Example review: 2/5. A checkout retry could charge twice. Reuse the same payment ID across attempts."></p>

## What happens when you push?

One model reads the patch and nearby code. A second pass checks the proposed findings against that evidence. Pick a different model for each pass or use the same one twice.

Nitpick updates one summary as you push fixes, so you can see which commit it reviewed without scrolling through old reports. Inline comments give line-by-line feedback and are on by default. Turn them off to keep everything in the summary.

## Try it on one PR

1. [Create an account](https://nitpick.sh/sign-up) and install Nitpick on GitHub.
2. Confirm GitHub access. Uncheck any repositories you want to skip, then choose **Continue**.
3. **Automatic** reviews eligible open PRs and new commits. For just one PR, select **Manual** before continuing, then use **Review now**.

Prefer the terminal? The [MIT runner](SELF_HOSTING.md) works without a Nitpick account. Once configured, `nitpick pr owner/repo 42` prints JSON without posting to GitHub.

## Questions

**Does a 5/5 mean I can merge?**

It means the reviewer found little risk. It can miss bugs. Keep your tests and human review.

**Where does my code go?**

Both passes receive the patch and selected context through your model provider. Running the CLI yourself skips the Nitpick service, not the model calls. Check for secrets first.

**What does a review cost?**

Default GitHub reviews use shared free models. For other models, add your own OpenRouter key in Preferences. Your provider may charge for those calls. Free models have rate limits; Nitpick won't switch to a paid model when they run out. You can show reported costs on the PR, where anyone who can read the PR can see them.

**Can my coding agent use it before I open a PR?**

Yes. Add a personal OpenRouter key in Preferences. Connect an OAuth-capable MCP client to `https://nitpick.sh/mcp` and ask it to review a sanitized diff with `review_diff`. Or use [`nitpick hosted --base origin/main`](app/cli/README.md) for committed changes on your branch.

**What's self-hostable?**

The [standalone runner](app/cli/LICENSE) is MIT licensed. The dashboard and GitHub App service use [separate terms](LICENSE.md). See the [self-hosting guide](SELF_HOSTING.md) before deploying.
