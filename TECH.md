# Integration contracts

Rust, Axum, Maud and SQLx. Default features live in app/Cargo.toml. The Dockerfile builds the server and embeds the CLI source archive. Keep the runner independently buildable from its release tarball.

- Use checked SQLx macros. Append migrations, never edit applied ones. Update the latest-version assertion in app/tests/app.rs. Against a migrated **development** database with SQLX_OFFLINE unset, run `cargo sqlx prepare --workspace` and commit .sqlx changes.
- Verify webhook HMAC over the original bytes. Installation redirects aren't proof of admin rights. Recheck numeric identities, current head and trigger mode before claiming work. Polling and events must share per-head deduplication. Never blindly replay a possibly successful post.
- GitHub PRs: skip forks, incomplete patches, more than 100 files or patches over 100 KB. The verifier sees the draft as untrusted input. Keep only supported findings on added lines. Test changed heads, empty results and failures as well as happy paths.
- Keep upstream lookups allowlisted and bounded. No repository-derived URLs or source in search queries. Missing references must not fail the review.
- Use [operator notes](SELF_HOSTING.md#service-operators) for credentials. Keep .env.example value-free for secrets. Main CI gates the Kamal deploy in .github/workflows/deploy.yml when DEPLOY_ENABLED is true. Verify /healthz and x-deployment-revision, not just a successful build.
