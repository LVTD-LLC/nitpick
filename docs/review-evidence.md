# Does repository context change the verdict?

Run the offline retrieval checks with `cargo test --locked --manifest-path app/cli/Cargo.toml evidence`.
For a live comparison set NITPICK_OPENROUTER_API_KEY privately and run:

    cargo test --locked --manifest-path app/cli/Cargo.toml caller_ablation -- --ignored --nocapture

Only synthetic data goes to the two default free routes. Set NITPICK_CASE to
baseline, regression or clean to repeat one pair of calls after provider throttling.
Inspect the actual findings as well as the assertions. The same label change
should get no speculative comment without a consumer; a badge indexing the old
key should fail for true with KeyError on 'running'; a consumer already using
'running' should get no comment. A single run tests the mechanism, not general
model quality. Keep clean controls when adding languages and model pairs.

## Revisit Graphify

In an isolated code-only Graphify 0.9.129 experiment the Python badge → status_label
edge was present, but the bounded local lookup found the same caller. A separate
24-file Rust sample showed a useful cross-file review call and a missed closure
reference. Do not treat absence of an edge as proof of safety. No graph runtime,
repository checkout, or PR execution in the hosted worker.

Re-evaluate with cross-package calls, aliases, and same-named unrelated functions.
Compare matched PRs and clean controls, holding prompts, models, two calls and
six excerpts fixed. Track confirmed defects, false comments on clean changes,
input tokens and p95 latency. Adopt a per-revision index only if it finds more
real defects without adding false comments across several model pairs.
