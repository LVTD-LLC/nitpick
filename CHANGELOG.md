# Changelog

## 2027-01-02 — Blog: who should resolve a GitHub conversation

- Published a guide to GitHub's "Resolve conversation" button: what it does and doesn't do, who resolves review threads in a sample from 706 popular public repositories, which AI reviewers close their own comments, a rule to copy, and commands that list open or silently resolved threads. The "nit" guide, the AI-generated code guide and the Claude comparison link to it.

## 2027-01-02 — Free tool: GitHub Actions trigger checker

- Added a checker at `/tools/github-actions-trigger-checker`. Paste a workflow and the changed files to see whether GitHub starts it, and which line decides. It runs in the browser and sends nothing to the server. Its answers match GitHub's on 6,504 of 6,582 results from a private test repository, and it says it can't tell for the other 78.
- The page covers mistakes GitHub doesn't report, path patterns that match more or less than they seem to, and counts from 1,589 popular public repositories.
- Added a `/tools` page that lists both free tools. The footer links to it. The stacked pull request guide, the AI-generated code guide and the CODEOWNERS validator link to the new checker.

## 2027-01-01 — Copyright year

- Show the current year automatically in the site footer.

## 2027-01-01 — Blog: CodeRabbit rate limits

- Published a guide to CodeRabbit's "Review limit reached" message: the limits on each plan, the free limits by star count as observed in 1,749 comments, how to use fewer reviews, and how often public pull requests hit the limit.
- Updated the CodeRabbit comparison and the tool roundup: one developer on a personal GitHub account gets $50 of credit a month for private repositories. The comparison also gives the maximum base charge per review. Both link to the guide, and so does the Copilot cost guide.

## 2026-12-31 — Blog: code review instructions

- Published a guide to the instruction files eight AI code reviewers read, how much of each file they use, and whether a pull request can change its own rules. It has a shared setup to copy and counts from 1,740 popular public repositories. The Claude and Codex comparisons, the Copilot cost guide and the code review prompt post link to it.

## 2026-12-30 — Blog: what "approve with nits" means

- The guide to "nit" now explains "approve with nits", with counts of what happened after 96 such approvals and a warning about repositories that dismiss stale approvals. It also answers what the full form of "nit" is. The tool roundup and the code review prompt post link to it.
- Updated the Copilot cost guide and comparison now that organizations pay for members' reviews by default, a change GitHub announced for December 30.

## 2026-12-29 — Blog: GitHub stacked pull requests

- Published a tested guide to GitHub's stacked pull requests: how to create, update and merge a stack, why a review job that uses `GITHUB_BASE_REF` rereads the lower layers, when workflows miss the `stacked` event, and how 403 popular public repositories use stacks. The pull request size guide and the Graphite comparison link to it.

## 2026-12-28 — Blog: what Copilot code review costs

- Published a guide to GitHub Copilot code review costs: how many reviews each plan covers, how to cap spending, the defaults that change on December 30 and January 14, and counts from 3,440 results Copilot posted on public pull requests.
- Corrected the Copilot comparison and the tool roundup: Copilot now gives an approval assessment and can approve pull requests, and Copilot Free can't review pull requests.
- Rechecked Graphite and Qodo prices. The Graphite comparison now mentions GitHub's own stacked pull requests.

## 2026-12-27 — Free tool: CODEOWNERS validator

- Added a CODEOWNERS checker at `/tools/codeowners-validator`. It finds lines GitHub skips and rules that never apply, and shows who owns each path. It runs in the browser and sends nothing to the server.
- The page includes counts from the CODEOWNERS files of 470 public repositories. The footer, the tool roundup and the AI-generated code guide link to it.
- Pageviews and error reports now cover pages under `/tools/`, without anything typed into them.

## 2026-12-26 — Blog: how big a pull request should be

- Published a guide to pull request size with measurements from 8,482 merged pull requests in 13 open source projects, a size guide, and tested Git commands for splitting a large branch. The AI-generated code guide and the open source guide link to it.

## 2026-12-26 — Blog: what "nit" means in code review

- Published a guide to the word "nit" with counts from 11,650 public review comments in 16 open source projects: how often reviewers use it, whether nits hold up an approval, and what they ask for. The Claude Code Review comparison and the AI-generated code guide link to it.
- The homepage links to three guides under the waitlist button.

