+++
title = "Bot check (Turnstile)"
slug = "turnstile"
description = "Stop bots from submitting your sign-up and sign-in forms with Cloudflare Turnstile."
section = "features"
order = 5
+++

## Why turn it on

Every sign-up sends a verification email, and your mail provider bills each
one. Bots that fill in the sign-up form run up that bill and fill your
database with pending signups. Cloudflare Turnstile is a free check that most
people never notice: it usually passes on its own, and at most asks for one
click.

The check is off until you configure it. It is part of every build with
accounts.

## Set it up

1. In the Cloudflare dashboard, open **Turnstile** and add a widget. Enter
   your domain and choose the **Managed** mode.
2. Copy the site key and the secret key into your runtime configuration:

- `TURNSTILE_SITE_KEY`: public, rendered into the forms.
- `TURNSTILE_SECRET_KEY`: private, used only by the server.

Never commit the secret or put it in generation answers. Restart the app
after changing either value. Both blank means no check; setting only one
prevents startup.

To try it locally, use Cloudflare's test keys, which always pass:
`1x00000000000000000000AA` as the site key and
`1x0000000000000000000000000000000AA` as the secret.

## What happens

The widget appears on `/sign-up` and `/sign-in`, above the submit button. The
server asks Cloudflare to confirm the result before it does anything else:
before a verification email is sent, and before a password is checked.

A submission without a valid result is refused and the form is shown again
with the email filled in. The same happens when Cloudflare cannot be reached,
so during a Cloudflare outage email sign-up and password sign-in pause.
Passkeys and provider sign-in keep working: they send no email and are not
gated.

## Privacy

While the check is on, Cloudflare sees the IP address and browser details of
people who open the two pages. The privacy policy at `/privacy` lists
Cloudflare automatically when both keys are set.

## Turn it off

Blank both variables and restart.
