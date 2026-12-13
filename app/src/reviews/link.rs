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
        poll_after=EXCLUDED.poll_after,expires_at=EXCLUDED.expires_at,choices=NULL,login=NULL,github_id=NULL,
        verification_job=NULL,selected_ids=NULL,selected_mode=NULL,verified_count=0",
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

use app_core::jobs::{self, Context as JobContext, Job, JobError};

#[derive(serde::Serialize, Deserialize)]
pub(crate) struct VerifyRepositories {
    user_id: Uuid,
}

impl Job for VerifyRepositories {
    const KIND: &'static str = "verify_repositories";
    const TIMEOUT: Duration = Duration::from_secs(120);
    const MAX_ATTEMPTS: u32 = 3;
    type State = SharedState;

    async fn run(self, state: SharedState, cx: JobContext) -> Result<(), JobError> {
        run_batch(&state.pool, self.user_id, cx.id).await?;
        Ok(())
    }
}

pub(super) async fn enqueue(pool: &sqlx::PgPool, id: Uuid, ids: &[i64], mode: Option<bool>) -> Result<()> {
    ensure!((1..=50).contains(&ids.len()), "invalid selection");
    let mut tx = pool.begin().await?;
    // Serialize double submits before reading job state in the next statement's snapshot.
    sqlx::query!("SELECT user_id FROM review_link WHERE user_id=$1 FOR UPDATE", id).fetch_one(&mut *tx).await?;
    let grant = sqlx::query!(
        r#"SELECT choices AS "choices!", selected_ids, selected_mode,
           EXISTS(SELECT 1 FROM jobs WHERE id=verification_job AND state IN ('queued','running')) AS "pending!"
           FROM review_link WHERE user_id=$1 AND choices IS NOT NULL AND github_id IS NOT NULL
           AND expires_at>now()"#,
        id
    )
    .fetch_one(&mut *tx)
    .await?;
    if grant.pending {
        ensure!(grant.selected_ids.as_deref() == Some(ids) && mode == grant.selected_mode, "another batch pending");
        return Ok(());
    }
    let choices = grant.choices.as_array().context("missing choices")?;
    for (i, rid) in ids.iter().enumerate() {
        ensure!(!ids[..i].contains(rid) && choices.iter().any(|r| r["id"] == *rid), "invalid repository");
    }
    let job = jobs::enqueue(&mut *tx, &VerifyRepositories { user_id: id }, Default::default())
        .await?
        .context("missing job")?;
    sqlx::query!(
        "UPDATE review_link SET verification_job=$2,selected_ids=$3,selected_mode=$4,verified_count=0 WHERE user_id=$1",
        id,
        job,
        ids,
        mode
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(())
}

async fn run_batch(pool: &sqlx::PgPool, id: Uuid, job: Uuid) -> Result<()> {
    let Some(batch) = sqlx::query!(
        r#"UPDATE review_link SET verified_count=0
        WHERE user_id=$1 AND verification_job=$2 AND expires_at>now() AND selected_ids IS NOT NULL
        RETURNING selected_ids AS "ids!", selected_mode"#,
        id,
        job
    )
    .fetch_optional(pool)
    .await?
    else {
        return Ok(());
    };
    if let Err(err) = verify_and_save(pool, id, &batch.ids, batch.selected_mode, Some(job)).await {
        if err.is::<sqlx::Error>() && !matches!(err.downcast_ref::<sqlx::Error>(), Some(sqlx::Error::RowNotFound)) {
            return Err(err);
        }
        // Keep the user's choices, but require an explicit retry for failed GitHub checks.
        sqlx::query!("UPDATE review_link SET verification_job=NULL WHERE user_id=$1 AND verification_job=$2", id, job)
            .execute(pool)
            .await?;
    }
    Ok(())
}

#[cfg(feature = "mcp")]
pub(super) async fn connect(s: &SharedState, id: Uuid, selected: &[i64], automatic: Option<bool>) -> Result<()> {
    verify_and_save(&s.pool, id, selected, automatic, None).await
}

async fn verify_and_save(
    pool: &sqlx::PgPool,
    id: Uuid,
    selected: &[i64],
    automatic: Option<bool>,
    job: Option<Uuid>,
) -> Result<()> {
    ensure!(!selected.is_empty() && selected.len() <= 50, "select 1 to 50 repositories");
    let row = sqlx::query!(
        "SELECT github_id AS \"github_id!\",login AS \"login!\",choices AS \"choices!\" FROM review_link
        WHERE user_id=$1 AND github_id IS NOT NULL AND choices IS NOT NULL AND expires_at>now() AND ($2::uuid IS NULL OR verification_job=$2)",
        id,job
    )
    .fetch_one(pool)
    .await?;
    let mut batch = Vec::new();
    for rid in selected {
        let v =
            row.choices.as_array().context("choices")?.iter().find(|r| r["id"] == *rid).context("not authorized")?;
        let name = v["repo"].as_str().context("repo")?;
        let install = v["installation"].as_i64().context("installation")?;
        batch.push((*rid, name, install));
    }
    // Share connections, never credentials. Keep a separate scoped token and admin proof per repo.
    let http = github::client()?;
    let login = &row.login;
    let checks = batch
        .iter()
        .map(|&(rid, name, install)| {
            let http = http.clone();
            async move {
                github::authorized(http, name, install, rid, row.github_id, login).await?;
                if let Some(job) = job {
                    let updated = sqlx::query!(
                        "UPDATE review_link SET verified_count=verified_count+1
                         WHERE user_id=$1 AND verification_job=$2 AND expires_at>now()",
                        id,
                        job
                    )
                    .execute(pool)
                    .await?;
                    ensure!(updated.rows_affected() == 1, "grant replaced");
                }
                Ok(())
            }
        })
        .collect::<Vec<_>>();
    let started = std::time::Instant::now();
    let result = verify_batch(checks.into_iter(), Duration::from_secs(if job.is_some() { 90 } else { 20 })).await;
    tracing::info!(
        count = batch.len(),
        elapsed_ms = started.elapsed().as_millis() as u64,
        success = result.is_ok(),
        "GitHub repository verification"
    );
    result?;
    save_verified(pool, id, job, automatic, row.github_id, &row.login, batch).await
}

async fn save_verified(
    pool: &sqlx::PgPool,
    id: Uuid,
    job: Option<Uuid>,
    automatic: Option<bool>,
    github_id: i64,
    login: &str,
    batch: Vec<(i64, &str, i64)>,
) -> Result<()> {
    let mut tx = pool.begin().await?;
    // Consume this exact grant's batch atomically with the inserts. A stale delivery can never reconnect repos.
    if let Some(job) = job {
        let consumed = sqlx::query!(
            "UPDATE review_link SET verification_job=NULL,selected_ids=NULL,selected_mode=NULL,verified_count=0
            WHERE user_id=$1 AND verification_job=$2 AND expires_at>now()",
            id,
            job
        )
        .execute(&mut *tx)
        .await?;
        ensure!(consumed.rows_affected() == 1, "grant replaced");
    }
    for (rid, repo, install) in batch {
        let res = sqlx::query!(
            "INSERT INTO review_repos(repo_id,owner_id,repo,installation,github_id,github_login,automatic)
            VALUES($1,$2,$3,$4,$5,$6,$7) ON CONFLICT(repo_id) DO UPDATE SET installation=EXCLUDED.installation,
            repo=EXCLUDED.repo,github_id=EXCLUDED.github_id,github_login=EXCLUDED.github_login
            WHERE review_repos.owner_id=EXCLUDED.owner_id",
            rid,
            id,
            repo,
            install,
            github_id,
            login,
            automatic
        )
        .execute(&mut *tx)
        .await?;
        ensure!(res.rows_affected() == 1, "already linked");
    }
    tx.commit().await?;
    Ok(())
}

async fn verify_batch(checks: impl Iterator<Item = impl Future<Output = Result<()>>>, budget: Duration) -> Result<()> {
    use futures_util::{StreamExt, TryStreamExt, stream};
    // Drop outstanding checks on timeout or denial, before opening the write transaction.
    let all = stream::iter(checks).buffer_unordered(8).try_collect::<()>();
    tokio::time::timeout(budget, all).await?
}

#[tokio::test]
async fn full_selection_overlaps_but_bounds_github_checks() {
    use std::cell::Cell;
    let active = Cell::new(0);
    let peak = Cell::new(0);
    let done = Cell::new(0);
    verify_batch(
        (0..50).map(|_| async {
            active.set(active.get() + 1);
            peak.set(peak.get().max(active.get()));
            tokio::task::yield_now().await;
            active.set(active.get() - 1);
            done.set(done.get() + 1);
            Ok(())
        }),
        Duration::from_secs(2),
    )
    .await
    .unwrap();
    assert_eq!(done.get(), 50);
    assert!((2..=8).contains(&peak.get()), "peak concurrency: {}", peak.get());
}

#[tokio::test]
async fn failed_or_stalled_check_blocks_batch() {
    let denied = (0..50).map(|i| async move {
        ensure!(i != 49, "denied");
        Ok(())
    });
    assert!(verify_batch(denied, Duration::from_secs(1)).await.is_err());
    let stalled = std::iter::once(std::future::pending());
    assert!(verify_batch(stalled, Duration::from_millis(5)).await.unwrap_err().is::<tokio::time::error::Elapsed>());
}

#[sqlx::test(migrations = "../migrations")]
async fn failed_and_stale_jobs_cannot_connect_repositories(pool: sqlx::PgPool) -> Result<()> {
    let id = Uuid::now_v7();
    sqlx::query!("INSERT INTO users (id, email, password_hash) VALUES ($1, $2, 'unused')", id, "job@example.com")
        .execute(&pool)
        .await?;
    sqlx::query!("INSERT INTO review_settings VALUES ($1,$2,$3,$4,$5,$6) ON CONFLICT(user_id) DO UPDATE SET secret=$2,model=$3,focus=$4,inline_notes=$5,drafts=$6",id,b"dummy".as_slice(),"test/mock","",true,false).execute(&pool).await?;
    // Invalid name fails before any outbound request, regardless of local credentials.
    sqlx::query!("INSERT INTO review_link(user_id,github_id,login,choices,expires_at) VALUES($1,17,'tester',$2,now()+interval '20 minutes')",id,json!([{"id":42,"installation":1,"repo":"invalid"}])).execute(&pool).await?;
    let current =
        || sqlx::query_scalar!("SELECT verification_job FROM review_link WHERE user_id=$1", id).fetch_one(&pool);
    enqueue(&pool, id, &[42], Some(false)).await?;
    let old = current().await?.unwrap();
    run_batch(&pool, id, old).await?;
    assert!(current().await?.is_none());
    enqueue(&pool, id, &[42], Some(false)).await?;
    let new = current().await?.unwrap();
    let save = |job| save_verified(&pool, id, Some(job), Some(false), 17, "tester", vec![(42, "demo/example", 1)]);
    run_batch(&pool, id, old).await?;
    assert!(save(old).await.is_err());
    assert_eq!(current().await?, Some(new));
    assert!(sqlx::query_scalar!("SELECT repo_id FROM review_repos").fetch_all(&pool).await?.is_empty());
    save(new).await?;
    assert!(current().await?.is_none());
    assert!(save(new).await.is_err());
    assert_eq!(
        sqlx::query_scalar!("SELECT automatic FROM review_repos WHERE repo_id=42").fetch_one(&pool).await?,
        Some(false)
    );
    Ok(())
}
