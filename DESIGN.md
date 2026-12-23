# Review UI

Light, editorial and quiet: white canvas with ruled side borders, ink pill buttons, one orange accent. Everything lives in app/assets/style.css, ordered tokens, base, controls, layout, then one block per screen. Render useful content in Maud before adding browser behavior.

## Building blocks

Reuse these before adding a class.

- **Type**: Instrument Sans for text, IBM Plex Mono for code, scores and step numbers. Both are self-hosted in app/assets/fonts with their OFL licenses. Instrument Sans is subset; the Plex files are IBM's unmodified Latin-1 builds because the name is reserved.
- **Tokens**: colors, radii and control height are variables at the top of the stylesheet, each with a dark value. Status uses `--ok`, `--warn` and `--danger` with their `-soft` backgrounds. Don't hard-code a color in a component.
- **Buttons**: `.btn`, with `.btn-primary` for the one main action on a screen, `.btn-danger` for destructive ones, `.btn-sm`, `.btn-lg` and `.btn-block`. Secondary actions under a card are text links (`.text-link`, `.link-button` for forms).
- **Fields**: inputs, selects and textareas are styled globally so they match wherever they appear. Wrap them in `.form label` with the label text first and a `.hint` after. Use `.option` for a checkbox or radio with a title and a `small` consequence, `.choice-cards` when the options are the decision.
- **Surfaces**: `.card` in flows, `.panel` in settings, `.callout` for a neutral note, `.empty` for nothing-here states.
- **Feedback**: `.alert` with `role="alert"` for failures and `role="status"` for confirmations. The role picks the color, so the two can't drift apart.
- **Review data**: `.score` plus `score-1` to `score-5` always shows the number, `.chip` shows the trigger. Never rely on color alone for risk.

## Screens

- **Navigation**: Repositories, Agent setup and Settings. Setup belongs to Repositories. Account-only actions stay in the avatar menu.
- **Repositories**: one row per repository with its trigger, state and latest score. The row opens settings for that repository: request a review, change the trigger or models, disconnect. Destructive actions sit behind a second click.
- **Setup**: one decision per screen under a `.steps` indicator, one primary button, alternatives as links below the card. An empty dashboard shows the same steps as a `.checklist`.
- **Settings**: review preferences first, then account, security, developers and deletion. Every panel has an entry in the table of contents.

Lead with the score and consequence. Put the file and line beside the suggested fix. Keep cost and run counts secondary. Distinguish missing cost from zero. Explain that cost is visible to PR readers before enabling it.

Use explicit labels for automatic versus manual review. Keep repository selection separate from authorization. Test keyboard navigation, error and empty states, narrow screens (320px), dark theme and long repository/model names.
