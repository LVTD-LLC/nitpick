//! Hosted beta only. Joining never creates a user or proves ownership of the address.
use crate::{AppError, SharedState, routes::html, views};
use app_core::jobs::{self, Context, Job, JobError};
use axum::{
    extract::{Form, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use maud::html;

#[derive(serde::Deserialize)]
pub struct Entry {
    email: String,
    #[serde(default, rename = "cf-turnstile-response")]
    token: String,
}

fn render(state: &SharedState, error: Option<&str>, joined: bool) -> Response {
    if !views::hosted_beta(state) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Some(client) = &state.turnstile else {
        return (StatusCode::SERVICE_UNAVAILABLE, "The waitlist is temporarily unavailable. Please try again later.")
            .into_response();
    };
    let body = html! {
        section class="page auth-page" {
            div class="auth-card" {
                @if joined {
                    // analytics.js counts this marker; it must never carry the address.
                    h1 data-waitlist-joined {"You’re on the list."}
                    p {"I’ll email you personally when it’s your turn to try Nitpick. — Rasul"}
                    a href="/" {"Back to Nitpick"}
                } @else {
                    header class="auth-head" {
                        h1 {"Join the free beta"}
                        p {"I’m inviting people in small batches. Leave your email and I’ll reach out when your spot opens. — Rasul"}
                    }
                    @if let Some(message)=error {p role="alert" class="alert" {(message)}}
                    form method="post" action="/waitlist" class="form auth-form" {
                        label {"Email" input name="email" type="email" autocomplete="email" required maxlength="254" placeholder="you@example.com";}
                        div class="cf-turnstile" data-sitekey=(client.site_key()) data-action="waitlist" data-size="flexible" data-theme="auto" {}
                        button class="btn btn-primary" type="submit" {"Join waitlist"}
                    }
                    script async defer src=(crate::turnstile::SCRIPT) {}
                }
            }
        }
    };
    html(
        if error.is_some() { StatusCode::BAD_REQUEST } else { StatusCode::OK },
        views::layout(state, views::Page { title: "Join the free beta", path: "/waitlist", user: None, body }),
    )
}

pub async fn page(State(state): State<SharedState>) -> Response {
    render(&state, None, false)
}

fn address(raw: &str) -> Option<String> {
    let email = app_auth::users::normalize_email(raw)?;
    let (local, domain) = email.split_once('@')?;
    // A single mailbox only: never allow address lists, display names or header delimiters.
    if local.len() > 64
        || local.starts_with('.')
        || local.ends_with('.')
        || local.contains("..")
        || !local.bytes().all(|c| c.is_ascii_alphanumeric() || b".+_-'".contains(&c))
        || domain.split('.').any(|label| {
            label.is_empty()
                || label.len() > 63
                || label.starts_with('-')
                || label.ends_with('-')
                || !label.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
    {
        return None;
    }
    Some(email)
}

pub async fn join(State(state): State<SharedState>, Form(entry): Form<Entry>) -> Result<Response, AppError> {
    if !views::hosted_beta(&state) {
        return Ok(StatusCode::NOT_FOUND.into_response());
    }
    let Some(client) = &state.turnstile else { return Ok(render(&state, None, false)) };
    let Some(email) = address(&entry.email) else {
        return Ok(render(&state, Some("Enter a valid email address."), false));
    };
    if !client.verify_waitlist(&entry.token).await {
        return Ok(render(&state, Some("Please complete the security check and try again."), false));
    }
    let mut tx = state.pool.begin().await?;
    if let Some(id) =
        sqlx::query_scalar!("INSERT INTO beta_waitlist(email) VALUES ($1) ON CONFLICT DO NOTHING RETURNING id", email)
            .fetch_optional(&mut *tx)
            .await?
    {
        for channel in [Channel::Mail, Channel::Slack] {
            jobs::enqueue(&mut *tx, &Notify { id, channel }, jobs::Enqueue::default()).await?;
        }
    }
    tx.commit().await?;
    Ok(render(&state, None, true))
}

#[derive(serde::Serialize, serde::Deserialize)]
enum Channel {
    Mail,
    Slack,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Notify {
    id: i64,
    channel: Channel,
}

impl Job for Notify {
    const KIND: &'static str = "waitlist_notify";
    const MAX_ATTEMPTS: u32 = 6;
    type State = SharedState;
    async fn run(self, state: SharedState, cx: Context) -> Result<(), JobError> {
        let Some(email) = sqlx::query_scalar!("SELECT email FROM beta_waitlist WHERE id=$1", self.id)
            .fetch_optional(&cx.pool)
            .await?
        else {
            return Ok(());
        };
        let title = format!("Nitpick beta request #{}", self.id);
        match self.channel {
            Channel::Mail => {
                let mail = state.email.as_ref().ok_or_else(|| anyhow::anyhow!("Missing waitlist mail provider"))?;
                let body = format!(
                    "{email} joined the Nitpick waitlist. Reply to invite them: https://nitpick.sh/sign-up\n\nThis address has not been verified."
                );
                mail.deliver("rasul@nitpick.sh", &title, &body, Some(&email)).await?;
            }
            Channel::Slack => {
                let auth = std::env::var("NITPICK_APPRISE_AUTH")
                    .map_err(|_| anyhow::anyhow!("Missing Apprise credentials"))?;
                let response = reqwest::Client::builder()
                    .timeout(std::time::Duration::from_secs(8))
                    .redirect(reqwest::redirect::Policy::none())
                    .build()
                    .map_err(|_| anyhow::anyhow!("Apprise client failed"))?
                    .post("https://apprise.lvtd.dev/notify/nitpick")
                    .header("Authorization", format!("Basic {auth}"))
                    .form(&[
                        ("title", title.as_str()),
                        (
                            "body",
                            "New waitlist signup. Reply to the matching email at rasul@nitpick.sh to invite them.",
                        ),
                    ])
                    .send()
                    .await
                    .map_err(|_| anyhow::anyhow!("Apprise transport failed"))?;
                if !response.status().is_success() {
                    return Err(anyhow::anyhow!("Apprise rejected notification: {}", response.status()).into());
                }
            }
        }
        Ok(())
    }
}
#[test]
fn single_reply_address() {
    assert_eq!(address(" Dev+PR@Example.com ").as_deref(), Some("dev+pr@example.com"));
    for bad in ["foo@bar.com,b@b.com", "a@b.com\r\nBcc:spam@example.com", "a@.com", "a@@b.com"] {
        assert!(address(bad).is_none())
    }
}
