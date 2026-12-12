//! Review settings, encrypted provider credentials and the shared review engine.
use crate::{
    AppError, SharedState,
    api::{ApiError, ApiUser},
    views::{self, Page},
};
use anyhow::{Context, Result, ensure};
use app_auth::CurrentUser;
use aws_lc_rs::aead::{AES_256_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use axum::{
    Form, Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
};
use maud::html;
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;
use uuid::Uuid;
mod engine;
mod github;
use engine::Report;

fn master() -> Result<LessSafeKey> {
    let bytes = hex::decode(std::env::var("NITPICK_MASTER_KEY")?)?;
    Ok(LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &bytes).map_err(|_| anyhow::anyhow!("invalid master key"))?))
}
fn seal(key: &LessSafeKey, id: Uuid, input: &str) -> Result<Vec<u8>> {
    let mut buf = input.as_bytes().to_vec();
    let nonce = aws_lc_rs::rand::generate::<[u8; 12]>(&aws_lc_rs::rand::SystemRandom::new())
        .map_err(|_| anyhow::anyhow!("randomness unavailable"))?
        .expose();
    key.seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::from(id.as_bytes()), &mut buf)
        .map_err(|_| anyhow::anyhow!("seal failed"))?;
    Ok([nonce.as_slice(), &buf].concat())
}
fn open(key: &LessSafeKey, id: Uuid, buf: &mut [u8]) -> Result<String> {
    let (nonce, data) = buf.split_at_mut_checked(12).context("invalid ciphertext")?;
    let raw = key
        .open_in_place(
            Nonce::try_assume_unique_for_key(nonce).map_err(|_| anyhow::anyhow!("nonce"))?,
            Aad::from(id.as_bytes()),
            data,
        )
        .map_err(|_| anyhow::anyhow!("invalid ciphertext"))?;
    Ok(std::str::from_utf8(raw)?.into())
}

const INSTALL: &str = "https://github.com/apps/nitpick-sh/installations/new";

pub(crate) async fn overview(s: &SharedState, id: Uuid) -> Result<maud::Markup, AppError> {
    let saved = sqlx::query!("SELECT drafts,inline_notes FROM review_settings WHERE user_id=$1", id)
        .fetch_optional(&s.pool)
        .await?
        .is_some();
    let repos = sqlx::query!("SELECT repo,status FROM review_repos WHERE owner_id=$1 ORDER BY repo", id)
        .fetch_all(&s.pool)
        .await?;
    Ok(html! {
        section class="review-card setup-overview" {
            @if repos.is_empty() {
                p class="review-tag" { "Getting started" }
                h2 { "Set up your first review" }
                p { "Nitpick posts a score out of five and suggested fixes on your GitHub pull requests." }
                ol class="setup-list" {
                    li { @if saved { "OpenRouter key saved" } @else { "Save an OpenRouter key and choose a model." } }
                    li { "Install Nitpick on GitHub and confirm repository access." }
                    li { "Open a pull request from a branch in that repository." }
                }
                @if saved {
                    a class="btn btn-primary btn-lg" href="/reviews#github" { "Continue with GitHub" }
                } @else {
                    a class="btn btn-primary btn-lg" href="/reviews#provider" { "Set up reviews" }
                }
            } @else {
                h2 { "Your repositories" }
                @for r in &repos {
                    div class="review-row" {
                        a href={ "https://github.com/" (r.repo) "/pulls" } { (r.repo) }
                        span class="muted" { (r.status) }
                    }
                }
                a class="btn" href="/reviews" { "Manage reviews" }
            }
        }
    })
}

pub async fn owner_file(CurrentUser(user): CurrentUser) -> impl IntoResponse {
    use axum::http::header;
    (
        [
            (header::CONTENT_DISPOSITION, "attachment; filename=\".nitpick-owner\""),
            (header::CACHE_CONTROL, "private, no-store"),
        ],
        format!("{}\n", user.id),
    )
}

pub async fn page(State(s): State<SharedState>, CurrentUser(user): CurrentUser) -> Result<Response, AppError> {
    render(&s, &user, None).await
}

