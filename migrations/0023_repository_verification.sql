-- Only the current GitHub grant can finish a batch. Keep failed selections for retry.
ALTER TABLE review_link
    ADD COLUMN verification_job uuid,
    ADD COLUMN selected_ids bigint[],
    ADD COLUMN selected_mode boolean,
    ADD COLUMN verified_count integer NOT NULL DEFAULT 0;
