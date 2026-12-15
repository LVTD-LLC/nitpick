mod summary;
use super::*;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use reqwest::{Client, RequestBuilder};

pub(super) fn client() -> Result<Client> {
    Ok(Client::builder()
        .user_agent("nitpick-sh")
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()?)
}
fn app_post(http: &Client, path: &str) -> Result<RequestBuilder> {
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    let pem = std::env::var("NITPICK_APP_PEM")?.replace("\\n", "\n");
    let token = encode(
        &Header::new(Algorithm::RS256),
        &json!({"iss":"5952876","iat":now-60,"exp":now+480}),
        &EncodingKey::from_rsa_pem(pem.as_bytes())?,
    )?;
    let url = format!("https://api.github.com/{path}");
    Ok(http.post(url).timeout(Duration::from_secs(10)).bearer_auth(token))
}
struct Repo {
    url: String,
    token: String,
    http: Client,
}
impl Repo {
    async fn connect(http: Client, repo: &str, installation: i64, rid: i64) -> Result<Self> {
        ensure!(repo.split('/').count() == 2 && repo.split('/').all(engine::component), "invalid name");
        let reply = app_post(&http, &format!("app/installations/{installation}/access_tokens"))?
            .json(&json!({"repository_ids":[rid]}))
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;
        let conn = Self {
            url: format!("https://api.github.com/repos/{repo}"),
            http,
            token: reply["token"].as_str().context("token")?.into(),
        };
        let meta =
            conn.http.get(&conn.url).bearer_auth(&conn.token).send().await?.error_for_status()?.json::<Value>().await?;
        ensure!(meta["id"] == rid, "repository changed");
        Ok(conn)
    }
    fn get(&self, path: &str) -> RequestBuilder {
        self.http.get(format!("{}/{path}", self.url)).bearer_auth(&self.token)
    }
    async fn json(&self, path: &str) -> Result<Value> {
        Ok(self.get(path).send().await?.error_for_status()?.json().await?)
    }
}
fn admin(permission: &Value, uid: i64) -> bool {
    permission["user"]["id"] == uid && permission["permission"] == "admin"
}

async fn checked(http: Client, repo: &str, installation: i64, rid: i64, uid: i64, login: &str) -> Result<Repo> {
    ensure!(engine::component(login), "invalid login");
    let c = Repo::connect(http, repo, installation, rid).await?;
    ensure!(admin(&c.json(&format!("collaborators/{login}/permission")).await?, uid), "admin access required");
    Ok(c)
}
pub(super) async fn authorized(
    http: Client,
    repo: &str,
    installation: i64,
    rid: i64,
    uid: i64,
    login: &str,
) -> Result<()> {
    checked(http, repo, installation, rid, uid, login).await?;
    Ok(())
}

#[test]
fn admin_must_match_verified_id() {
    let v = json!({"permission":"admin","user":{"id":17}});
    assert!(admin(&v, 17));
    assert!(!admin(&v, 18));
    assert!(!admin(&json!({"permission":"write","user":{"id":17}}), 17));
}

// Resolve a manual request to the current head; never let a queued request follow later commits.
pub(super) async fn request(
    pool: &sqlx::PgPool,
    owner: Uuid,
    repo: &str,
    pr: i64,
    actor: Option<(i64, &str)>,
) -> Result<bool> {
    ensure!(pr > 0, "invalid number");
    let r=sqlx::query!("SELECT repo_id, installation, drafts FROM review_repos JOIN review_settings ON user_id=owner_id WHERE owner_id=$1 AND repo=$2",owner,repo).fetch_one(pool).await?;
    let c = Repo::connect(engine::client()?, repo, r.installation, r.repo_id).await?;
    if let Some((id, login)) = actor {
        ensure!(engine::component(login), "invalid actor");
        let permission = c.json(&format!("collaborators/{login}/permission")).await?;
        ensure!(can_request(&permission, id), "write access required");
    }
    let current = c.json(&format!("pulls/{pr}")).await?;
    ensure!(
        current["state"] == "open"
            && current["head"]["repo"]["id"] == r.repo_id
            && current["base"]["repo"]["id"] == r.repo_id
            && (r.drafts || current["draft"] == false),
        "ineligible PR"
    );
    let sha = current["head"]["sha"].as_str().context("missing head")?;
    Ok(queue_manual(pool, owner, r.repo_id, pr, sha).await?)
}

