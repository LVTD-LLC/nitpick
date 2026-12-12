use super::*;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode};
use reqwest::{Client, RequestBuilder};

fn client() -> Result<Client> {
    Ok(Client::builder()
        .user_agent("nitpick-sh")
        .timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()?)
}
fn app(path: &str, post: bool) -> Result<RequestBuilder> {
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    let pem = std::env::var("NITPICK_APP_PEM")?.replace("\\n", "\n");
    let token = encode(
        &Header::new(Algorithm::RS256),
        &json!({"iss":"5952876","iat":now-60,"exp":now+480}),
        &EncodingKey::from_rsa_pem(pem.as_bytes())?,
    )?;
    let url = format!("https://api.github.com/{path}");
    Ok(if post { client()?.post(url) } else { client()?.get(url) }.bearer_auth(token))
}
struct Repo {
    url: String,
    token: String,
    http: Client,
}
impl Repo {
    async fn connect(repo: &str, installation: i64, user: Uuid) -> Result<Self> {
        let reply = app(&format!("app/installations/{installation}/access_tokens"), true)?
            .json(&json!({"repositories":[repo.split('/').next_back().unwrap()]}))
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;
        let conn = Self {
            url: format!("https://api.github.com/repos/{repo}"),
            http: client()?,
            token: reply["token"].as_str().context("token")?.into(),
        };
        let owner = conn
            .get("contents/.nitpick-owner")
            .header("Accept", "application/vnd.github.raw+json")
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        ensure!(owner.trim() == user.to_string(), "ownership changed");
        Ok(conn)
    }
    fn get(&self, path: &str) -> RequestBuilder {
        self.http.get(format!("{}/{path}", self.url)).bearer_auth(&self.token)
    }
    async fn json(&self, path: &str) -> Result<Value> {
        Ok(self.get(path).send().await?.error_for_status()?.json().await?)
    }
}
pub(super) async fn verify(repo: &str, user: Uuid) -> Result<(i64, i64)> {
    ensure!(
        repo.len() < 160
            && repo.split('/').count() == 2
            && repo.split('/').all(|part| !matches!(part, "" | "." | "..")
                && part.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))),
        "invalid repo"
    );
    let info =
        app(&format!("repos/{repo}/installation"), false)?.send().await?.error_for_status()?.json::<Value>().await?;
    let installation = info["id"].as_i64().context("installation")?;
    let c = Repo::connect(repo, installation, user).await?;
    let meta = c.http.get(&c.url).bearer_auth(&c.token).send().await?.error_for_status()?.json::<Value>().await?;
    Ok((installation, meta["id"].as_i64().context("repo")?))
}

fn added(patch: &str, target: u32) -> bool {
    let mut line = None;
    for row in patch.lines() {
        if row.starts_with("@@ ") {
            line = row
                .split_whitespace()
                .nth(2)
                .and_then(|s| s.strip_prefix('+'))
                .and_then(|s| s.split(',').next()?.parse::<u32>().ok());
        } else if let Some(n) = line
            && (row.starts_with(' ') || row.starts_with('+'))
        {
            if n == target && row.starts_with('+') {
                return true;
            }
            line = n.checked_add(1);
        }
    }
    false
}
fn plain(text: &str) -> String {
    text.replace('@', "＠")
        .replace(['[', ']', '<', '>', '`', '!', '\\'], " ")
        .replace("://", "∶//")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
fn payload(report: Report, sha: &str, files: &[Value], inline: bool) -> Value {
    let mut body = format!("## Nitpick · Merge safety {}/5\n\n{}", report.score, plain(&report.summary));
    let mut comments = vec![];
    for finding in report.findings {
        let note = plain(&finding.comment);
        if inline
            && files
                .iter()
                .any(|f| f["filename"] == finding.path && f["patch"].as_str().is_some_and(|p| added(p, finding.line)))
        {
            comments.push(json!({"path":finding.path,"line":finding.line,"side":"RIGHT","body":note}));
        } else {
            body.push_str(&format!("\n\n- {}:{} — {note}", plain(&finding.path), finding.line));
        }
    }
    body.push_str("\n\n_AI review of changed lines only. Verify before merging._");
    json!({"commit_id":sha,"event":"COMMENT","body":body,"comments":comments})
}
async fn scan(s: &SharedState, user: Uuid, repo: &str, rid: i64, installation: i64) -> Result<String> {
    let c = Repo::connect(repo, installation, user).await?;
    let cfg = sqlx::query!("SELECT drafts,inline_notes FROM review_settings WHERE user_id=$1", user)
        .fetch_one(&s.pool)
        .await?;
    let list = c.json("pulls?state=open&sort=updated&per_page=100").await?;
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
        if current["head"]["sha"] != sha {
            continue;
        }
        let files = c.json(&format!("{path}/files?per_page=100")).await?;
        let files = files.as_array().context("files")?;
        if current["changed_files"] != files.len() || files.iter().any(|f| !f["patch"].is_string()) {
            continue;
        }
        let patch = files
            .iter()
            .map(|f| {
                format!(
                    "+++ b/{}\n{}\n",
                    f["filename"].as_str().unwrap_or_default(),
                    f["patch"].as_str().unwrap_or_default()
                )
            })
            .collect::<String>();
        if patch.len() > 100_000 {
            continue;
        }
        // Claim before spending money. Never automatically repeat an ambiguous POST.
        if sqlx::query!("INSERT INTO reviewed_heads VALUES ($1,$2,$3) ON CONFLICT DO NOTHING", rid, pr, sha)
            .execute(&s.pool)
            .await?
            .rows_affected()
            == 0
        {
            continue;
        }
        let report = review(s, user, &patch).await?;
        let current = c.json(&path).await?;
        if current["head"]["sha"] != sha || current["state"] != "open" {
            continue;
        }
        if sqlx::query_scalar!("SELECT repo_id FROM review_repos WHERE repo_id=$1 AND owner_id=$2", rid, user)
            .fetch_optional(&s.pool)
            .await?
            .is_none()
        {
            break;
        }
        c.http
            .post(format!("{}/{path}/reviews", c.url))
            .bearer_auth(&c.token)
            .json(&payload(report, sha, files, cfg.inline_notes))
            .send()
            .await?
            .error_for_status()?;
        return Ok(format!("Reviewed #{pr}"));
    }
    Ok("Watching for new commits".into())
}
pub(super) async fn poll(s: SharedState) {
    loop {
        if let Ok(rows) =
            sqlx::query!("SELECT repo_id,owner_id,repo,installation FROM review_repos").fetch_all(&s.pool).await
        {
            for r in rows {
                let status = scan(&s, r.owner_id, &r.repo, r.repo_id, r.installation).await.unwrap_or_else(|_| {
                    "Scan failed. Check installation, owner file and model. Push a new commit to retry.".into()
                });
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
#[test]
fn only_anchor_added_lines() {
    let patch = "@@ -1,2 +7,3 @@\n context\n-old\n+new\n+more\n@@ -30 +40 @@\n-x\n+y";
    for n in [7, 8, 9, 10, 40] {
        assert_eq!(added(patch, n), matches!(n, 8 | 9 | 40));
    }
    assert!(!plain("@team ![click](https://example.com)").contains('@'));
}
