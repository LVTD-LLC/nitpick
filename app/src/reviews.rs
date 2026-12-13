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
#[path = "../cli/src/runner/engine.rs"]
mod engine;
mod github;
pub mod oauth;
#[path = "../cli/src/runner/reference.rs"]
mod reference;
pub mod webhook;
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
    let repos = sqlx::query!("SELECT repo,status,r.automatic,COALESCE(r.automatic,s.automatic) AS \"effective!\" FROM review_repos r JOIN review_settings s ON s.user_id=r.owner_id WHERE owner_id=$1 ORDER BY repo", id)
        .fetch_all(&s.pool)
        .await?;
    Ok(html! {
        section class="review-card setup-overview" {
            @if repos.is_empty() {
                p class="review-tag" { "Getting started" }
                h2 { "Set up your first review" }
                p { "Nitpick posts a score out of five and suggested fixes on your GitHub pull requests." }
                ol class="setup-list" {
                    li { @if saved { "OpenRouter key saved" } @else { "Choose a free or paid model and connect OpenRouter." } }
                    li { "Install Nitpick on GitHub and confirm repository access." }
                    li { "Open a pull request from a branch in that repository." }
                }
                @if saved {
                    a class="btn btn-primary btn-lg" href="/reviews" { "Continue with GitHub" }
                } @else {
                    a class="btn btn-primary btn-lg" href="/reviews" { "Set up reviews" }
                }
            } @else {
                h2 { "Your repositories" }
                @for r in &repos {
                    div class="review-row" {
                        a href={ "https://github.com/" (r.repo) "/pulls" } { (r.repo) }
                        span class="muted" { (mode_label(r.effective)) " · " (status_text(r.effective,&r.status)) }
                    }
                }
                a class="btn" href="/reviews" { "Manage reviews" }
            }
        }
    })
}

mod link;
pub(crate) use link::VerifyRepositories;
pub mod provider;
#[cfg(feature = "mcp")]
pub mod tools;

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Tab {
    tab: String,
    error: Option<String>,
}
pub async fn page(
    State(s): State<SharedState>,
    CurrentUser(user): CurrentUser,
    axum::extract::Query(q): axum::extract::Query<Tab>,
) -> Result<Response, AppError> {
    render(
        &s,
        &user,
        &q.tab,
        q.error
            .as_deref()
            .filter(|v| *v == "oauth")
            .map(|_| "GitHub authorization was cancelled or expired. Reconnect below or use a device code."),
    )
    .await
}

const PROMPT: &str = "Connect my agent to Nitpick as a remote Streamable HTTP MCP server at https://nitpick.sh/mcp using OAuth. Let me authorize in the browser. Do not ask for API keys in chat. Call get_account and get_review_settings, then explain my current reviewer, verifier and connected repositories. Ask before changing preferences or sending code. When I approve, inspect the current git diff for secrets, exclude them, call review_diff and summarize the findings. Never post comments or edit files without approval.";

fn valid_model(model: &str) -> bool {
    model.len() <= 120
        && !model.chars().any(|c| c.is_whitespace() || c.is_control())
        && model.split_once('/').is_some_and(|(provider, name)| !provider.is_empty() && !name.is_empty())
}
fn mode_label(auto: bool) -> &'static str {
    if auto { "Automatic" } else { "Manual" }
}
fn status_text(auto: bool, status: &str) -> &str {
    if !auto && matches!(status, "Watching for new commits" | "Waiting for first scan") {
        "Waiting for a request"
    } else {
        status
    }
}
fn mode_input(value: Option<bool>, default: bool) -> maud::Markup {
    html! {select name="mode" aria-label="Review trigger" {
    option value="inherit" selected[value.is_none()] {"Default · " (mode_label(default))}
    option value="automatic" selected[value==Some(true)] {"Automatic"}
    option value="manual" selected[value==Some(false)] {"Manual"}
    }}
}
fn parse_mode(mode: &str) -> Result<Option<bool>> {
    match mode {
        "inherit" => Ok(None),
        "automatic" => Ok(Some(true)),
        "manual" => Ok(Some(false)),
        _ => anyhow::bail!("invalid mode"),
    }
}
async fn set_mode(pool: &sqlx::PgPool, id: Uuid, repo: &str, mode: &str) -> Result<()> {
    let mode = parse_mode(mode)?;
    let res = sqlx::query!("UPDATE review_repos SET automatic=$3 WHERE owner_id=$1 AND repo=$2", id, repo, mode)
        .execute(pool)
        .await?;
    ensure!(res.rows_affected() == 1, "not connected");
    Ok(())
}