fn can_request(v: &Value, id: i64) -> bool {
    v["user"]["id"] == id && matches!(v["permission"].as_str(), Some("admin" | "write" | "maintain"))
}

pub(super) async fn queue_manual(
    pool: &sqlx::PgPool,
    owner: Uuid,
    rid: i64,
    pr: i64,
    sha: &str,
) -> Result<bool, sqlx::Error> {
    let res = sqlx::query!(
        "INSERT INTO review_events(repo_id,pr,sha,manual)
 SELECT repo_id,$2,$3,true FROM review_repos WHERE repo_id=$1 AND owner_id=$4
 AND NOT EXISTS(SELECT 1 FROM reviewed_heads WHERE repo_id=$1 AND pr=$2 AND sha=$3)
 ON CONFLICT(repo_id,pr,sha) DO UPDATE SET manual=true,due_at=now() WHERE NOT review_events.manual",
        rid,
        pr,
        sha,
        owner
    )
    .execute(pool)
    .await?;
    Ok(res.rows_affected() == 1)
}

#[test]
fn command_permissions() {
    for (role, allowed) in [("admin", true), ("write", true), ("read", false), ("triage", false), ("none", false)] {
        let v = json!({"permission":role,"user":{"id":4}});
        assert_eq!(can_request(&v, 4), allowed);
        assert!(!can_request(&v, 5));
    }
}

