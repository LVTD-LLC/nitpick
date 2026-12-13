ALTER TABLE review_settings
    ADD COLUMN sticky boolean NOT NULL DEFAULT true,
    ADD COLUMN show_cost boolean NOT NULL DEFAULT true,
    ADD COLUMN docs boolean;
-- NULL docs follows the model default (enabled only on free routes).
CREATE TABLE review_summaries (
    repo_id bigint REFERENCES review_repos ON DELETE CASCADE,
    pr bigint NOT NULL,
    comment_id bigint,
    runs bigint NOT NULL DEFAULT 0,
    cost_nanos bigint NOT NULL DEFAULT 0,
    missing bigint NOT NULL DEFAULT 0,
    PRIMARY KEY (repo_id, pr)
);
