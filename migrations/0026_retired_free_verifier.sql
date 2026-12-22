-- OpenRouter retired this free route. Name the replacement explicitly: an empty
-- verifier follows the reviewer, which may be a paid model.
UPDATE review_settings SET verifier_model='nvidia/nemotron-3.5-super-vl:free' WHERE verifier_model='meta/muse-ember-1.1:free';
UPDATE review_repos SET verifier_override='nvidia/nemotron-3.5-super-vl:free' WHERE verifier_override='meta/muse-ember-1.1:free';
UPDATE review_repos SET reviewer_override='nvidia/nemotron-3.5-super-vl:free' WHERE reviewer_override='meta/muse-ember-1.1:free';
UPDATE review_settings SET model='nvidia/nemotron-3.5-super-vl:free' WHERE model='meta/muse-ember-1.1:free';
