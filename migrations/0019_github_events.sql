-- One pending browser authorization per account, single-use and session-bound.
CREATE TABLE review_oauth (
 user_id uuid PRIMARY KEY REFERENCES review_settings ON DELETE CASCADE,
 token_hash bytea NOT NULL,
 verifier bytea NOT NULL,
 expires_at timestamptz NOT NULL
);
-- One delivery per PR head, independent of GitHub delivery retries. No payloads.
CREATE TABLE review_events (
 repo_id bigint NOT NULL REFERENCES review_repos ON DELETE CASCADE,
 pr bigint NOT NULL,
 sha text NOT NULL,
 due_at timestamptz NOT NULL DEFAULT now(),
 attempts integer NOT NULL DEFAULT 0,
 PRIMARY KEY (repo_id,pr,sha)
);
CREATE INDEX review_event_due ON review_events(due_at);
