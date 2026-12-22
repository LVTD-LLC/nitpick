# What a review should do

A maintainer deciding whether to merge needs a concrete failure, not a second style checker. Show a valid input, what goes wrong and where to fix it. Drop speculative findings. Score 5/5 when no confirmed findings remain. Every lower score needs a concrete finding, inline or in the summary. The 1–5 score is advisory, never permission to merge.

- Hosted: install and authorize GitHub, then confirm preselected repositories (up to 50 at a time). When the operator enables free GitHub reviews, only the pinned free model may use the shared key. Custom models and hosted diff requests require a personal key. Without a shared key, connect OpenRouter first. Dashboard selections are verified in the background. The batch connects only when every check passes. Users can return to GitHub setup for progress or retry while the grant is valid. Installation alone grants no Nitpick account ownership. Automatic includes eligible existing PRs; manual waits for a request. The dashboard lists repositories by most recent published review, undated last. Account settings apply to all repositories unless a trigger, reviewer or verifier is overridden in repository settings. Clear a model field to inherit again.
- Standalone: one open same-repo PR per invocation. JSON first; only an explicit `--post` publishes. No Nitpick account or hosted-service dependency for this path.
- Before a PR: MCP `review_diff` and the hosted CLI send a diff, not a full PR context. Ask before transmitting it.

A useful first session ends with one understandable review on a repository the user chose. A push should update the sticky summary without duplicate reviews. Don't add a silent paid fallback, execute patch code or auto-merge.

The hosted beta at nitpick.sh uses a Turnstile-protected waitlist. Direct signup remains available by URL for personal invitations. Other hosts retain direct signup and do not send waitlist alerts.
