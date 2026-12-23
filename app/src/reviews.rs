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

/// The agent page shares `/reviews`; the query keeps its navigation entry distinct.
pub(crate) const AGENTS_PATH: &str = "/reviews?tab=agents";
const INSTALL: &str = "https://github.com/apps/nitpick-sh/installations/new";

// A zero-length secret marks hosted GitHub reviews. Encrypted personal keys
// always contain at least a nonce and tag. Never persist the operator key.
fn hosted_key() -> Option<String> {
    std::env::var("NITPICK_FREE_OPENROUTER_KEY").ok().filter(|v| v.starts_with("sk-or-") && v.len() > 10)
}

fn shared_allowed(github: bool, model: &str, verifier: &str) -> bool {
    github && model == engine::REVIEWER && verifier == engine::REVIEWER && model.ends_with(":free")
}

async fn ensure_settings(pool: &sqlx::PgPool, id: Uuid, hosted: bool) -> Result<bool, AppError> {
    if hosted {
        sqlx::query!(
            "INSERT INTO review_settings(user_id,secret,model,focus,inline_notes,drafts,verifier_model) VALUES ($1,$2,$3,'',true,false,$4) ON CONFLICT DO NOTHING",
            id, b"".as_slice(),engine::REVIEWER,engine::REVIEWER
        ).execute(pool).await?;
        return Ok(true);
    }
    Ok(sqlx::query!("SELECT drafts,inline_notes FROM review_settings WHERE user_id=$1", id)
        .fetch_optional(pool)
        .await?
        .is_some())
}

fn install() -> maud::Markup {
    html! {
        section class="card" {
            h2 {"Install the Nitpick app"}
            p {"GitHub asks which repositories Nitpick may read. Nothing is reviewed until you confirm the list here."}
            div class="actions" {
                @if oauth::enabled() {
                    a class="btn btn-primary" href=(INSTALL) {"Install Nitpick on GitHub ↗"}
                } @else {
                    a id="install-github" class="btn btn-primary" href=(INSTALL) target="_blank" rel="noopener noreferrer" {"Install Nitpick on GitHub ↗"}
                }
            }
        }
        div class="wizard-foot" {
            @if oauth::enabled() {
                form method="post" action="/reviews/github/oauth" {button class="link-button" {"Already installed? Continue with GitHub"}}
            }
            form id="start-link" method="post" action="/reviews/github/start" {
                button class="link-button" { @if oauth::enabled() {"Use a device code instead"} @else {"Already installed? Connect GitHub account"} }
            }
        }
    }
}

/// Where the user is in setup. Finished steps say so in text, not only with a tick.
fn steps(labels: &[&str], current: usize) -> maud::Markup {
    html! {
        ol class="steps" aria-label="Setup progress" {
            @for (index, label) in labels.iter().enumerate() {
                li class=[(index < current).then_some("done")] aria-current=[(index == current).then_some("step")] {
                    span { (label) @if index < current { span class="visually-hidden" {" (done)"} } }
                }
            }
        }
    }
}

fn score(value: i16) -> maud::Markup {
    html! { span class={"score score-" (value.clamp(1, 5))} {(value) "/5"} }
}

