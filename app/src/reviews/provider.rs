use super::*;
use axum::extract::Query;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use sha2::{Digest, Sha256};

pub(super) fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

pub(super) async fn start(s: &SharedState, id: Uuid, model: &str) -> Result<Response, AppError> {
    let mut random = [0u8; 32];
    getrandom::fill(&mut random).map_err(|_| invalid("Try again"))?;
    let verifier = URL_SAFE_NO_PAD.encode(random);
    let sealed = seal(&master()?, id, &verifier)?;
    sqlx::query!("INSERT INTO provider_link VALUES($1,$2,$3,now()+interval '10 minutes')
        ON CONFLICT(user_id) DO UPDATE SET verifier=EXCLUDED.verifier,model=EXCLUDED.model,expires_at=EXCLUDED.expires_at",
        id,sealed,model).execute(&s.pool).await?;
    let callback = format!("{}/reviews/openrouter", s.cfg.site_url.trim_end_matches('/'));
    let mut url = reqwest::Url::parse("https://openrouter.ai/auth").expect("static URL");
    url.query_pairs_mut()
        .append_pair("callback_url", &callback)
        .append_pair("code_challenge", &challenge(&verifier))
        .append_pair("code_challenge_method", "S256");
    Ok(Redirect::to(url.as_str()).into_response())
}

#[derive(Deserialize)]
pub struct Callback {
    code: Option<String>,
}

pub async fn finish(
    State(s): State<SharedState>,
    CurrentUser(user): CurrentUser,
    Query(q): Query<Callback>,
) -> Result<Response, AppError> {
    let id = user.id;
    let Some(mut pending) =
        sqlx::query!("DELETE FROM provider_link WHERE user_id=$1 AND expires_at>now() RETURNING verifier,model", id)
            .fetch_optional(&s.pool)
            .await?
    else {
        return Ok(Redirect::to("/reviews").into_response());
    };
    let verifier = open(&master()?, id, &mut pending.verifier)?;
    let result =
        async {
            let v=github::client()?.post("https://openrouter.ai/api/v1/auth/keys")
            .json(&json!({"code":q.code.context("cancelled")?,"code_verifier":verifier,"code_challenge_method":"S256"}))
            .send().await?.error_for_status()?.json::<Value>().await?;
            let key = v["key"].as_str().context("missing key")?;
            ensure!(key.starts_with("sk-or-"), "unexpected key");
            seal(&master()?, id, key)
        }
        .await;
    let Ok(key) = result else { return Ok(Redirect::to("/reviews?tab=retry").into_response()) };
    sqlx::query!(
        "INSERT INTO review_settings(user_id,secret,model,focus,inline_notes,drafts,verifier_model) VALUES ($1,$2,$3,'',true,false,$4) ON CONFLICT DO NOTHING",
        id,
        key,
        pending.model,engine::initial_verifier(&pending.model)
    )
    .execute(&s.pool)
    .await?;
    Ok(Redirect::to("/reviews").into_response())
}

#[test]
fn s256_vector() {
    assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
}
