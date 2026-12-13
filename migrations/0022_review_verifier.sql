-- Existing accounts keep their selected provider for both passes.
-- Empty means always follow the reviewer, including future model changes.
ALTER TABLE review_settings ADD COLUMN verifier_model text NOT NULL DEFAULT '';
