CREATE TABLE review_settings (
 user_id uuid PRIMARY KEY REFERENCES users ON DELETE CASCADE,
 secret bytea NOT NULL,
 model text NOT NULL,
 focus text NOT NULL,
 inline_notes boolean NOT NULL,
 drafts boolean NOT NULL
);
CREATE TABLE review_repos (
 repo_id bigint PRIMARY KEY,
 owner_id uuid NOT NULL REFERENCES review_settings(user_id) ON DELETE CASCADE,
 repo text NOT NULL UNIQUE,
 installation bigint NOT NULL,
 status text NOT NULL DEFAULT 'Waiting for first scan'
);
CREATE TABLE reviewed_heads (
 repo_id bigint REFERENCES review_repos ON DELETE CASCADE,
 pr bigint NOT NULL, sha text NOT NULL,
 PRIMARY KEY (repo_id,pr,sha)
);
