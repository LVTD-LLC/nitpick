//! GitHub device authorization. Never persist a GitHub access or refresh token.
use super::*;

pub(super) const CLIENT: &str = "Iv23liHQA5BzQpE7YR2z";
const DEVICE: &str = "https://github.com/login/device/code";
pub(super) const TOKEN: &str = "https://github.com/login/oauth/access_token";

pub(super) async fn begin(s: &SharedState, id: Uuid) -> Result<()> {
    let v = github::client()?
        .post(DEVICE)
        .header("Accept", "application/json")
        .form(&[("client_id", CLIENT)])
        .send()
        .await?
        .json::<Value>()
        .await?;
    let code = v["user_code"].as_str().context("GitHub device flow unavailable")?;
    let device = seal(&master()?, id, v["device_code"].as_str().context("challenge")?)?;
    let interval = v["interval"].as_i64().unwrap_or(5).clamp(5, 60) as i32;
    sqlx::query!(
        "INSERT INTO review_link(user_id,challenge,display_code,poll_after,expires_at)
        VALUES ($1,$2,$3,now()+make_interval(secs=>$4::int),now()+interval '15 minutes')
        ON CONFLICT(user_id) DO UPDATE SET challenge=EXCLUDED.challenge,display_code=EXCLUDED.display_code,
        poll_after=EXCLUDED.poll_after,expires_at=EXCLUDED.expires_at,choices=NULL,login=NULL,github_id=NULL",
        id,
        device,
        code,
        interval
    )
    .execute(&s.pool)
    .await?;
    Ok(())
}

async fn get(http: &Client, token: &str, path: &str) -> Result<Value> {
    Ok(http
        .get(format!("https://api.github.com/{path}"))
        .bearer_auth(token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?)
}

use reqwest::Client;
pub(super) async fn discover(http: &Client, token: &str) -> Result<(i64, String, Value)> {
    let me = get(http, token, "user").await?;
    let id = me["id"].as_i64().context("GitHub ID")?;
    let login = me["login"].as_str().context("login")?.to_owned();
    let installs = get(http, token, "user/installations?per_page=100").await?;
    let mut choices = Vec::new();
    for item in installs["installations"].as_array().context("installations")? {
        if item["app_id"] != 5952876 || !item["suspended_at"].is_null() {
            continue;
        }
        let installation = item["id"].as_i64().context("installation ID")?;
        for page in 1..=100 {
            let v =
                get(http, token, &format!("user/installations/{installation}/repositories?per_page=100&page={page}"))
                    .await?;
            let rows = v["repositories"].as_array().context("repositories")?;
            for repo in rows {
                if repo["archived"] == true || repo["disabled"] == true || repo["permissions"]["admin"] == false {
                    continue;
                }
                choices.push(json!({"repo":repo["full_name"],"id":repo["id"],"installation":installation}));
            }
            if rows.len() < 100 {
                break;
            }
        }
    }
    Ok((id, login, Value::Array(choices)))
}

pub(super) async fn poll(s: &SharedState, id: Uuid) -> Result<()> {
    let Some(row) = sqlx::query!(
        "UPDATE review_link SET poll_after=now()+interval '7 seconds'
        WHERE user_id=$1 AND expires_at>now() AND challenge IS NOT NULL AND poll_after<=now()
        RETURNING challenge AS \"challenge!\"",
        id
    )
    .fetch_optional(&s.pool)
    .await?
    else {
        return Ok(());
    };
    let device = open(&master()?, id, &mut row.challenge.clone())?;
    let http = github::client()?;
    let v = http
        .post(TOKEN)
        .header("Accept", "application/json")
        .form(&[
            ("client_id", CLIENT),
            ("device_code", device.as_str()),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ])
        .send()
        .await?
        .json::<Value>()
        .await?;
    match v["error"].as_str() {
        Some("authorization_pending") => return Ok(()),
        Some("slow_down") => {
            sqlx::query!(
                "UPDATE review_link SET poll_after=now()+interval '30 seconds' WHERE user_id=$1 AND challenge=$2",
                id,
                row.challenge
            )
            .execute(&s.pool)
            .await?;
            return Ok(());
        }
        Some(_) => {
            sqlx::query!("DELETE FROM review_link WHERE user_id=$1 AND challenge=$2", id, row.challenge)
                .execute(&s.pool)
                .await?;
            anyhow::bail!("authorization ended")
        }
        None => {}
    }
    let (github_id, login, choices) =
        discover(&http, v["access_token"].as_str().context("GitHub authorization")?).await?;
    sqlx::query!(
        "UPDATE review_link SET challenge=NULL,display_code=NULL,github_id=$3,login=$4,choices=$5,
        expires_at=now()+interval '20 minutes' WHERE user_id=$1 AND challenge=$2",
        id,
        row.challenge,
        github_id,
        login,
        choices
    )
    .execute(&s.pool)
    .await?;
    Ok(())
}

pub(super) async fn connect(s: &SharedState, id: Uuid, selected: &[i64], automatic: Option<bool>) -> Result<()> {
    ensure!(!selected.is_empty() && selected.len() <= 50, "select 1 to 50 repositories");
    let row = sqlx::query!(
        "SELECT github_id AS \"github_id!\",login AS \"login!\",choices AS \"choices!\" FROM review_link
        WHERE user_id=$1 AND github_id IS NOT NULL AND choices IS NOT NULL AND expires_at>now()",
        id
    )
    .fetch_one(&s.pool)
    .await?;
    let mut verified = Vec::new();
    for rid in selected {
        let v =
            row.choices.as_array().context("choices")?.iter().find(|r| r["id"] == *rid).context("not authorized")?;
        let name = v["repo"].as_str().context("repo")?;
        let install = v["installation"].as_i64().context("installation")?;
        github::authorized(name, install, *rid, row.github_id, &row.login).await?;
        verified.push((*rid, name, install));
    }
    let mut tx = s.pool.begin().await?;
    for (rid, repo, install) in verified {
        let res = sqlx::query!(
            "INSERT INTO review_repos(repo_id,owner_id,repo,installation,github_id,github_login,automatic)
            VALUES($1,$2,$3,$4,$5,$6,$7) ON CONFLICT(repo_id) DO UPDATE SET installation=EXCLUDED.installation,
            repo=EXCLUDED.repo,github_id=EXCLUDED.github_id,github_login=EXCLUDED.github_login
            WHERE review_repos.owner_id=EXCLUDED.owner_id",
            rid,
            id,
            repo,
            install,
            row.github_id,
            row.login,
            automatic
        )
        .execute(&mut *tx)
        .await?;
        ensure!(res.rows_affected() == 1, "already linked");
    }
    tx.commit().await?;
    Ok(())
}