async fn render(s: &SharedState, user: &app_auth::User, error: Option<&str>) -> Result<Response, AppError> {
    let settings =
        sqlx::query!("SELECT model,focus,inline_notes,drafts FROM review_settings WHERE user_id=$1", user.id)
            .fetch_optional(&s.pool)
            .await?;
    let repos = sqlx::query!("SELECT repo,status FROM review_repos WHERE owner_id=$1 ORDER BY repo", user.id)
        .fetch_all(&s.pool)
        .await?;
    let cfg = settings.as_ref();
    let body = html! {
        section class="page review-page" {
            h1 { "Reviews" }
            @if let Some(message) = error { p role="alert" class="alert" { (message) } }
            @if !repos.is_empty() {
                section class="review-card" id="connected" {
                    h2 { "Connected repositories" }
                    p { "Open a pull request from a branch in the same repository. Nitpick checks for changes about every 90 seconds. Refresh to see the latest status." }
                    @for r in &repos {
                        form method="post" class="review-row" {
                            div {
                                a href={ "https://github.com/" (r.repo) "/pulls" } { (r.repo) }
                                p class="muted" { (r.status) }
                            }
                            button class="btn" name="remove" value=(r.repo) { "Disconnect" }
                        }
                    }
                }
            } @else {
                p class="lede" {
                    @if cfg.is_some() { "Key saved. Next, connect your first GitHub repository." }
                    @else { "Start with a model, then connect a repository to review pull requests automatically." }
                }
            }
            div class="review-grid" {
                section class="review-card" id="provider" {
                    p class="review-tag" { @if cfg.is_some() { "01 · Key saved" } @else { "01 · Start here" } }
                    h2 { "Choose your model" }
                    p {
                        a href="https://openrouter.ai/settings/keys" target="_blank" rel="noopener noreferrer" { "Create an OpenRouter key" }
                        " with a spending limit. Each review makes up to two calls using your key."
                    }
                    form class="review-form" method="post" {
                        label { "OpenRouter key"
                            input name="key" type="password" required[cfg.is_none()] autocomplete="off"
                                placeholder=(if cfg.is_some() { "Saved · leave blank to keep" } else { "sk-or-…" });
                        }
                        label { "Model"
                            input list="models" name="model" required maxlength="120" spellcheck="false"
                                value=(cfg.map_or("nvidia/nemotron-3.5-super-vl:free", |c| &c.model));
                        }
                        datalist id="models" {
                            option value="google/gemma-4-31b-it:free" { "Gemma · free" }
                            option value="nvidia/nemotron-3.5-super-vl:free" { "Nemotron · free" }
                            option value="deepseek/deepseek-v4.1-flash" { "DeepSeek Flash · paid" }
                        }
                        p class="muted" { "Free models have rate limits. Nitpick never switches to a paid model automatically." }
                        details open[cfg.is_some()] {
                            summary { "Review preferences" }
                            label { "Review focus (optional)"
                                textarea name="focus" maxlength="800" placeholder="Prioritize data loss over style." { (cfg.map_or("", |c| &c.focus)) }
                            }
                            label class="review-choice" { input type="checkbox" name="inline" checked[cfg.is_none_or(|c| c.inline_notes)]; "Inline suggestions" }
                            label class="review-choice" { input type="checkbox" name="drafts" checked[cfg.is_some_and(|c| c.drafts)]; "Review drafts" }
                        }
                        button class="btn btn-primary btn-lg" { @if cfg.is_none() { "Save and continue" } @else { "Save settings" } }
                    }
                }
                section class="review-card" id="github" {
                    p class="review-tag" { "02 · GitHub" }
                    h2 { @if repos.is_empty() { "Connect a repository" } @else { "Add another repository" } }
                    p { "Choose your account or organization and select the repositories Nitpick can access. Return here after installation." }
                    a class=(if cfg.is_some() { "btn btn-primary btn-lg" } else { "btn btn-lg" })
                        href=(INSTALL) target="_blank" rel="noopener noreferrer" { "Install Nitpick on GitHub ↗" }
                    p class="muted" { "Already installed? Skip to ownership verification. Your organization may require admin approval." }
                    @if cfg.is_none() {
                        p { a href="#provider" { "Save your key first" } " to unlock repository verification." }
                    } @else {
                        h3 { "Verify ownership" }
                        p {
                            a href="/reviews/owner-file" download=".nitpick-owner" { "Download .nitpick-owner" }
                            " and commit it to the root of your repository on the default branch. Or create the file yourself with just this account ID:"
                        }
                        code class="review-id" { (user.id) }
                        p class="muted" { "This links the repository to your Nitpick account. Keep the file in place. Never put your OpenRouter key in it." }
                        form class="review-form" method="post" {
                            label { "GitHub repository" input name="repo" required maxlength="159" placeholder="owner/repository"; }
                            p { "Connecting starts reviews of existing and future same-repository PRs. Nitpick sends the patch and up to six excerpts of code, docs or rules to your model via OpenRouter." }
                            button class="btn btn-primary btn-lg" { "Connect repository" }
                        }
                    }
                }
            }
            @if cfg.is_some() {
                p { "For local changes, create a " a href="/settings" { "personal API key" } " and run " code { "nitpick hosted" } "." }
                details {
                    summary { "Remove OpenRouter key" }
                    form method="post" {
                        button class="btn" name="reset" value="yes" { "Remove key and disconnect all repositories" }
                    }
                }
            }
        }
    };
    Ok(crate::routes::html(
        if error.is_some() { StatusCode::UNPROCESSABLE_ENTITY } else { StatusCode::OK },
        views::layout(s, Page { title: "Reviews", path: "/reviews", user: Some(user), body }),
    ))
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    key: String,
    model: String,
    focus: String,
    inline: Option<String>,
    drafts: Option<String>,
    repo: Option<String>,
    remove: Option<String>,
    reset: Option<String>,
}
fn invalid(msg: &str) -> AppError {
    AppError::Status(StatusCode::UNPROCESSABLE_ENTITY, msg.into())
}
pub async fn save(
    State(s): State<SharedState>,
    CurrentUser(user): CurrentUser,
    Form(f): Form<Settings>,
) -> Result<Response, AppError> {
    let id = user.id;
    let mut next = "/reviews";
    if f.reset.is_some() {
        sqlx::query!("DELETE FROM review_settings WHERE user_id=$1", id).execute(&s.pool).await?;
    } else if let Some(repo) = f.remove {
        sqlx::query!("DELETE FROM review_repos WHERE owner_id=$1 AND repo=$2", id, repo).execute(&s.pool).await?;
    } else if let Some(repo) = f.repo {
        let repo = repo.trim().to_ascii_lowercase();
        let Ok((installation, rid)) = github::verify(&repo, id).await else {
            let message = "Could not verify access. Check the owner/repository name, GitHub installation, and .nitpick-owner file on the default branch.";
            return render(&s, &user, Some(message)).await;
        };
        let n = sqlx::query!(
            "INSERT INTO review_repos (repo_id,owner_id,repo,installation) VALUES ($1,$2,$3,$4) ON CONFLICT DO NOTHING",
            rid,
            id,
            repo,
            installation
        )
        .execute(&s.pool)
        .await?;
        if n.rows_affected() == 0 {
            return render(&s, &user, Some("This repository is already connected.")).await;
        }
    } else {
        if !f.model.contains('/')
            || f.model.len() > 120
            || f.focus.len() > 800
            || f.model.chars().any(char::is_whitespace)
        {
            return render(&s, &user, Some("Use provider/model and a focus of up to 800 bytes.")).await;
        }
        let key = if f.key.is_empty() {
            sqlx::query_scalar!("SELECT secret FROM review_settings WHERE user_id=$1", id)
                .fetch_optional(&s.pool)
                .await?
                .ok_or_else(|| invalid("Enter an OpenRouter key"))?
        } else {
            if !f.key.starts_with("sk-or-") || f.key.len() > 512 {
                return render(&s, &user, Some("Enter an OpenRouter key beginning with sk-or-.")).await;
            }
            next = "/reviews#github";
            seal(&master()?, id, &f.key)?
        };
        sqlx::query!("INSERT INTO review_settings VALUES ($1,$2,$3,$4,$5,$6) ON CONFLICT(user_id) DO UPDATE SET secret=$2,model=$3,focus=$4,inline_notes=$5,drafts=$6",id,key,f.model,f.focus,f.inline.is_some(),f.drafts.is_some()).execute(&s.pool).await?;
    }
    Ok(Redirect::to(next).into_response())
}