## 2026-12-25 — Blog: our code review prompts

- Published the two prompts Nitpick runs, with a version to copy into any chat or coding agent, the reason behind the main rules, and how the Codex, PR-Agent, Claude Code security review and Open Code Review prompts differ. The open source guide and the AI-generated code guide link to it.
- Prompt text in posts wraps on narrow screens instead of scrolling sideways.
- The README now says inline comments are on by default.

## 2026-12-24 — Waitlist measurement

- Count completed waitlist requests with one analytics event that carries no email address or other form data. The waitlist page now records pageviews like the other public pages.

## 2026-12-24 — Blog: Codex code review and corrected competitor prices

- Published a comparison with Codex code review: which ChatGPT plans include it, how GitHub reviews count, how to turn it on, and what its GitHub App can access. The tool roundup now covers nine tools.
- Corrected facts that changed at the source: Greptile no longer has a free Starter plan, Cursor is now called Grok Build and new customers need its $30 plan for Bugbot, and CodeRabbit reviews public repositories for free.
- Posts can show an "Updated" date. Structured data and the sitemap use it too.

## 2026-12-23 — Simpler app design

- Signed-in navigation now has three entries: Repositories, Agent setup and Settings.
- Repositories show the latest score as a labelled badge. Click a row to request a review, change its trigger or models, or disconnect it.
- Setup shows where you are (model, GitHub, repositories) with one main action per screen. An empty dashboard lists the same steps.
- Review preferences are the first section of Settings, with each option explained next to its checkbox.
- Confirmations and errors now look different, and every form field, button and card shares one style in light and dark themes.
- Instrument Sans and IBM Plex Mono are now served by the app. They were named in the stylesheet but never loaded, so pages fell back to system fonts.

## 2026-12-23 — Blog: Claude Code Review comparison

- Published a comparison with Claude Code Review: what it costs, how it differs from `/code-review` and ultrareview, why its check never fails, and what each GitHub App can access. The tool roundup now covers eight tools.

## 2026-12-22 — Nitpick v0.4.1 (runner)

- Published the free verifier fix for the standalone runner. Version 0.4.0 fails on its default settings; upgrade or set `NITPICK_VERIFIER_MODEL=""`.

## 2026-12-22 — Blog: reviewing AI-generated code

- Published a guide to reviewing AI-generated code: six checks with commands and real output from a sample pull request with four planted mistakes. The tool roundup and open source guide link to it.

## 2026-12-22 — Default free verifier

- Use free Nemotron 3.5 Super VL for both review passes. OpenRouter no longer offers Meta Muse Ember 1.1 for free, so the second pass failed. Saved settings that used it now use the free Nemotron model. No account moves to a paid model.
- The second pass on this model now reasons before answering and may take up to 90 seconds. Without that it reported defects in clean code.

- Enable production PostHog pageviews on public pages and Sentry error reporting via deployment secrets, without session replay, logs or tracing.

## 2026-12-22 — Blog: open source reviewers and waitlist links

- Published a sourced comparison of six open source AI code reviewers, covering licenses, hosting, where code goes and fork pull requests after GitHub's December 2 change. Blog posts now send readers to the hosted beta waitlist or the MIT runner instead of direct sign-up.
- Blog tables scroll sideways on narrow screens instead of breaking words to fit.

## 2026-12-17 — GitHub link

- Link to the public Nitpick repository from the navbar and shorten the homepage introduction.

## 2026-12-17 — Single-screen homepage

- Lead with the second review pass, hosted agent and OpenRouter model choice. Keep Blog in the footer only.

## 2026-12-17 — Small screens

- Wrap footer links so the beta pages fit 320px screens.

## 2026-12-17 — Hosted beta waitlist

- Lead with free GitHub reviews and show how the review agent checks findings. Collect requests for personal invitations with Turnstile, duplicate protection and separate Slack and email alerts. Direct signup remains available.

## 2026-12-16 — Evidence-based scoring

- Reviews without actionable findings now score 5/5, even when the model suggests a speculative deduction.

## 2026-12-15 — Repository dashboard

- Signed-in visitors land on one dashboard, ordered by latest published GitHub review. Manage triggers and model overrides per repository, account defaults in Settings, and agent setup in the user menu. New GitHub publications record time, score and available cost in Postgres.