async fn render(s: &SharedState, user: &app_auth::User, tab: &str, error: Option<&str>) -> Result<Response, AppError> {
    let settings = sqlx::query!(
        "SELECT model,focus,inline_notes,drafts,sticky,show_cost,docs,automatic,verifier_model FROM review_settings WHERE user_id=$1",
        user.id
    )
    .fetch_optional(&s.pool)
    .await?;
    let repos = sqlx::query!("SELECT repo,status,r.automatic,COALESCE(r.automatic,s.automatic) AS \"effective!\" FROM review_repos r JOIN review_settings s ON s.user_id=r.owner_id WHERE owner_id=$1 ORDER BY repo", user.id)
        .fetch_all(&s.pool)
        .await?;
    let link = sqlx::query!(
        "SELECT display_code,login,choices,selected_ids,selected_mode,verified_count,
        EXISTS(SELECT 1 FROM jobs WHERE id=verification_job AND state IN ('queued','running')) AS \"pending!\" FROM review_link WHERE user_id=$1 AND expires_at>now()",
        user.id
    )
    .fetch_optional(&s.pool)
    .await?;
    let active = if settings.is_none() {
        "model"
    } else if matches!(tab, "settings" | "github" | "agents") {
        tab
    } else if repos.is_empty() || (tab.is_empty() && link.as_ref().is_some_and(|l| l.selected_ids.is_some())) {
        "github"
    } else {
        "ready"
    };
    let selected = link.as_ref().and_then(|l| l.selected_ids.as_deref()).unwrap_or_default();
    let body = html! {
        section class="page wizard" {
            @if settings.is_some() {
                nav aria-label="Review setup" {
                    a href="/reviews" aria-current=[matches!(active,"ready"|"github").then_some("page")] { "Repositories" }
                    a href="/reviews?tab=settings" aria-current=[(active=="settings").then_some("page")] { "Preferences" }
                    a href="/reviews?tab=agents" aria-current=[(active=="agents").then_some("page")] { "Agent setup" }
                }
            }
            @if let Some(msg)=error { p role="alert" class="alert" {(msg)} }
            @if tab=="retry" { p role="alert" class="alert" {"OpenRouter authorization was cancelled or expired. Try again or enter a key."} }
            @if tab=="queued" {p role="status" {"Review queued for the current commit. Check the PR for results."}}
            @if tab=="duplicate" {p role="status" {"This commit is already queued or has been processed. Push a new commit to request another review."}}
            @if tab=="changed" {p role="status" {"Repository trigger saved."}}
            @if tab=="saved" { p role="status" {"Preferences saved."} }
            @if let Some(cfg)=settings {
                @match active {
                    "settings" => {
                        h1 {"Review preferences"}
                        form method="post" action="/reviews" class="review-form review-card" {
                            h2 {"Default review trigger"}
                            label class="review-choice" {input type="radio" name="trigger" value="automatic" checked[cfg.automatic];"Automatic · Review open PRs and new commits"}
                            label class="review-choice" {input type="radio" name="trigger" value="manual" checked[!cfg.automatic];"Manual · Only when requested"}
                            p {"Applies to new repositories and those using Default. Override it under " a href="/reviews" {"Repositories"} ". Switching to automatic includes existing open PRs. Reviews already running will finish."}
                            h2 {"Review models"}
                            p {"Choose an OpenRouter model for each pass or enter a provider/model ID. Both receive the diff and context. Each model without :free may incur charges."}
                            datalist id="review-models" {
                                option value=(engine::REVIEWER) {"Nemotron 3.5 Super VL · Free"}
                                option value=(engine::VERIFIER) {"Meta Muse Ember 1.1 · Free"}
                                option value="deepseek/deepseek-v4.1-flash" {"DeepSeek Flash · Paid"}
                            }
                            label { "1 · Reviewer" input name="model" list="review-models" value=(cfg.model) required maxlength="120"; }
                            label { "2 · Verifier" input name="verifier_model" list="review-models" value=(cfg.verifier_model) placeholder="Same as reviewer" maxlength="120"; }
                            p {"The verifier checks the draft against the code and decides what to publish. Leave blank to reuse the reviewer."}
                            label { "Replace key (optional)" input type="password" name="key" autocomplete="off" placeholder="Leave blank to keep your current key"; }
                            label { "What should reviews focus on?" textarea name="focus" maxlength="800" {(cfg.focus)} }
                            h2 {"Reference docs"}
                            label class="review-choice" {input type="checkbox" name="docs" checked[cfg.docs.unwrap_or(cfg.model.ends_with(":free"))];"Look up upstream documentation"}
                            p {"For supported APIs, add up to two short excerpts from official projects. No search key. GitHub sees the requested docs, not your patch. More input tokens can increase paid model costs."}
                            h2 {"GitHub comments"}
                            input type="hidden" name="preferences" value="yes";
                            label class="review-choice" {input type="checkbox" name="sticky" checked[cfg.sticky];"Keep one updated summary per pull request"}
                            p {"Turn off to post a separate review for each commit. Existing comments stay on GitHub."}
                            label class="review-choice" {input type="checkbox" name="show_cost" checked[cfg.show_cost];"Show total OpenRouter cost in the updated summary"}
                            p {"Visible to everyone who can read the PR. Changes apply on the next review."}
                            label class="review-choice" {input type="checkbox" name="inline" checked[cfg.inline_notes];"Inline suggestions"}
                            label class="review-choice" {input type="checkbox" name="drafts" checked[cfg.drafts];"Review drafts"}
                            button class="btn btn-primary" {"Save preferences"}
                        }
                        details {summary {"Remove connection"} form method="post" action="/reviews" {button class="btn" name="reset" value="yes" {"Remove key and disconnect all repositories"}}}
                    }
                    "agents" => {
                        h1 {"Set up your coding agent"}
                        section class="review-card"{
                            p {"Paste this prompt into an agent that supports remote MCP. Approve access only for agents you trust."}
                            pre id="agent-prompt" {(PROMPT)}
                            button class="btn btn-primary" type="button" id="copy-prompt" {"Copy prompt"}
                            p {"Prefer the API? Create a " a href="/settings" {"personal token"} " and use it as a bearer token for " code {"POST /api/v1/reviews"} " with a JSON diff. Never share your OpenRouter key."}
                        }
                    }
                    "github" => {
                        p class="review-tag" {"02 / 02 · " (cfg.model) " saved"}
                        h1 {"Connect GitHub"}
                        @if !repos.is_empty() { a href="/reviews?tab=ready" {"View connected repositories"} }
                        @if let Some(batch)=link.as_ref().filter(|l|l.pending) {
                            section class="review-card" {
                                h2 id="verification-progress" role="status" {"Verifying " (batch.verified_count) " of " (selected.len()) " repositories"}
                                p {"You can close this page. We'll connect the repositories together once all checks pass."}
                                a href="/reviews" {"Check progress"}
                            }
                        } @else if let Some(code)=link.as_ref().and_then(|l|l.display_code.as_ref()) {
                            section class="review-card" {
                                h2 {"Authorize Nitpick"}
                                p {"Enter this one-time code on GitHub. Only enter codes you requested here."}
                                code class="review-id" {(code)}
                                a class="btn btn-primary" href="https://github.com/login/device" target="_blank" rel="noopener noreferrer" {"Open GitHub to authorize ↗"}
                                form id="check-github" method="post" action="/reviews/github/check" {
                                    button class="btn" {"Check authorization"}
                                }
                                p role="status" class="muted" {"Waiting for GitHub approval. This page will advance automatically."}
                                form method="post" action="/reviews/github/start" {button class="btn" {"Request another code"}}
                            }
                        } @else if let Some(choices)=link.as_ref().and_then(|l|l.choices.as_ref()).and_then(Value::as_array).filter(|a|!a.is_empty()) {
                            form method="post" action="/reviews/github/enable" class="review-card review-form" {
                                h2 {"Choose repositories"}
                                @if link.as_ref().is_some_and(|l| l.selected_ids.is_some()) {
                                    p role="alert" {"We couldn't verify the whole selection. No repositories were added. Check admin access and existing connections, then retry or change the selection."}
                                }
                                p {"Signed in as " strong {(link.as_ref().and_then(|l|l.login.as_deref()).unwrap_or_default())} ". Select repositories you administer."}
                                label { "Filter repositories" input id="repo-filter" type="search" placeholder="Search owner or repository"; }
                                button id="repo-all" type="button" class="btn" hidden { "Select all" }
                                div class="repo-options" {
                                @for v in choices {
                                    label class="review-choice" {input type="checkbox" name="repository" value=(v["id"]) checked[v["id"].as_i64().is_some_and(|id|selected.contains(&id))]; (v["repo"].as_str().unwrap_or_default()) }
                                }
                                }
                                p id="selection" role="status" {"Select up to 50 repositories at a time."}
                                label {"Trigger for new repositories" (mode_input(link.as_ref().and_then(|l|l.selected_mode),cfg.automatic))}
                                p {"Automatic includes existing open PRs and new commits. Manual waits for your request. Reviews cover same-repository pull requests, sending patches and up to six context excerpts to your model via OpenRouter. Reviews and cost totals are public on public PRs. Free models include optional upstream docs. Change these defaults in Preferences."}
                                button class="btn btn-primary" {"Connect repositories"}
                            }
                            a href=(INSTALL) target="_blank" rel="noopener noreferrer" {"Manage GitHub access ↗"}
                            form method="post" action=(if oauth::enabled(){"/reviews/github/oauth"}else{"/reviews/github/start"}) {button class="btn" {"Refresh repository list"}}
                        } @else {
                            section class="review-card" {
                                @if link.is_some() {p role="status" {"No eligible repositories found. Check that you have admin access and the installation is approved."}}
                                h2 {"Install the GitHub App"}
                                p {"Select your account or organization and the repositories to review. Return here after installation to confirm your identity. Your organization may require admin approval."}
                                @if oauth::enabled() {
                                    a class="btn btn-primary" href=(INSTALL) {"Install Nitpick on GitHub ↗"}
                                } @else {
                                    a id="install-github" class="btn btn-primary" href=(INSTALL) target="_blank" rel="noopener noreferrer" {"Install Nitpick on GitHub ↗"}
                                }
                                h3 {"Already installed?"}
                                p {"Confirm your GitHub identity to load your repositories. Nothing is reviewed until you enable it."}
                                @if oauth::enabled() {
                                    form method="post" action="/reviews/github/oauth" {button class="btn" {"Continue with GitHub"}}
                                }
                                form id="start-link" method="post" action="/reviews/github/start" {
                                    button class="btn" { @if oauth::enabled() {"Use a device code instead"} @else {"Connect GitHub account"} }
                                }
                            }
                        }
                    }
                    _ => {
                        p class="review-tag" {"Setup complete"}
                        h1 {@if repos.iter().all(|r|r.effective){"Automatic reviews are on"}@else if repos.iter().all(|r|!r.effective){"Reviews on request"}@else{"Repository reviews"}}
                        p {"Default: " strong {(mode_label(cfg.automatic))} " · " a href="/reviews?tab=settings" {"Change default"}}
                        p {"Enter a PR number under Review trigger. With GitHub comment events enabled, writers can also post " code {"/nitpick review"} " on the PR. One review per commit."}
                        p {"Nitpick reviews open pull requests from branches in the same repository. " @if !cfg.drafts {"Drafts are skipped. "} "Refresh to see the latest results."}
                        section class="review-card" {
                            @for r in &repos {
                                form class="review-row" method="post" action="/reviews" {
                                    div { a href={"https://github.com/" (r.repo) "/pulls"} {(r.repo)} p class="muted" {(mode_label(r.effective)) " · " (status_text(r.effective,&r.status))} }
                                    button class="btn" name="remove" value=(r.repo) {"Disconnect"}
                                }
                                details class="repo-trigger" open[!r.effective] {
                                    summary {"Review trigger · " @if r.automatic.is_none() {"Default (" (mode_label(cfg.automatic)) ")"} @else {(mode_label(r.effective))}}
                                    form method="post" action="/reviews" {
                                        input type="hidden" name="repository" value=(r.repo);
                                        (mode_input(r.automatic,cfg.automatic))
                                        button class="btn" name="action" value="mode" {"Save trigger"}
                                    }
                                    form method="post" action="/reviews" {
                                        input type="hidden" name="repository" value=(r.repo);
                                        input type="number" min="1" required name="pr" aria-label="Pull request number" placeholder="PR number";
                                        button class="btn" name="action" value="request" {"Review now"}
                                    }
                                }
                            }
                            a class="btn" href="/reviews?tab=github" {"Add repositories"}
                        }
                        a class="btn btn-primary" href="/reviews?tab=agents" {"Set up your agent (optional)"}
                    }
                }
            } @else {
                p class="review-tag" {"01 / 02 · Review model"}
                h1 {"Choose your review model"}
                p {"Start free or choose a paid model. Nitpick never upgrades you automatically."}
                form class="review-card review-form" method="post" action="/reviews" {
                    label class="review-choice plan" {input type="radio" name="model" checked value=(engine::REVIEWER); span {strong {"Free · Two models"} small {"Nemotron 3.5 Super VL reviews. Meta Muse Ember 1.1 verifies. Daily limits apply."}}}
                    label class="review-choice plan" {input type="radio" name="model" value="deepseek/deepseek-v4.1-flash"; span {strong {"Paid · DeepSeek Flash"} small {"Both passes use DeepSeek. Billed by OpenRouter. Set a spending limit."}}}
                    p {"Both options need an OpenRouter account. Authorize Nitpick to create and store an encrypted key. No copying needed."}
                    input type="hidden" name="inline" value="on";
                    button class="btn btn-primary" name="action" value="authorize" {"Connect OpenRouter ↗"}
                    details {
                        summary {"Use an existing API key instead"}
                        label {"OpenRouter key" input name="key" type="password" autocomplete="off" placeholder="sk-or-…";}
                        button class="btn" {"Save and continue"}
                    }
                }
            }
            script defer src=(s.asset_url("setup.js")) {}
        }
    };
    Ok(crate::routes::html(
        if error.is_some() { StatusCode::UNPROCESSABLE_ENTITY } else { StatusCode::OK },
        views::layout(s, Page { title: "Reviews", path: "/reviews", user: Some(user), body }),
    ))
}