#[derive(Deserialize)]
pub struct Input {
    diff: String,
}
async fn review(s: &SharedState, id: Uuid, diff: &str, context: &str) -> Result<Report> {
    ensure!(!diff.trim().is_empty() && diff.len() <= 100_000, "invalid diff");
    let mut c =
        sqlx::query!("SELECT secret,model,focus FROM review_settings WHERE user_id=$1", id).fetch_one(&s.pool).await?;
    let key = open(&master()?, id, &mut c.secret)?;
    engine::review(&key, &c.model, &c.focus, diff, context).await
}
pub async fn local(
    State(s): State<SharedState>,
    ApiUser(user): ApiUser,
    Json(input): Json<Input>,
) -> Result<Json<Report>, ApiError> {
    if input.diff.trim().is_empty() || input.diff.len() > 100_000 {
        return Err(ApiError::status(StatusCode::BAD_REQUEST, "Send a nonempty diff under 100 KB"));
    }
    review(&s, user.id, &input.diff, "")
        .await
        .map(Json)
        .map_err(|_| ApiError::status(StatusCode::BAD_GATEWAY, "Review failed; check your OpenRouter settings"))
}
pub fn start(s: SharedState) {
    if std::env::var("NITPICK_APP_PEM").is_ok() {
        tokio::spawn(github::poll(s));
    }
}
#[test]
fn secrets_bound_to_account() {
    let key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &[7; 32]).unwrap());
    let id = Uuid::nil();
    let mut blob = seal(&key, id, "test").unwrap();
    assert!(open(&key, Uuid::from_u128(1), &mut blob.clone()).is_err());
    assert_eq!(open(&key, id, &mut blob).unwrap(), "test");
}