async fn scan(
    s: &SharedState,
    user: Uuid,
    repo: &str,
    rid: i64,
    installation: i64,
    identity: Option<(i64, &str)>,
    target: Option<(i64, &str, bool)>,
) -> Result<String> {
    let c = if let Some((uid, login)) = identity {
        checked(engine::client()?, repo, installation, rid, uid, login).await?
    } else {
        // Preserve the original, revocable proof for pre-migration installations only.
        let c = Repo::connect(engine::client()?, repo, installation, rid).await?;
        let owner = c
            .get("contents/.nitpick-owner")
            .header("Accept", "application/vnd.github.raw+json")
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        ensure!(owner.trim() == user.to_string(), "legacy authorization changed");
        c
    };
    let cfg = sqlx::query!("SELECT drafts,inline_notes,sticky,show_cost FROM review_settings WHERE user_id=$1", user)
        .fetch_one(&s.pool)
        .await?;
    let list = if let Some((number, sha, _)) = target {
        let p = c.json(&format!("pulls/{number}")).await?;
        if p["state"] != "open" || p["head"]["sha"] != sha {
            return Ok("Watching for new commits".into());
        }
        Value::Array(vec![p])
    } else {
        c.json("pulls?state=open&sort=updated&per_page=100").await?
    };
    for p in list.as_array().context("pulls")? {
        if p["head"]["repo"]["id"] != rid || p["base"]["repo"]["id"] != rid || (!cfg.drafts && p["draft"] == true) {
            continue;
        }
        let pr = p["number"].as_i64().context("pr")?;
        let sha = p["head"]["sha"].as_str().context("head")?;
        if sqlx::query_scalar!("SELECT pr FROM reviewed_heads WHERE repo_id=$1 AND pr=$2 AND sha=$3", rid, pr, sha)
            .fetch_optional(&s.pool)
            .await?
            .is_some()
        {
            continue;
        }
        let path = format!("pulls/{pr}");
        let current = c.json(&path).await?;
        if current["state"] != "open"
            || current["head"]["sha"] != sha
            || current["head"]["repo"]["id"] != rid
            || (!cfg.drafts && current["draft"] == true)
        {
            continue;
        }
        let files = c.json(&format!("{path}/files?per_page=100")).await?;
        let files = files.as_array().context("files")?;
        if current["changed_files"] != files.len() || files.iter().any(|f| !f["patch"].is_string()) {
            continue;
        }
        let Ok(patch) = engine::patch(files) else {
            continue;
        };
        // Claim before spending money. Never automatically repeat an ambiguous POST.
        if sqlx::query!("INSERT INTO reviewed_heads SELECT r.repo_id,$2,$3 FROM review_repos r JOIN review_settings s ON s.user_id=r.owner_id
 WHERE r.repo_id=$1 AND r.owner_id=$4 AND ($5 OR COALESCE(r.automatic,s.automatic)) ON CONFLICT DO NOTHING", rid, pr, sha,user,target.is_some_and(|(_,_,manual)|manual))
            .execute(&s.pool)
            .await?
            .rows_affected()
            == 0
        {
            continue;
        }
        let context = engine::context(&c.http, &c.url, &c.token, &current, files).await;
        let report = review(s, user, &patch, context, Some(rid)).await?;
        let score = report.score;
        let run = summary::Run {
            score,
            repo: rid,
            pr,
            sha,
            user,
            cost: report.cost,
            sticky: cfg.sticky,
            show: cfg.show_cost,
        };
        let payload = engine::payload(report, sha, files, cfg.inline_notes);
        if !summary::publish(&s.pool, &c, run, payload).await? {
            continue;
        }
        return Ok(format!("Reviewed #{pr} · {score}/5"));
    }
    Ok("Watching for new commits".into())
}
pub(super) async fn poll(s: SharedState) {
    loop {
        if let Ok(rows) =
            sqlx::query!("SELECT repo_id,owner_id,repo,installation,status,github_id,github_login FROM review_repos r JOIN review_settings s ON s.user_id=r.owner_id WHERE COALESCE(r.automatic,s.automatic)")
                .fetch_all(&s.pool)
                .await
        {
            for r in rows {
                let status = scan(
                    &s,
                    r.owner_id,
                    &r.repo,
                    r.repo_id,
                    r.installation,
                    r.github_id.zip(r.github_login.as_deref()),
                    None,
                )
                .await
                .unwrap_or_else(|_| {
                    "Scan failed. Check GitHub admin access, installation and model. Push a new commit to retry.".into()
                });
                // Preserve the last successful score across quiet scans.
                if status == "Watching for new commits" && r.status.starts_with("Reviewed #") {
                    continue;
                }
                if r.status == status {
                    continue;
                }
                let _ = sqlx::query!(
                    "UPDATE review_repos SET status=$1 WHERE repo_id=$2 AND owner_id=$3",
                    status,
                    r.repo_id,
                    r.owner_id
                )
                .execute(&s.pool)
                .await;
            }
        }
        tokio::time::sleep(Duration::from_secs(90)).await;
    }
}

// Take a short lease so a restart never loses queued work. The separate
// reviewed_heads claim remains authoritative across pollers and deliveries.
pub(super) async fn events(s: SharedState) {
    loop {
        match next(&s).await {
            Ok(true) => continue,
            Ok(false) => tokio::time::sleep(Duration::from_secs(2)).await,
            Err(_) => tokio::time::sleep(Duration::from_secs(10)).await,
        }
    }
}

async fn next(s: &SharedState) -> Result<bool> {
    let Some(r) = sqlx::query!(
        "WITH candidate AS (
        SELECT repo_id,pr,sha FROM review_events WHERE due_at<=now() ORDER BY due_at LIMIT 1 FOR UPDATE SKIP LOCKED
    ) UPDATE review_events e SET due_at=now()+interval '5 minutes',attempts=e.attempts+1
        FROM candidate c,review_repos r WHERE e.repo_id=c.repo_id AND e.pr=c.pr AND e.sha=c.sha AND r.repo_id=e.repo_id
        RETURNING e.repo_id,e.pr,e.sha,e.manual,e.attempts,r.repo,r.owner_id,r.installation,r.github_id,r.github_login"
    )
    .fetch_optional(&s.pool)
    .await?
    else {
        return Ok(false);
    };
    let result = scan(
        s,
        r.owner_id,
        &r.repo,
        r.repo_id,
        r.installation,
        r.github_id.zip(r.github_login.as_deref()),
        Some((r.pr, &r.sha, r.manual)),
    )
    .await;
    let status = match result {
        Ok(status) => status,
        Err(_) if r.attempts < 3 => return Ok(true),
        Err(_) => "Review failed. Check GitHub access and model, then push another commit.".to_owned(),
    };
    if status != "Watching for new commits" {
        sqlx::query!(
            "UPDATE review_repos SET status=$1 WHERE repo_id=$2 AND owner_id=$3",
            status,
            r.repo_id,
            r.owner_id
        )
        .execute(&s.pool)
        .await?;
    }
    sqlx::query!("DELETE FROM review_events WHERE repo_id=$1 AND pr=$2 AND sha=$3", r.repo_id, r.pr, r.sha)
        .execute(&s.pool)
        .await?;
    Ok(true)
}