pub(crate) async fn overview(s: &SharedState, id: Uuid, notice: &str) -> Result<maud::Markup, AppError> {
    let saved = sqlx::query!("SELECT drafts,inline_notes FROM review_settings WHERE user_id=$1", id)
        .fetch_optional(&s.pool)
        .await?
        .is_some();
    let repos = sqlx::query!(
        r#"SELECT r.repo,r.status,r.automatic,s.automatic AS default_mode,
        COALESCE(r.automatic,s.automatic) AS "effective!", r.reviewer_override,r.verifier_override,
        s.model,s.verifier_model,octet_length(s.secret)>0 AS "personal!",
        h.pr AS "pr?",h.score AS "score?",h.published_at AS "published_at?"
        FROM review_repos r JOIN review_settings s ON s.user_id=r.owner_id
        LEFT JOIN LATERAL (SELECT pr,score,published_at FROM reviewed_heads
          WHERE repo_id=r.repo_id AND published_at IS NOT NULL ORDER BY published_at DESC,pr DESC LIMIT 1) h ON true
        WHERE owner_id=$1 ORDER BY h.published_at DESC NULLS LAST,r.repo"#,
        id
    )
    .fetch_all(&s.pool)
    .await?;
    let message = match notice {
        "queued" => Some((true, "Review queued. Check the pull request for results.")),
        "duplicate" => {
            Some((false, "This commit is already queued or processed. Push a new commit to request another review."))
        }
        "changed" => Some((true, "Repository settings saved.")),
        "failed" => Some((
            false,
            "Could not request a review. Check the PR number, access and draft settings. Only open same-repository PRs are supported.",
        )),
        _ => None,
    };
    let needs_model = hosted_key().is_none();
    Ok(html! {
        @if repos.is_empty() {
            header class="page-head" {
                div {
                    h1 { "Set up your first review" }
                    p { "Nitpick posts a score out of five and suggested fixes on your GitHub pull requests." }
                }
            }
            ol class="checklist" {
                @if needs_model {
                    li class=[saved.then_some("done")] aria-current=[(!saved).then_some("step")] {
                        strong { "Choose a review model" @if saved { span class="visually-hidden" {" (done)"} } }
                        p { "Start on a free model or pick a paid one through OpenRouter." }
                        @if !saved { div class="actions" { a class="btn btn-primary" href="/reviews" { "Set up reviews" } } }
                    }
                }
                li aria-current=[(saved || !needs_model).then_some("step")] {
                    strong { "Connect GitHub" }
                    p { "Install the Nitpick app and choose which repositories it may read." }
                    @if !saved && !needs_model && oauth::enabled() {
                        div class="actions" {
                            a class="btn btn-primary" href=(INSTALL) {"Install Nitpick on GitHub ↗"}
                            a class="text-link" href="/reviews" {"Already installed? Continue with GitHub"}
                        }
                    } @else if saved {
                        div class="actions" { a class="btn btn-primary" href="/reviews" { "Continue with GitHub" } }
                    } @else if !needs_model {
                        div class="actions" { a class="btn btn-primary" href="/reviews" { "Set up reviews" } }
                    }
                }
                li {
                    strong { "Choose repositories" }
                    p { "Confirm which ones Nitpick reviews, automatically or only when you ask." }
                }
                li {
                    strong { "Open a pull request" }
                    p { "The score and suggested fixes appear on the pull request." }
                }
            }
        } @else {
            header class="page-head" {
                div {
                    h1 {"Repositories"}
                    p {(repos.len()) " connected · Latest reviews first"}
                }
                a class="btn btn-primary" href="/reviews?tab=github" {"Add repositories"}
            }
            @if let Some((ok, msg))=message {
                p role=(if ok {"status"} else {"alert"}) class="alert" {(msg)}
            }
            @if repos.iter().all(|r| r.pr.is_none()) {
                p class="callout" {
                    strong {"No reviews yet. "}
                    "Open a pull request in a connected repository, or comment " code {"/nitpick review"} " on an existing one."
                }
            }
            div class="repo-list" {
                @for (index, r) in repos.iter().enumerate() {
                    details class="repo" {
                        summary {
                            span class="repo-main" {
                                span class="repo-title" {(r.repo)}
                                span class="repo-meta" {span class="chip" {(mode_label(r.effective))} " " (status_text(r.effective,&r.status))}
                            }
                            span class="repo-latest" {
                                @if let (Some(pr),Some(value),Some(date))=(r.pr,r.score,r.published_at) {
                                    a href={"https://github.com/" (r.repo) "/pull/" (pr)} {(score(value)) "PR #" (pr)}
                                    time datetime=(date.format(&time::format_description::well_known::Rfc3339).unwrap_or_default()) {
                                        (date.format(time::macros::format_description!("[day] [month repr:short] [year] · [hour]:[minute] UTC")).unwrap_or_default())
                                    }
                                } @else {"No reviews yet"}
                            }
                            span class="repo-toggle" {
                                span aria-hidden="true" {"Settings"}
                                span class="visually-hidden" {"Settings for " (r.repo)}
                                svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true" { path d="m4 6 4 4 4-4" {} }
                            }
                        }
                        div class="repo-body" {
                            section {
                                h3 {"Review a pull request"}
                                form class="form" method="post" action="/reviews" {
                                    input type="hidden" name="repository" value=(r.repo);
                                    label for={"pr-" (index)} {"Pull request number"}
                                    div class="field-row" {
                                        input id={"pr-" (index)} type="number" min="1" required name="pr" placeholder="e.g. 42";
                                        button class="btn" name="action" value="request" {"Review now"}
                                    }
                                    p class="hint" {"One review per commit. You can also comment " code {"/nitpick review"} " on the pull request."}
                                }
                            }
                            section {
                                h3 {"Review settings"}
                                form class="form" method="post" action="/reviews" {
                                    input type="hidden" name="repository" value=(r.repo);
                                    label {"When to review" (mode_input(r.automatic,r.default_mode))}
                                    @if r.personal {
                                        label {"Reviewer model" input name="model" placeholder=(r.model) value=[r.reviewer_override.as_deref()] maxlength="120";}
                                        label {"Verifier model" input name="verifier_model" placeholder=(if r.verifier_model.is_empty(){"Same as reviewer"}else{&r.verifier_model}) value=[r.verifier_override.as_deref()] maxlength="120";}
                                        p class="hint" {"Leave a model blank to follow your account settings. Paid models use your OpenRouter key."}
                                    } @else {
                                        p class="hint" {"Using the free models. Add your own OpenRouter key in " a href="/settings#reviews" {"account settings"} " to choose others."}
                                    }
                                    button class="btn btn-primary" name="action" value="repository" {"Save settings"}
                                }
                            }
                            div class="repo-foot" {
                                a class="text-link" href={"https://github.com/" (r.repo) "/pulls"} {"Open pull requests on GitHub ↗"}
                                details {
                                    summary {"Disconnect repository"}
                                    p class="hint" {"This removes review history and settings for this repository."}
                                    form method="post" action="/reviews" {button class="btn btn-danger btn-sm" name="remove" value=(r.repo) {"Confirm disconnect"}}
                                }
                            }
                        }
                    }
                }
            }
            p class="list-note" {"Each commit is reviewed once. Push a new commit to get another review."}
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
    pub(crate) tab: String,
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
    html! {select name="mode" {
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

pub(crate) async fn preferences(s: &SharedState, id: Uuid, error: bool) -> Result<maud::Markup, AppError> {
    let cfg=sqlx::query!("SELECT model,focus,inline_notes,drafts,sticky,show_cost,docs,automatic,verifier_model,octet_length(secret)=0 AS \"shared!\" FROM review_settings WHERE user_id=$1",id).fetch_optional(&s.pool).await?;
    Ok(html! {
        div class="panel-head" {
            h3 id="reviews-heading" {"Review preferences"}
            p class="muted small" {"Defaults for every connected repository. Override the trigger or models per repository on the dashboard."}
        }
        @if let Some(cfg)=cfg {
            @let shared=cfg.shared;
            form method="post" action="/reviews" class="form" {
                input type="hidden" name="preferences" value="yes";
                fieldset {
                    legend {"When to review"}
                    div class="choice-cards" {
                        label class="option" {input type="radio" name="trigger" value="automatic" checked[cfg.automatic]; "Automatic" small {"Review open pull requests and every new commit."}}
                        label class="option" {input type="radio" name="trigger" value="manual" checked[!cfg.automatic]; "Manual" small {"Only when you ask, from the dashboard or with /nitpick review."}}
                    }
                    p class="hint" {"Reviews in progress will finish."}
                }
                label { "What should reviews focus on?"
                    textarea name="focus" maxlength="800" {(cfg.focus)}
                    span class="hint" {"Optional. Up to 800 characters."}
                }
                fieldset {
                    legend {"GitHub comments"}
                    div class="option-list" {
                        label class="option" {input type="checkbox" name="sticky" checked[cfg.sticky]; "Keep one updated summary per pull request" small {"Turn off to post a separate review for each commit. Existing comments stay on GitHub."}}
                        label class="option" {input type="checkbox" name="inline" checked[cfg.inline_notes]; "Inline suggestions"}
                        label class="option" {input type="checkbox" name="drafts" checked[cfg.drafts]; "Review drafts"}
                        label class="option" {input type="checkbox" name="show_cost" checked[cfg.show_cost]; "Show total OpenRouter cost in the updated summary" small {"Visible to everyone who can read the PR. Changes apply on the next review."}}
                        label class="option" {input type="checkbox" name="docs" checked[cfg.docs.unwrap_or(cfg.model.ends_with(":free"))]; "Look up upstream documentation" small {"GitHub sees the docs requested, not your patch. Extra context can increase costs."}}
                    }
                }
                details class="disclosure section-rule" open[error] {
                    summary { @if shared {"Free models · Use your own key"} @else {"Models and OpenRouter key"} }
                    div class="stack" {
                        @if shared { p class="hint" {"Nitpick covers GitHub reviews on the default free models. Add your own key for other models or local diffs."} }
                        p class="callout" {"Changing models affects all repositories except those with an override. For just one, use " a href="/dashboard" {"repository settings"} "."}
                        datalist id="review-models" {
                            option value=(engine::REVIEWER) {"Nemotron 3.5 Super VL · Free"}
                            option value="deepseek/deepseek-v4.1-flash" {"DeepSeek Flash · Paid"}
                        }
                        label { "1 · Reviewer" input name="model" list="review-models" value=(cfg.model) required maxlength="120"; }
                        label { "2 · Verifier" input name="verifier_model" list="review-models" value=(cfg.verifier_model) placeholder="Same as reviewer" maxlength="120";
                            span class="hint" {"The verifier checks the draft against the code and decides what to publish. Leave blank to reuse the reviewer."}
                        }
                        label { "Personal OpenRouter key" input type="password" name="key" autocomplete="off" placeholder="Leave blank to keep your current key";
                            span class="hint" {"Both models receive code. Models without :free may incur charges."}
                        }
                    }
                }
                button class="btn btn-primary" {"Save preferences"}
            }
            details class="section-rule settings-reset" {
                summary {"Disconnect everything"}
                p class="hint" {"Removes your OpenRouter key and disconnects every repository, including review history."}
                form method="post" action="/reviews" {button class="btn btn-danger btn-sm" name="reset" value="yes" {"Remove key and disconnect all repositories"}}
            }
        } @else {
            p class="muted" {"Connect GitHub first, then set your defaults here."}
            a class="btn" href="/reviews" {"Set up reviews"}
        }
    })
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
    if tab == "settings" && error.is_none() {
        return Ok(Redirect::to("/settings#reviews").into_response());
    }
    if tab == "agents" {
        let body = html! {section class="page app-page slim" {
            header class="page-head" {
                div {
                    h1 {"Connect a coding agent"}
                    p {"Let your agent ask Nitpick to review a diff before you open a pull request."}
                }
            }
            section class="card"{
                p {"Paste this prompt into an agent that supports remote MCP. Approve access only for agents you trust."}
                pre id="agent-prompt" class="copy-block" {(PROMPT)}
                div class="actions" { button class="btn btn-primary" type="button" id="copy-prompt" {"Copy prompt"} }
                p class="hint" {"Local diffs require a personal key in " a href="/settings#reviews" {"account settings"} "."}
                details {summary {"Use the API instead"} p {"Create a " a href="/settings#api-keys" {"personal token"} " for " code {"POST /api/v1/reviews"} ". Send a JSON diff with the token as a bearer credential."}}
            }
            script defer src=(s.asset_url("setup.js")) {}
        }};
        return Ok(crate::routes::html(
            StatusCode::OK,
            views::layout(s, Page { title: "Agent setup", path: AGENTS_PATH, user: Some(user), body }),
        ));
    }
    if !repos.is_empty()
        && tab != "github"
        && error.is_none()
        && !(tab.is_empty() && link.as_ref().is_some_and(|l| l.selected_ids.is_some()))
    {
        return Ok(Redirect::to("/dashboard").into_response());
    }
    let selected = link.as_ref().and_then(|l| l.selected_ids.as_deref()).unwrap_or_default();
    let shared = if settings.is_some() {
        sqlx::query_scalar!("SELECT secret FROM review_settings WHERE user_id=$1", user.id)
            .fetch_optional(&s.pool)
            .await?
            .is_some_and(|v| v.is_empty())
    } else {
        false
    };
    let editing = tab == "settings" && settings.is_some();
    let choosing = link
        .as_ref()
        .is_some_and(|l| l.pending || l.choices.as_ref().and_then(Value::as_array).is_some_and(|a| !a.is_empty()));
    // The model step exists only where a personal key is the way in.
    let model_step = hosted_key().is_none() || matches!(tab, "model" | "retry") || (settings.is_some() && !shared);
    let labels: &[&str] = if model_step {
        &["Choose a model", "Connect GitHub", "Choose repositories"]
    } else {
        &["Connect GitHub", "Choose repositories"]
    };
    let current = match (settings.is_some() || !model_step, choosing) {
        (false, _) => 0,
        (true, false) => labels.len() - 2,
        (true, true) => labels.len() - 1,
    };
    let body = html! {
        section class="page wizard" {
            @if editing {
                a class="back-link" href="/settings#reviews" {"← Account settings"}
            } @else {
                @if !repos.is_empty() { a class="back-link" href="/dashboard" {"← Repositories"} }
                (steps(labels, current))
            }
            @if let Some(msg)=error { p role="alert" class="alert" {(msg)} }
            @if tab=="retry" { p role="alert" class="alert" {"OpenRouter authorization was cancelled or expired. Try again or enter a key."} }
            @if editing {
                section class="panel" {(preferences(s,user.id,true).await?)}
            } @else if let Some(cfg)=settings {
                @if let Some(batch)=link.as_ref().filter(|l|l.pending) {
                    h1 {"Verifying access"}
                    p {"Nitpick checks that you administer each repository before connecting it."}
                    section class="card" {
                        div class="progress-title" {
                            span class="spinner" aria-hidden="true" {}
                            h2 id="verification-progress" role="status" {"Verifying " (batch.verified_count) " of " (selected.len()) " repositories"}
                        }
                        p {"You can close this page. We'll connect the repositories together once all checks pass."}
                    }
                    div class="wizard-foot" { a class="text-link" href="/reviews" {"Check progress"} }
                } @else if let Some(code)=link.as_ref().and_then(|l|l.display_code.as_ref()) {
                    h1 {"Authorize Nitpick"}
                    p {"Enter this one-time code on GitHub. Only enter codes you requested here."}
                    section class="card" {
                        code class="device-code" {(code)}
                        div class="actions" {
                            a class="btn btn-primary" href="https://github.com/login/device" target="_blank" rel="noopener noreferrer" {"Open GitHub to authorize ↗"}
                        }
                        p role="status" class="hint" {"Waiting for GitHub approval. This page will advance automatically."}
                    }
                    div class="wizard-foot" {
                        form id="check-github" method="post" action="/reviews/github/check" {
                            button class="link-button" {"Check authorization"}
                        }
                        form method="post" action="/reviews/github/start" {button class="link-button" {"Request another code"}}
                    }
                } @else if let Some(choices)=link.as_ref().and_then(|l|l.choices.as_ref()).and_then(Value::as_array).filter(|a|!a.is_empty()) {
                    @let retry = link.as_ref().is_some_and(|l|l.selected_ids.is_some());
                    @let available = choices.iter().filter(|v| !repos.iter().any(|r|Some(r.repo.as_str())==v["repo"].as_str())).collect::<Vec<_>>();
                    h1 {"Choose repositories"}
                    p {"Signed in as " strong {(link.as_ref().and_then(|l|l.login.as_deref()).unwrap_or_default())} "."}
                    form method="post" action="/reviews/github/enable" class="card form" {
                        @if retry {
                            p role="alert" class="alert" {"We couldn't verify the whole selection. No repositories were added. Check admin access and existing connections, then retry or change the selection."}
                        }
                        @if available.is_empty() {p {"All repositories are already connected."}} @else {
                        @if available.len()>50 {p class="hint" {"Connect up to 50 at a time. Use Add repositories for the rest."}}
                        details class="picker" open[retry || !shared || available.len()>50] {
                        summary {span id="selection" role="status" {(if retry {selected.len()} else {available.len().min(50)}) " of " (available.len()) " selected"} small {" · Edit repositories"}}
                        div class="picker-tools" {
                            label { span class="visually-hidden" {"Filter repositories"} input id="repo-filter" type="search" placeholder="Search owner or repository"; }
                            button id="repo-all" type="button" class="btn" hidden { "Select all" }
                        }
                        div class="repo-options" {
                        @for (index,v) in available.iter().enumerate() {
                            label {input type="checkbox" name="repository" value=(v["id"]) checked[if retry {v["id"].as_i64().is_some_and(|id|selected.contains(&id))} else {index<50}]; (v["repo"].as_str().unwrap_or_default()) }
                        }
                        }
                        }
                        label {"When to review" (mode_input(link.as_ref().and_then(|l|l.selected_mode),cfg.automatic))
                            span class="hint" {"Automatic includes open PRs and new commits from this repo. Manual waits for your request."}
                        }
                        p class="fine-print" {"Patches and code excerpts go to OpenRouter and model providers. PR readers see reviews and any displayed costs."}
                        p class="fine-print" { @if shared {"Free models · Shared limits apply. No paid fallback."} @else {"Uses your OpenRouter key. Charges may apply."} }
                        button class="btn btn-primary btn-block" id="confirm-repos" {"Continue"}
                        }
                    }
                    div class="wizard-foot" {
                        span {"Missing a repository?"}
                        a class="text-link" href=(INSTALL) target="_blank" rel="noopener noreferrer" {"Manage GitHub access ↗"}
                        form method="post" action=(if oauth::enabled(){"/reviews/github/oauth"}else{"/reviews/github/start"}) {button class="link-button" {"Refresh repository list"}}
                    }
                } @else {
                    h1 {"Connect GitHub"}
                    @if link.is_some() {
                        p role="status" class="alert" {"No eligible repositories found. Check admin access and installation approval."}
                    } @else {
                        p { @if shared {"Free pull request reviews. No API key needed."} @else {"Choose where Nitpick reviews pull requests."} }
                    }
                    (install())
                }
            } @else if hosted_key().is_some() && !matches!(tab,"model"|"retry"|"settings") {
                h1 {"Connect GitHub"}
                p {"Free pull request reviews. No API key needed."}
                (install())
                div class="wizard-foot" { a class="text-link" href="/reviews?tab=model" {"Use my own OpenRouter key"} }
            } @else {
                h1 {"Choose your review model"}
                p {"Start free or choose a paid model. Nitpick never upgrades you automatically."}
                form class="card form" method="post" action="/reviews" {
                    div class="choice-cards stacked" {
                        label class="option" {input type="radio" name="model" checked value=(engine::REVIEWER); "Free · Two passes" small {"Nemotron 3.5 Super VL reviews, then checks its own findings. Daily limits apply."}}
                        label class="option" {input type="radio" name="model" value="deepseek/deepseek-v4.1-flash"; "Paid · DeepSeek Flash" small {"Both passes use DeepSeek. Billed by OpenRouter. Set a spending limit."}}
                    }
                    p class="hint" {"Both options need an OpenRouter account. Authorize Nitpick to create and store an encrypted key. No copying needed."}
                    input type="hidden" name="inline" value="on";
                    button class="btn btn-primary btn-block" name="action" value="authorize" {"Connect OpenRouter ↗"}
                    details {
                        summary {"Use an existing API key instead"}
                        div class="stack" {
                            label {"OpenRouter key" input name="key" type="password" autocomplete="off" placeholder="sk-or-…";}
                            button class="btn" {"Save and continue"}
                        }
                    }
                }
                @if hosted_key().is_some() { div class="wizard-foot" { a class="text-link" href="/reviews" {"Use the free models instead"} } }
            }
            script defer src=(s.asset_url("setup.js")) {}
        }
    };
    Ok(crate::routes::html(
        if error.is_some() { StatusCode::UNPROCESSABLE_ENTITY } else { StatusCode::OK },
        views::layout(s, Page { title: "Review setup", path: "/reviews", user: Some(user), body }),
    ))
}

pub async fn begin(State(s): State<SharedState>, CurrentUser(user): CurrentUser) -> Result<Response, AppError> {
    if !ensure_settings(&s.pool, user.id, hosted_key().is_some()).await? {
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
    if ids.is_empty() {
        return render(&s, &user, "github", Some("Select at least one repository to continue.")).await;
    }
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
    if f.action.as_deref() == Some("repository") {
        let mode = parse_mode(&f.mode).map_err(|_| invalid("Unknown trigger"))?;
        let model = (!f.model.is_empty()).then_some(f.model.as_str());
        let verifier = f.verifier_model.as_deref().filter(|v| !v.is_empty());
        if model.into_iter().chain(verifier).any(|m| !valid_model(m)) {
            return Err(invalid("Use provider/model or leave blank for the account default."));
        }
        let result = sqlx::query!(
            "UPDATE review_repos r SET automatic=$3,reviewer_override=$4,verifier_override=$5
            FROM review_settings s WHERE r.owner_id=s.user_id AND r.owner_id=$1 AND r.repo=$2
            AND (octet_length(s.secret)>0 OR ($4::text IS NULL AND $5::text IS NULL))",
            id,
            f.repository,
            mode,
            model,
            verifier
        )
        .execute(&s.pool)
        .await?;
        if result.rows_affected() != 1 {
            return Err(invalid("Check repository access and personal OpenRouter key."));
        }
        return Ok(Redirect::to("/dashboard?tab=changed").into_response());
    }
    if f.action.as_deref() == Some("mode") {
        set_mode(&s.pool, id, &f.repository, &f.mode).await.map_err(|_| invalid("Unknown repository or trigger"))?;
        return Ok(Redirect::to("/dashboard?tab=changed").into_response());
    }
    if f.action.as_deref() == Some("request") {
        let Ok(queued) = github::request(&s.pool, id, &f.repository, f.pr.unwrap_or(0), None).await else {
            return Ok(Redirect::to("/dashboard?tab=failed").into_response());
        };
        return Ok(
            Redirect::to(if queued { "/dashboard?tab=queued" } else { "/dashboard?tab=duplicate" }).into_response()
        );
    }
    let mut next = "/dashboard";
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
        next = "/settings?saved=reviews#reviews";
        let key = if f.key.is_empty() {
            sqlx::query_scalar!("SELECT secret FROM review_settings WHERE user_id=$1", id)
                .fetch_optional(&s.pool)
                .await?
                .ok_or_else(|| invalid("Enter an OpenRouter key"))?
        } else {
            if !f.key.starts_with("sk-or-") || f.key.len() > 512 {
                return render(&s, &user, "settings", Some("Enter an OpenRouter key beginning with sk-or-.")).await;
            }
            if f.preferences.is_none() {
                next = "/reviews";
            }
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
        if key.is_empty() && !shared_allowed(true, &f.model, verification) {
            return render(&s, &user, "settings", Some("Add a personal OpenRouter key to change models.")).await;
        }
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
async fn review(
    s: &SharedState,
    id: Uuid,
    diff: &str,
    mut context: engine::Evidence,
    repo: Option<i64>,
) -> Result<Report> {
    ensure!(!diff.trim().is_empty() && diff.len() <= 100_000, "invalid diff");
    let mut c = sqlx::query!(
        r#"SELECT secret,COALESCE(reviewer_override,model) AS "model!",focus,docs,
        COALESCE(verifier_override,verifier_model) AS "verifier_model!"
        FROM review_settings s LEFT JOIN review_repos r ON r.owner_id=s.user_id AND r.repo_id=$2
        WHERE s.user_id=$1 AND ($2 IS NULL OR r.repo_id IS NOT NULL)"#,
        id,
        repo
    )
    .fetch_one(&s.pool)
    .await?;
    let key = if c.secret.is_empty() {
        ensure!(shared_allowed(repo.is_some(), &c.model, &c.verifier_model), "personal key required");
        hosted_key().context("free reviews unavailable")?
    } else {
        open(&master()?, id, &mut c.secret)?
    };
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
    review(&s, user.id, &input.diff, Default::default(), None)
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

#[test]
fn shared_route_is_github_only_and_pins_both_passes() {
    assert!(shared_allowed(true, engine::REVIEWER, engine::REVIEWER));
    assert!(!shared_allowed(false, engine::REVIEWER, engine::REVIEWER));
    assert!(!shared_allowed(true, "other/model:free", engine::REVIEWER));
    assert!(!shared_allowed(true, engine::REVIEWER, "paid/model"));
}

#[sqlx::test(migrations = "../migrations")]
async fn hosted_setup_is_opt_in_for_operators_and_preserves_personal_keys(pool: sqlx::PgPool) -> Result<()> {
    let id = Uuid::now_v7();
    sqlx::query!("INSERT INTO users (id, email, password_hash) VALUES ($1, $2, 'unused')", id, "hosted@example.com")
        .execute(&pool)
        .await?;
    assert!(!ensure_settings(&pool, id, false).await.unwrap());
    assert!(ensure_settings(&pool, id, true).await.unwrap());
    let cfg = sqlx::query!("SELECT secret,model,focus,docs,verifier_model FROM review_settings WHERE user_id=$1", id)
        .fetch_one(&pool)
        .await?;
    assert!(cfg.secret.is_empty() && shared_allowed(true, &cfg.model, &cfg.verifier_model));
    sqlx::query!("INSERT INTO review_settings VALUES ($1,$2,$3,$4,$5,$6) ON CONFLICT(user_id) DO UPDATE SET secret=$2,model=$3,focus=$4,inline_notes=$5,drafts=$6",id,b"personal".as_slice(),"test/mock","",true,false).execute(&pool).await?;
    assert!(ensure_settings(&pool, id, true).await.unwrap());
    assert_eq!(
        sqlx::query_scalar!("SELECT secret FROM review_settings WHERE user_id=$1", id).fetch_one(&pool).await?,
        b"personal"
    );
    Ok(())
}
