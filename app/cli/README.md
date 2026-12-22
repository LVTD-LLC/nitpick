# Nitpick CLI

Build with Rust 1.100.1: `cargo install --locked --path .`

## Self-hosted PR runner

Set `NITPICK_DOCS=1` to enrich PR reviews with up to two 1.8 KB upstream excerpts. Nitpick matches added API calls locally and downloads fixed files from raw.githubusercontent.com, without sending code, credentials or search queries. GitHub can observe your IP and requested documentation topics. No search key or extra model calls; paid input tokens still apply. Coverage is selective, not version discovery. Failures fall back to repository context. Default off.

Run on a server you control, from a trusted checkout of Nitpick, not the pull request. No Nitpick account or hosted service is required. Set `NITPICK_GITHUB_TOKEN` (repository-scoped Contents read and Pull requests read, or write for publishing), `NITPICK_OPENROUTER_API_KEY`, and optionally `NITPICK_MODEL` and `NITPICK_FOCUS`. Never pass secrets as command arguments.

```sh
nitpick pr owner/repo 42         # JSON only
nitpick pr owner/repo 42 --post  # new review on GitHub (also runs the model)
```

Each invocation reviews one open same-repository PR and makes up to two model calls: propose, then check against evidence. Use a capped key. Defaults to free Nemotron 3.5 Super VL for both; its second pass can take up to 90 seconds. Version 0.4.0 still defaults to Meta Muse Ember 1.1 for verification, which OpenRouter no longer offers for free, so set `NITPICK_VERIFIER_MODEL=""` there. Set `NITPICK_VERIFIER_MODEL` to an OpenRouter ID or an empty string to reuse the reviewer. Custom reviewers default to reuse. Both models receive the patch and context; free routes can be rate limited and never fall back to paid models. Exit 0 for 4–5, 1 for 1–3, 2 on error. Deduplicate head SHAs in your scheduler before using --post.

Direct OpenRouter calls identify the app as Nitpick (https://nitpick.sh). The runner sends the patch (100 KB, 100 files max) plus up to six 4 KB excerpts from the base revision to OpenRouter. It prioritizes .nitpick/review.md, AGENTS.md, related docs and tests, then changed source near the first hunk, likely callers and README. It can read up to ten candidate blobs from GitHub within 15 seconds. When there are more than six useful candidates, the draft sees four and the verifier gets up to two more based on names in the draft. This is a best-effort match, not a complete dependency graph. It never checks out or executes PR code. If context is unavailable it uses only the patch. Check the content for sensitive material first. No hosted dashboard or subscription token is involved.

### Use a locally authenticated Pi model

On Linux or macOS with Pi 1.10 installed and authenticated, use `nitpick pr owner/repo 42 --pi provider/model` instead of setting an OpenRouter key in Nitpick. Choose an exact model from your Pi installation. Use a provider and plan that permit this use. The CLI does not need or upload your Pi login; the selected provider still receives review content. Use a dedicated local OS account with a trusted Pi configuration. The Pi child receives HOME and PATH, not your GitHub token or API-key environment variables. Tools, extensions, MCP, automatic context, skills and session storage are switched off. Review material comes from Nitpick, not arbitrary tools. Optionally set `NITPICK_PI_VERIFIER_MODEL` to a second Pi model. Two invocations per review, each with a two-minute timeout. Try JSON output before enabling --post.
## Hosted reviews (preview)

Create a personal API token in Nitpick settings, configure OpenRouter in the dashboard and export `NITPICK_TOKEN` through your secret manager. Requires the hosted reviews endpoint to be deployed.

- `nitpick hosted` sends tracked staged and unstaged changes against HEAD.
- `nitpick hosted --base origin/main` sends committed branch changes since the merge base.

Inspect the diff for secrets first: it goes to nitpick.sh and your configured OpenRouter model. No untracked files, hooks or repository context. JSON on stdout; exit 0 for 4–5, 1 for 1–3, 2 on error.
