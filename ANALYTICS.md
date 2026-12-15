# Measurement boundaries

The web integration lives in app/assets/analytics.js. Keep autocapture and session recording off. Reset identity on account switches and sign-out before capturing page views. Never include code, PR titles, repository names, prompts, emails, keys or callback parameters in new events.

For activation, distinguish connecting a provider, enabling a repository and completing the first review. These are measurement goals, not a promise that events exist. Count successful reviews, not webhook deliveries or model attempts. Don't infer CLI adoption from website visits.

For any new event document its trigger and allowed fields here, then test signed-out, signed-in and account-switch payloads with a stub. Keep the standalone runner free of product tracking.

For GitHub review activity count only `reviewed_heads` rows with `published_at IS NOT NULL`. A claim is not a publication. The primary GitHub summary or review must succeed; supplementary inline comments do not count separately. Score is out of five. Missing cost is unknown, not zero. Pre-migration claims cannot be dated reliably. Disconnecting a repository cascades to its history. No patches, review text, standalone CLI runs or API/MCP diff requests are recorded here.