pub async fn begin(State(s): State<SharedState>, CurrentUser(user): CurrentUser) -> Result<Response, AppError> {
    if sqlx::query!("SELECT drafts,inline_notes FROM review_settings WHERE user_id=$1", user.id)
        .fetch_optional(&s.pool)
        .await?
        .is_none()
    {
        return Ok(Redirect::to("/reviews").into_response());
    }
    if link::begin(&s, user.id).await.is_err() {
        return render(
            &s,
            &user,
            "github",
            Some("GitHub authorization is unavailable. The app owner must enable Device Flow if it is disabled."),
        )
        .await;
    }
    Ok(Redirect::to("/reviews?tab=github").into_response())
}
pub async fn check(State(s): State<SharedState>, CurrentUser(user): CurrentUser) -> Result<Response, AppError> {
    if link::poll(&s, user.id).await.is_err() {
        return render(
            &s,
            &user,
            "github",
            Some("Could not complete authorization. Check GitHub access and try again."),
        )
        .await;
    }
    Ok(Redirect::to("/reviews?tab=github").into_response())
}
pub async fn progress(State(s): State<SharedState>, CurrentUser(user): CurrentUser) -> Result<Response, AppError> {
    let progress = sqlx::query!(
        r#"SELECT verified_count, cardinality(selected_ids) AS "total!"
        FROM review_link JOIN jobs ON jobs.id=verification_job
        WHERE user_id=$1 AND expires_at>now() AND selected_ids IS NOT NULL AND state IN ('queued','running')"#,
        user.id
    )
    .fetch_optional(&s.pool)
    .await?;
    Ok(([("cache-control", "no-store")], Json(progress.map(|p| json!({"verified":p.verified_count,"total":p.total}))))
        .into_response())
}

