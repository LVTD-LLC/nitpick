-- Only keep the short-lived challenge and the repository choices, not GitHub user tokens.
CREATE TABLE review_link (
 user_id uuid PRIMARY KEY REFERENCES review_settings ON DELETE CASCADE,
 challenge bytea,
 display_code text,
 poll_after timestamptz NOT NULL DEFAULT now(),
 expires_at timestamptz NOT NULL,
 choices jsonb,
 github_id bigint,
 login text
);
ALTER TABLE review_repos ADD COLUMN github_id bigint, ADD COLUMN github_login text;
CREATE TABLE provider_link (
 user_id uuid PRIMARY KEY REFERENCES users ON DELETE CASCADE,
 verifier bytea NOT NULL,
 model text NOT NULL,
 expires_at timestamptz NOT NULL
);
