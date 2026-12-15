-- A claim alone is not proof of publication. Leave historical claims undated.
ALTER TABLE reviewed_heads
    ADD COLUMN published_at timestamptz,
    ADD COLUMN score smallint CHECK (score BETWEEN 1 AND 5),
    ADD COLUMN cost_nanos bigint;
CREATE INDEX reviewed_heads_recent ON reviewed_heads (repo_id, published_at DESC)
    WHERE published_at IS NOT NULL;
ALTER TABLE review_repos
    ADD COLUMN reviewer_override text,
    ADD COLUMN verifier_override text;
