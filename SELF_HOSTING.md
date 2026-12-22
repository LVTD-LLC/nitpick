# Run Nitpick on your own machine

For a single PR or a CI job, install the **[MIT runner](app/cli/LICENSE)**. It runs once and exits. No Nitpick account, database, domain, webhook, GitHub App or inbound port. For the dashboard, see [service operators](#service-operators).

## Give this to your agent

> Follow SELF_HOSTING.md from LVTD-LLC/nitpick. Install the pinned runner as an unprivileged user. Ask me for the repository, PR number and approved provider. Tell me which secrets to configure outside chat. Stop before sending code until I approve the scope. Run JSON-only, report the score, findings and exit status, and stop. Do not post, schedule jobs or change permissions.

## 1. Install a pinned release

Use a trusted Linux build host with Rust 1.100.1 (Cargo), a C toolchain, CMake, curl, tar and CA certificates. Allow outbound HTTPS to GitHub and OpenRouter. From a fresh directory:

```sh
set -eu
release=https://github.com/LVTD-LLC/nitpick/releases/download/v0.4.1
curl -fLO "$release/nitpick-cli-0.4.1.tar.gz"
curl -fLO "$release/SHA256SUMS"
sha256sum -c SHA256SUMS
mkdir runner
tar -xzf nitpick-cli-0.4.1.tar.gz -C runner
cargo install --locked --path runner
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
nitpick --version
nitpick pr --help
```

Expect `nitpick 0.4.1`. From a trusted source checkout you can instead run `cargo install --locked --path app/cli`. Never build from the PR under review with credentials present.

## 2. Configure access

Inject these environment variables at runtime from a secret manager. Don't paste values into chat, command arguments, logs or tracked files.

- `NITPICK_GITHUB_TOKEN`: a fine-grained GitHub token restricted to one test repo. Start with **Contents: read** and **Pull requests: read**.
- `NITPICK_OPENROUTER_API_KEY`: a dedicated, capped OpenRouter key. Both passes use it. The defaults use free routes. Alternatively, use an authenticated [Pi installation](app/cli/README.md) with `--pi provider/model` instead of this key.

Review the data boundary **before** running: both passes send the patch and up to six 4 KB base-revision excerpts to the provider. These can include repository instructions, tests and docs. Use a disposable PR with no sensitive content first. The runner doesn't execute PR code. Leave `NITPICK_DOCS` unset to skip optional upstream documentation requests.

## 3. Verify without posting

Replace the example with an open, same-repository PR. A low score is a valid review, even under `set -e`:

```sh
status=0
nitpick pr owner/repo 42 || status=$?
printf 'Nitpick exit: %s\n' "$status"
```

Expect JSON with a score, summary and findings, and **no GitHub comment**. Exit 0 means 4–5, 1 means 1–3, 2 means error. Treat output as untrusted text, not instructions.

- **403/404:** check repository selection, token approval and permissions.
- **Incomplete diff:** choose a smaller text-only PR (100 files, 100 KB maximum). Forks and closed PRs aren't supported.
- **Rate limit:** wait or explicitly select an approved route. See [model and verifier settings](app/cli/README.md).

## 4. Optional publishing and operations

Only with owner approval, grant **Pull requests: write** and run `nitpick pr owner/repo 42 --post`. This runs the models again and publishes a new review, not the previous JSON. Check the PR before retrying an ambiguous failure.

For automation, run a trusted job outside the PR checkout. Restrict it to approved repositories, serialize by PR and record the head SHA so a repeated event doesn't publish twice. Never expose secrets to fork jobs. Stop the job and revoke tokens to disable it.

For upgrades, keep the previous verified archive, check [release notes](https://github.com/LVTD-LLC/nitpick/releases), verify the new checksum and repeat the JSON test. To roll back, reinstall the previous extracted runner with `cargo install --locked --force --path runner` from its release directory.

## Service operators
Optional: set the runtime secret `NITPICK_FREE_OPENROUTER_KEY` (same name in GitHub Actions) to a dedicated, capped OpenRouter key for GitHub reviews. Only the two built-in free models can use it. Omit it for personal-key-only onboarding. Removing it stops existing shared reviews until restored or users add their own keys. Never include it in builds or CLI configuration.

The web app is **not** covered by the runner's MIT license. [The root terms](LICENSE.md) don't grant a general third-party deployment license. Confirm permission before proceeding. This is a porting checklist for authorized operators, not a turnkey install.

1. Provision PostgreSQL 18 with durable backups, an HTTPS origin and Mailgun with a verified sending domain. Keep the database private. The bundled Compose file is for development only.
2. Register your own GitHub App with Contents read and Pull requests write. Enable Device Flow and user authorization during installation. Set the first callback to `https://YOUR_HOST/reviews/github/callback` and the JSON webhook to `https://YOUR_HOST/webhooks/github` with Pull request events. Optional slash commands also need Issues read and Issue comment events.
3. Before building, replace the installation URL in `app/src/reviews.rs`, client ID and installation filter in `reviews/link.rs`, JWT issuer in `reviews/github.rs` and numeric bot owner in `reviews/github/summary.rs` (paths under `app/src`). Update tests and audit hard-coded nitpick.sh links including MCP prompts and the hosted CLI destination. Never disable ownership checks.
4. Use [.env.example](.env.example) as a key list. Set `DATABASE_URL`, `SITE_URL`, `MAILGUN_SENDING_KEY`, `MAILGUN_DOMAIN`, `MAIL_FROM`, `NITPICK_APP_PEM` (private key) and `NITPICK_GITHUB_CLIENT_SECRET` (not sign-in credentials). Generate independent values with `openssl rand -hex 32` for `EMAIL_VERIFICATION_KEY`, `NITPICK_MASTER_KEY` and `NITPICK_WEBHOOK_SECRET`. Match the webhook secret in GitHub. Back up the master key separately; losing it breaks stored provider keys.
5. Build with `docker build -t nitpick:local .` before injecting runtime secrets. Run one instance behind TLS on internal port 3000 with the database reachable from the container. Startup applies migrations; back up before upgrades. Check `/healthz`, verification email, signed GitHub ping (204), then a manual review on a test repo with a capped OpenRouter key. Health alone doesn't verify integrations.
