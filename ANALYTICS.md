# Measurement boundaries

The web integration lives in app/assets/analytics.js. Keep autocapture and session recording off. Reset identity on account switches and sign-out before capturing page views. Never include code, PR titles, repository names, prompts, emails, keys or callback parameters in new events.

For activation, distinguish connecting a provider, enabling a repository and completing the first review. These are measurement goals, not a promise that events exist. Count successful reviews, not webhook deliveries or model attempts. Don't infer CLI adoption from website visits.

For any new event document its trigger and allowed fields here, then test signed-out, signed-in and account-switch payloads with a stub. Keep the standalone runner free of product tracking.

For GitHub review activity count only `reviewed_heads` rows with `published_at IS NOT NULL`. A claim is not a publication. The primary GitHub summary or review must succeed; supplementary inline comments do not count separately. Score is out of five. Missing cost is unknown, not zero. Pre-migration claims cannot be dated reliably. Disconnecting a repository cascades to its history. No patches, review text, standalone CLI runs or API/MCP diff requests are recorded here.

## Free tools

Pages under `/tools/` send only the usual page events. What a visitor types or pastes into a tool stays in the browser: never add it to an event, an error report or a URL.

## Waitlist

`waitlist_joined` fires in the browser when the "You're on the list" page loads after an accepted request. It has no custom properties and never includes the address. Failed checks and views of the empty form send only a pageview. A repeat request with the same address, or a reload of the confirmation page, fires again, so unique visitors are the useful count. The `beta_waitlist` table has the exact number of addresses.
