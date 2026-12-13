ALTER TABLE review_settings ADD COLUMN automatic boolean NOT NULL DEFAULT true;
ALTER TABLE review_repos ADD COLUMN automatic boolean;
ALTER TABLE review_events ADD COLUMN manual boolean NOT NULL DEFAULT false;
