//! Authenticate the exact bytes before parsing. Only persist routing metadata.
//! The worker fetches the PR again with a repository-scoped installation token.
use super::*;
use axum::{body::Bytes, http::HeaderMap};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

fn verified(key: &[u8], header: &str, body: &[u8]) -> bool {
    let Some(tag) = header.strip_prefix("sha256=").filter(|s| s.len() == 64).and_then(|s| hex::decode(s).ok()) else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(key) else { return false };
    mac.update(body);
    mac.verify_slice(&tag).is_ok()
}

struct Head<'a> {
    rid: i64,
    installation: i64,
    pr: i64,
    sha: &'a str,
    draft: bool,
}
fn head(v: &Value) -> Option<Head<'_>> {
    if !matches!(v["action"].as_str()?, "opened" | "synchronize" | "reopened" | "ready_for_review") {
        return None;
    }
    let rid = v["repository"]["id"].as_i64()?;
    let pr = &v["pull_request"];
    let sha = pr["head"]["sha"].as_str()?;
    if pr["state"] != "open"
        || pr["head"]["repo"]["id"] != rid
        || pr["base"]["repo"]["id"] != rid
        || sha.len() != 40
        || !sha.bytes().all(|c| c.is_ascii_hexdigit())
    {
        return None;
    }
    Some(Head {
        rid,
        installation: v["installation"]["id"].as_i64()?,
        pr: pr["number"].as_i64()?,
        sha,
        draft: pr["draft"].as_bool().unwrap_or(false),
    })
}

async fn enqueue(pool: &sqlx::PgPool, h: Head<'_>) -> Result<bool, sqlx::Error> {
    let res = sqlx::query!(
        "INSERT INTO review_events(repo_id,pr,sha)
        SELECT r.repo_id,$2,$3 FROM review_repos r JOIN review_settings s ON s.user_id=r.owner_id
        WHERE r.repo_id=$1 AND r.installation=$4 AND (NOT $5::boolean OR s.drafts)
        AND NOT EXISTS(SELECT 1 FROM reviewed_heads WHERE repo_id=$1 AND pr=$2 AND sha=$3)
        ON CONFLICT DO NOTHING",
        h.rid,
        h.pr,
        h.sha,
        h.installation,
        h.draft
    )
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

pub async fn receive(State(s): State<SharedState>, headers: HeaderMap, body: Bytes) -> Result<StatusCode, AppError> {
    let Some(secret) = std::env::var("NITPICK_WEBHOOK_SECRET").ok().filter(|v| v.trim().len() >= 32) else {
        return Ok(StatusCode::SERVICE_UNAVAILABLE);
    };
    let get = |name: &str| headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or_default();
    if !verified(secret.as_bytes(), get("x-hub-signature-256"), &body) {
        return Ok(StatusCode::UNAUTHORIZED);
    }
    if get("x-github-event") != "pull_request" {
        return Ok(StatusCode::NO_CONTENT);
    }
    let Ok(v) = serde_json::from_slice::<Value>(&body) else { return Ok(StatusCode::BAD_REQUEST) };
    if let Some(h) = head(&v)
        && enqueue(&s.pool, h).await?
    {
        return Ok(StatusCode::ACCEPTED);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn github_signature_vector() {
        let sig = "sha256=757107ea0eb2509fc211221cce984b8a37570b6d7586c22c46f4379c8b043e17";
        let key = b"It's a Secret to Everybody";
        assert!(verified(key, sig, b"Hello, World!"));
        assert!(!verified(key, sig, b"Hello, World! "));
        assert!(!verified(key, "", b"Hello, World!"));
    }
    #[test]
    fn only_open_same_repo_heads() {
        let mut v = json!({"action":"synchronize","installation":{"id":11},"repository":{"id":3},
          "pull_request":{"state":"open","number":42,"head":{"repo":{"id":3},"sha":"a".repeat(40)},"base":{"repo":{"id":3}}}});
        assert_eq!(head(&v).unwrap().pr, 42);
        v["action"] = json!("closed");
        assert!(head(&v).is_none());
        v["action"] = json!("ready_for_review");
        v["pull_request"]["head"]["repo"]["id"] = json!(4);
        assert!(head(&v).is_none());
    }

    #[sqlx::test(migrations = "../migrations")]
    async fn queue_is_scoped_and_idempotent(pool: sqlx::PgPool) {
        let id = Uuid::now_v7();
        let email = "event@example.com";
        sqlx::query!("INSERT INTO users (id, email, password_hash) VALUES ($1, $2, 'unused')", id, email)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query!("INSERT INTO review_settings VALUES ($1,$2,$3,$4,$5,$6) ON CONFLICT(user_id) DO UPDATE SET secret=$2,model=$3,focus=$4,inline_notes=$5,drafts=$6",id,b"dummy".as_slice(),"test/mock","",true,false).execute(&pool).await.unwrap();
        let event = |installation, draft| Head { rid: 1, pr: 12, installation, sha: "a", draft };
        assert!(!enqueue(&pool, event(2, false)).await.unwrap());
        sqlx::query!(
            "INSERT INTO review_repos (repo_id,owner_id,repo,installation) VALUES ($1,$2,$3,$4) ON CONFLICT DO NOTHING",
            1_i64,
            id,
            "demo/repo",
            2_i64
        )
        .execute(&pool)
        .await
        .unwrap();
        assert!(!enqueue(&pool, event(9, false)).await.unwrap());
        assert!(!enqueue(&pool, event(2, true)).await.unwrap());
        assert!(enqueue(&pool, event(2, false)).await.unwrap());
        assert!(!enqueue(&pool, event(2, false)).await.unwrap());
    }
}
