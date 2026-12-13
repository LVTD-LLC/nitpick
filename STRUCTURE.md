# Where changes belong

- `app/src/reviews.rs`: account settings, review UI and orchestration. Under `app/src/reviews/`, `link.rs` and `oauth.rs` verify GitHub access; `provider.rs` connects OpenRouter; `webhook.rs` receives events; `github.rs` runs PR work; `github/summary.rs` owns sticky comments and totals; `tools.rs` exposes review tools.
- `app/cli/src/runner/engine.rs`: shared patch, context, model and finding logic. `reference.rs` beside it owns upstream lookup. Keep CLI orchestration in `app/cli/src/runner.rs`, Pi in `runner/pi.rs` and hosted requests in `app/cli/src/hosted.rs`. Update the explicit public archive list in `app/build.rs` for new runner files.
- `app/src/routes.rs`, `app/src/views/` and `app/assets/`: HTTP, Maud and browser assets. `crates/core/` and `crates/auth/` are reusable infrastructure, not review policy.
- `migrations/` and `.sqlx/`: schema and offline query metadata. `app/tests/app.rs` exercises the router against Postgres. Put pure logic tests beside the code.
