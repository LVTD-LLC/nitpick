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

pub async fn page(State(s): State<SharedState>, CurrentUser(user): CurrentUser) -> Result<Response, AppError> {
    let settings =
        sqlx::query!("SELECT model,focus,inline_notes,drafts FROM review_settings WHERE user_id=$1", user.id)
            .fetch_optional(&s.pool)
            .await?;
    let repos = sqlx::query!("SELECT repo,status FROM review_repos WHERE owner_id=$1 ORDER BY repo", user.id)
        .fetch_all(&s.pool)
        .await?;
    let cfg = settings.as_ref();
    let body = html! {section class="page" {
       h1{"Review settings"}
       p{"Each review makes up to two OpenRouter calls: review, then verify. Use a dedicated key with a spending limit. GitHub reviews send the patch and up to six short excerpts of base-branch code, docs, tests and review rules."}
       form method="post" class="panel" {
       label{"OpenRouter key" input name="key" type="password" autocomplete="off" placeholder=(if cfg.is_some(){"Saved • leave blank to keep"}else{"sk-or-…"}) ;}
       label{"Model" input list="models" name="model" required value=(cfg.map_or("nvidia/nemotron-3.5-super-vl:free",|c|&c.model));}
       datalist id="models" {
    option value="google/gemma-4-31b-it:free"{"Gemma · free"}
    option value="nvidia/nemotron-3.5-super-vl:free"{"Nemotron · free"}
    option value="deepseek/deepseek-v4.1-flash"{"DeepSeek Flash · paid"}
    }
    p{"Free models may be rate limited. Nitpick never switches to a paid model automatically."}
    label{"Review focus" textarea name="focus" maxlength="800" placeholder="Example: Prioritize data loss over style." {(cfg.map_or("",|c|&c.focus))}}
       label{input type="checkbox" name="inline" checked[cfg.is_none_or(|c|c.inline_notes)];" Inline suggestions"}
       label{input type="checkbox" name="drafts" checked[cfg.is_some_and(|c|c.drafts)];" Review drafts"}
       button class="btn btn-primary"{"Save settings"}
       }
       @if cfg.is_some(){
       h2{"GitHub repositories"}
       a class="btn" href="https://github.com/apps/nitpick-sh/installations/new"{"Install Nitpick on GitHub"}
       p{"On the default branch, add " code{".nitpick-owner"} " containing just this account ID: " code{(user.id)} ". Keep it there to authorize automatic reviews of open and future same-repository PRs. Remove it to pause."}
       form method="post" class="panel"{label{"Repository" input name="repo" required placeholder="owner/repo";} button class="btn"{"Connect repository"}}
       @for r in repos{form method="post"{a href={ "https://github.com/" (r.repo) "/pulls" } {strong{(r.repo)}} " · " (r.status) " " button class="btn" name="remove" value=(r.repo){"Disconnect"}}}
       p{"For local changes, create a " a href="/settings"{"personal API key"} " and run " code{"nitpick hosted"} "."}
       form method="post"{button class="btn" name="reset" value="yes"{"Remove key and disconnect all repositories"}}
       }
       }};
    Ok(crate::routes::html(
        StatusCode::OK,
        views::layout(&s, Page { title: "Reviews", path: "/reviews", user: Some(&user), body }),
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
    if f.reset.is_some() {
        sqlx::query!("DELETE FROM review_settings WHERE user_id=$1", id).execute(&s.pool).await?;
    } else if let Some(repo) = f.remove {
        sqlx::query!("DELETE FROM review_repos WHERE owner_id=$1 AND repo=$2", id, repo).execute(&s.pool).await?;
    } else if let Some(repo) = f.repo {
        let repo = repo.trim().to_ascii_lowercase();
        let (installation, rid) = github::verify(&repo, id)
            .await
            .map_err(|_| invalid("Check repository, installation and .nitpick-owner on the default branch."))?;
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
            return Err(invalid("Already connected"));
        }
    } else {
        if !f.model.contains('/')
            || f.model.len() > 120
            || f.focus.len() > 800
            || f.model.chars().any(char::is_whitespace)
        {
            return Err(invalid("Use provider/model and a short focus"));
        }
        let key = if f.key.is_empty() {
            sqlx::query_scalar!("SELECT secret FROM review_settings WHERE user_id=$1", id)
                .fetch_optional(&s.pool)
                .await?
                .ok_or_else(|| invalid("Enter an OpenRouter key"))?
        } else {
            if !f.key.starts_with("sk-or-") || f.key.len() > 512 {
                return Err(invalid("Invalid OpenRouter key"));
            }
            seal(&master()?, id, &f.key)?
        };
        sqlx::query!("INSERT INTO review_settings VALUES ($1,$2,$3,$4,$5,$6) ON CONFLICT(user_id) DO UPDATE SET secret=$2,model=$3,focus=$4,inline_notes=$5,drafts=$6",id,key,f.model,f.focus,f.inline.is_some(),f.drafts.is_some()).execute(&s.pool).await?;
    }
    Ok(Redirect::to("/reviews").into_response())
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