pub async fn enable(
    State(s): State<SharedState>,
    CurrentUser(user): CurrentUser,
    Form(fields): Form<Vec<(String, String)>>,
) -> Result<Response, AppError> {
    let ids = fields
        .iter()
        .filter(|(k, _)| k == "repository")
        .map(|(_, v)| v.parse())
        .collect::<Result<Vec<i64>, _>>()
        .map_err(|_| invalid("Invalid selection"))?;
    let mode = parse_mode(fields.iter().find(|(k, _)| k == "mode").map_or("inherit", |(_, v)| v))
        .map_err(|_| invalid("Invalid trigger"))?;
    if link::enqueue(&s.pool, user.id, &ids, mode).await.is_err() {
        return render(&s,&user,"github",Some("Could not queue this selection. Check for an active batch or refresh your GitHub access and try again.")).await;
    }
    Ok(Redirect::to("/reviews").into_response())
}
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Settings {
    key: String,
    model: String,
    verifier_model: Option<String>,
    focus: String,
    inline: Option<String>,
    drafts: Option<String>,
    preferences: Option<String>,
    sticky: Option<String>,
    show_cost: Option<String>,
    docs: Option<String>,
    action: Option<String>,
    repository: String,
    mode: String,
    trigger: Option<String>,
    pr: Option<i64>,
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
    if f.action.as_deref() == Some("mode") {
        set_mode(&s.pool, id, &f.repository, &f.mode).await.map_err(|_| invalid("Unknown repository or trigger"))?;
        return Ok(Redirect::to("/reviews?tab=changed").into_response());
    }
    if f.action.as_deref() == Some("request") {
        let Ok(queued) = github::request(&s.pool, id, &f.repository, f.pr.unwrap_or(0), None).await else {
            return render(&s,&user,"ready",Some("Could not request a review. Check the PR number, repository access and draft settings. Only open same-repository PRs are supported.")).await;
        };
        return Ok(Redirect::to(if queued { "/reviews?tab=queued" } else { "/reviews?tab=duplicate" }).into_response());
    }
    let mut next = "/reviews";
    if f.reset.is_some() {
        sqlx::query!("DELETE FROM review_settings WHERE user_id=$1", id).execute(&s.pool).await?;
    } else if let Some(repo) = f.remove {
        sqlx::query!("DELETE FROM review_repos WHERE owner_id=$1 AND repo=$2", id, repo).execute(&s.pool).await?;
    } else {
        if !valid_model(&f.model)
            || f.verifier_model.as_deref().is_some_and(|m| !m.is_empty() && !valid_model(m))
            || f.focus.len() > 800
        {
            return render(&s, &user, "settings", Some("Use provider/model and a focus of up to 800 bytes.")).await;
        }
        if f.action.as_deref() == Some("authorize") {
            return provider::start(&s, id, &f.model).await;
        }
        next = "/reviews?tab=saved";
        let key = if f.key.is_empty() {
            sqlx::query_scalar!("SELECT secret FROM review_settings WHERE user_id=$1", id)
                .fetch_optional(&s.pool)
                .await?
                .ok_or_else(|| invalid("Enter an OpenRouter key"))?
        } else {
            if !f.key.starts_with("sk-or-") || f.key.len() > 512 {
                return render(&s, &user, "settings", Some("Enter an OpenRouter key beginning with sk-or-.")).await;
            }
            next = "/reviews";
            seal(&master()?, id, &f.key)?
        };
        let prefs = f.preferences.is_some();
        let automatic = match f.trigger.as_deref() {
            None => None,
            Some("automatic") => Some(true),
            Some("manual") => Some(false),
            _ => return Err(invalid("Invalid trigger")),
        };
        let verification = f.verifier_model.as_deref().unwrap_or_else(|| engine::initial_verifier(&f.model));
        sqlx::query!("INSERT INTO review_settings(user_id,secret,model,focus,inline_notes,drafts,sticky,show_cost,docs,verifier_model)
        VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$12) ON CONFLICT(user_id) DO UPDATE SET verifier_model=COALESCE($13,review_settings.verifier_model),secret=$2,model=$3,focus=$4,inline_notes=$5,drafts=$6,
        sticky=CASE WHEN $10 THEN $7 ELSE review_settings.sticky END,
        show_cost=CASE WHEN $10 THEN $8 ELSE review_settings.show_cost END,
        docs=COALESCE($9,review_settings.docs),automatic=COALESCE($11,review_settings.automatic)",id,key,f.model,f.focus,f.inline.is_some(),f.drafts.is_some(),!prefs||f.sticky.is_some(),!prefs||f.show_cost.is_some(),prefs.then_some(f.docs.is_some()),prefs,automatic,verification,f.verifier_model.as_deref()).execute(&s.pool).await?;
    }
    Ok(Redirect::to(next).into_response())
}

