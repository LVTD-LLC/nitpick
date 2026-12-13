//! Browser authorization is deliberately separate from GitHub sign-in.
//! Installation callbacks are hints only: start a session-bound PKCE flow
//! rather than trusting an installation ID or a code without our state.
use super::*;
use axum::{extract::Query, http::HeaderMap};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

const FAILED: &str = "/reviews?tab=github&error=oauth";

fn secret() -> Option<String> {
    std::env::var("NITPICK_GITHUB_CLIENT_SECRET").ok().filter(|v| v.trim().len() >= 20)
}
pub(super) fn enabled() -> bool {
    secret().is_some()
}

fn callback_url(s: &SharedState) -> String {
    format!("{}/reviews/github/callback", s.cfg.site_url.trim_end_matches('/'))
}

fn hash(session: &str, state: &str) -> Vec<u8> {
    Sha256::digest([session.as_bytes(), b":", state.as_bytes()].concat()).to_vec()
}

fn random() -> Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| anyhow::anyhow!("randomness unavailable"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

pub async fn start(
    State(s): State<SharedState>,
    CurrentUser(user): CurrentUser,
    headers: HeaderMap,
) -> Result<Redirect, AppError> {
    if !enabled()
        || sqlx::query!("SELECT drafts,inline_notes FROM review_settings WHERE user_id=$1", user.id)
            .fetch_optional(&s.pool)
            .await?
            .is_none()
    {
        return Ok(Redirect::to("/reviews"));
    }
    let session = app_auth::sessions::token_from_headers(&headers).context("missing session")?;
    let state = random()?;
    let verifier = random()?;
    let encrypted = seal(&master()?, user.id, &verifier)?;
    let digest = hash(session, &state);
    sqlx::query!("INSERT INTO review_oauth VALUES($1,$2,$3,now()+interval '10 minutes')
        ON CONFLICT(user_id) DO UPDATE SET token_hash=EXCLUDED.token_hash,verifier=EXCLUDED.verifier,expires_at=EXCLUDED.expires_at",
        user.id,digest,encrypted).execute(&s.pool).await?;
    let mut url = reqwest::Url::parse("https://github.com/login/oauth/authorize").expect("static endpoint");
    url.query_pairs_mut()
        .append_pair("client_id", link::CLIENT)
        .append_pair("redirect_uri", &callback_url(&s))
        .append_pair("state", &state)
        .append_pair("code_challenge", &provider::challenge(&verifier))
        .append_pair("code_challenge_method", "S256");
    Ok(Redirect::to(url.as_str()))
}

#[derive(Deserialize)]
pub struct Callback {
    state: Option<String>,
    code: Option<String>,
    installation_id: Option<i64>,
    error: Option<String>,
}

pub async fn finish(
    State(s): State<SharedState>,
    CurrentUser(user): CurrentUser,
    headers: HeaderMap,
    Query(q): Query<Callback>,
) -> Result<Redirect, AppError> {
    if q.error.is_some() {
        return Ok(Redirect::to(FAILED));
    }
    if q.state.is_none() && q.installation_id.is_some() {
        return start(State(s), CurrentUser(user), headers).await;
    }
    let (Some(state), Some(code), Some(session), Some(secret)) =
        (q.state, q.code, app_auth::sessions::token_from_headers(&headers), secret())
    else {
        return Ok(Redirect::to(FAILED));
    };
    let digest = hash(session, &state);
    let Some(mut blob) = sqlx::query_scalar!(
        "DELETE FROM review_oauth WHERE user_id=$1 AND token_hash=$2 AND expires_at>now() RETURNING verifier",
        user.id,
        digest
    )
    .fetch_optional(&s.pool)
    .await?
    else {
        return Ok(Redirect::to(FAILED));
    };
    let verifier = open(&master()?, user.id, &mut blob)?;
    let result = async {
        let http = github::client()?;
        let body = http
            .post(link::TOKEN)
            .header("Accept", "application/json")
            .form(&[
                ("client_id", link::CLIENT),
                ("client_secret", &secret),
                ("code", &code),
                ("code_verifier", &verifier),
                ("redirect_uri", &callback_url(&s)),
            ])
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;
        link::discover(&http, body["access_token"].as_str().context("missing token")?).await
    }
    .await;
    let Ok((github_id, login, choices)) = result else { return Ok(Redirect::to(FAILED)) };
    sqlx::query!("INSERT INTO review_link(user_id,github_id,login,choices,expires_at)
        VALUES($1,$2,$3,$4,now()+interval '20 minutes')
        ON CONFLICT(user_id) DO UPDATE SET github_id=$2,login=$3,choices=$4,challenge=NULL,display_code=NULL,expires_at=EXCLUDED.expires_at,
        verification_job=NULL,selected_ids=NULL,selected_mode=NULL,verified_count=0",
        user.id,github_id,login,choices).execute(&s.pool).await?;
    Ok(Redirect::to("/reviews?tab=github"))
}

#[test]
fn state_is_bound_to_browser_session() {
    assert_ne!(hash("one", "state"), hash("two", "state"));
    assert_ne!(hash("one", "state"), hash("one", "another"));
}