## 2026-12-15 — Blog: AI code review comparisons

- Turned on the blog with Markdown tables. Published a roundup of AI code review tools and comparisons with CodeRabbit, Greptile, Cursor Bugbot, GitHub Copilot code review, Qodo and Graphite. Competitor prices were checked against vendor pages on 2026-12-15.

## 2026-12-15 — GitHub-first setup

- Direct OpenRouter requests identify Nitpick (https://nitpick.sh) for attribution across hosted reviews and the standalone runner.
- Operators can cover GitHub reviews on two free models. Confirm preselected repositories in batches of 50. Custom models and local diffs require a personal key.

## 2026-12-13 — Background GitHub setup

- Repository selection now returns immediately. Track verification on the Reviews page, leave and return, or retry a failed selection without reselecting repositories while the GitHub grant is valid.

## 2026-12-13 — GitHub repository setup

- Verify selected repositories in parallel with a limit of eight at once. Slow checks now stop before saving and show how to retry instead of leaving setup waiting on GitHub.

## 2026-12-13 — Nitpick v0.4.0 (runner)

- Documented hosted and standalone reviews, added a review preview, agent guidance and a pinned self-hosting walkthrough for the MIT CLI. No server behavior changes.

## 2026-12-13 — Separate review and verification models

- GitHub reviews now look near changed lines and check nearby callers and tests within the existing six-excerpt and two-model-call limits.
- Choose models independently through Preferences, MCP and the source CLI. New free connections use Nemotron 3.5 Super VL and Muse Ember 1.1. Existing accounts keep their existing provider for both passes.

## 2026-12-13 — Stable deployment image

- Build the GHCR package configured in Kamal even if the GitHub repository changes name.

## 2026-12-13 — One review engine

- Ship the MIT standalone PR and hosted diff CLI from this repository and serve its source from the homepage. Both paths use the same review engine; legacy background hooks are not included.

## 2026-12-13 — Review triggers

- Choose automatic or manual reviews by default, override individual repositories, and request a PR review from the dashboard, MCP or a signed GitHub issue comment event.

## 2026-12-13 — Verification verdicts

- Request a per-finding confirmation flag and reject explicit opening dismissals observed on a corrected function.

## 2026-12-13 — Actionable inline findings

- Suppress explicit no-defect verdicts rather than posting verification notes as bugs.

## 2026-12-13 — Living PR summaries and reference docs

- Update one GitHub comment per PR with the latest score, count and optional reported costs. Keep inline feedback separate. Add upstream context and publishing preferences to the dashboard and MCP, and link to the self-hosted runner.

## 2026-12-13 — Repository selection and review quality

- Select or clear filtered repositories in batches of up to 50. Preserve code brackets in GitHub reviews and ask both passes to distinguish reproducible failures from API preferences.

## 2026-12-13 — GitHub authorization and PR events

- Add session-bound GitHub browser authorization and signed pull request webhooks with durable, deduplicated processing. Preserve Device Flow and polling fallback.

## 2026-12-13 — Guided connections and agent tools

- Separate model choice, GitHub authorization and repository confirmation. Add OpenRouter PKCE, GitHub device approval, repository admin checks and remote MCP review tools. No owner file for new setups.

## 2026-12-12 — Guided review setup

- Show the next action after signup, link directly to GitHub installation and OpenRouter, provide a downloadable ownership file and surface repository scan status on the dashboard.

## 2026-12-12 — Email verification

- Separate the verify and resend buttons and group the code field with its label and instructions.

## 2026-12-12 — Hosted site and deployment

- Default to the light Nitpick site design while preserving explicit theme choices. Replace CapRover delivery with Kamal on prod-1, including Postgres 18, Mailgun and Turnstile.

## 2026-12-12 — Review navigation and identity

- Restore the Nitpick robot and favicon, correct social titles, link repository PRs and retain the latest score between checks. Health probes follow the configured port.

## 2026-12-12 — Repository context and verification

- Review GitHub patches with up to six read-only base revision excerpts and a second pass to check findings. Share the review engine with the self-hosted runner.


## 2026-12-12 — Hosted review preview

- ShipRust accounts, encrypted OpenRouter settings, GitHub App repository connection and automatic pull request reviews.
- Shared score and findings API for the Nitpick CLI. Free models never fall back to paid routes.