#[derive(Deserialize)]
pub struct Input {
    diff: String,
}
async fn review(s: &SharedState, id: Uuid, diff: &str, mut context: engine::Evidence) -> Result<Report> {
    ensure!(!diff.trim().is_empty() && diff.len() <= 100_000, "invalid diff");
    let mut c = sqlx::query!("SELECT secret,model,focus,docs,verifier_model FROM review_settings WHERE user_id=$1", id)
        .fetch_one(&s.pool)
        .await?;
    let key = open(&master()?, id, &mut c.secret)?;
    let sources = if c.docs.unwrap_or(c.model.ends_with(":free")) {
        reference::enrich(diff, &mut context.text).await
    } else {
        vec![]
    };
    let mut report = engine::review(&key, &c.model, &c.verifier_model, &c.focus, diff, context).await?;
    report.sources = sources;
    Ok(report)
}
pub async fn local(
    State(s): State<SharedState>,
    ApiUser(user): ApiUser,
    Json(input): Json<Input>,
) -> Result<Json<Report>, ApiError> {
    if input.diff.trim().is_empty() || input.diff.len() > 100_000 {
        return Err(ApiError::status(StatusCode::BAD_REQUEST, "Send a nonempty diff under 100 KB"));
    }
    review(&s, user.id, &input.diff, Default::default())
        .await
        .map(Json)
        .map_err(|_| ApiError::status(StatusCode::BAD_GATEWAY, "Review failed; check your OpenRouter settings"))
}
pub fn start(s: SharedState) {
    if std::env::var("NITPICK_APP_PEM").is_ok() {
        tokio::spawn(github::events(s.clone()));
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
