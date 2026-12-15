//! Single summary per repository and PR. GitHub is authoritative for comment ownership.
//! Recover a missing local ID after reconnect or an interrupted first POST.
use super::*;

const MARKER: &str = "<!-- nitpick-sh:summary:v1 -->";
fn ours(item: &Value, issue: &str) -> bool {
    item["user"]["id"] == 361976541
        && item["user"]["type"] == "Bot"
        && item["issue_url"] == issue
        && item["body"].as_str().is_some_and(|body| body.starts_with(MARKER))
}

fn render(body: &str, sha: &str, runs: i64, cost_nanos: i64, missing: i64, show: bool) -> String {
    let short = sha.get(..8).unwrap_or(sha);
    let mut footer = format!("**{runs} {}** · Latest `{short}`", if runs == 1 { "review" } else { "reviews" });
    if show {
        let amount = if cost_nanos == 0 {
            "$0.00".to_string()
        } else {
            let decimal = format!("${}.{:09}", cost_nanos / 1_000_000_000, cost_nanos % 1_000_000_000);
            if decimal.ends_with(".000000000") {
                format!("${}.00", cost_nanos / 1_000_000_000)
            } else {
                decimal.trim_end_matches('0').to_owned()
            }
        };
        if missing == 0 {
            footer.push_str(&format!(" · Total cost {amount}"));
        } else if missing == runs {
            footer.push_str(" · Cost unavailable");
        } else {
            footer.push_str(&format!(" · Reported cost {amount} ({missing} missing)"));
        }
    }
    format!("{MARKER}\n{body}\n\n---\n{footer}")
}

async fn locate(c: &Repo, pr: i64, known: Option<i64>) -> Result<Option<i64>> {
    let issue = format!("{}/issues/{pr}", c.url);
    if let Some(id) = known {
        let r = c.get(&format!("issues/comments/{id}")).send().await?;
        if r.status() != StatusCode::NOT_FOUND {
            let value = r.error_for_status()?.json::<Value>().await?;
            ensure!(ours(&value, &issue), "unexpected summary owner");
            return Ok(Some(id));
        }
    }
    for page in 1..=10 {
        let list = c.json(&format!("issues/{pr}/comments?per_page=100&page={page}")).await?;
        let items = list.as_array().context("missing comments")?;
        if let Some(item) = items.iter().find(|i| ours(i, &issue)) {
            return Ok(Some(item["id"].as_i64().context("missing comment id")?));
        }
        if items.len() < 100 {
            return Ok(None);
        }
    }
    anyhow::bail!("comment search limit reached")
}

pub(super) struct Run<'a> {
    pub score: u8,
    pub repo: i64,
    pub pr: i64,
    pub sha: &'a str,
    pub user: Uuid,
    pub cost: Option<i64>,
    pub sticky: bool,
    pub show: bool,
}

pub(super) async fn publish(pool: &sqlx::PgPool, c: &Repo, run: Run<'_>, mut payload: Value) -> Result<bool> {
    let Run { score, repo, pr, sha, user, cost, sticky, show } = run;
    let mut tx = pool.begin().await?;
    // The upsert serializes competing deliveries for different heads of this PR.
    let totals = sqlx::query!(
        "INSERT INTO review_summaries(repo_id,pr,runs,cost_nanos,missing)
 SELECT repo_id,$2,1,$3,$4 FROM review_repos WHERE repo_id=$1 AND owner_id=$5
 ON CONFLICT(repo_id,pr) DO UPDATE SET runs=review_summaries.runs+1,
 cost_nanos=review_summaries.cost_nanos+EXCLUDED.cost_nanos,missing=review_summaries.missing+EXCLUDED.missing
 RETURNING comment_id,runs,cost_nanos,missing",
        repo,
        pr,
        cost.unwrap_or_default(),
        i64::from(cost.is_none()),
        user
    )
    .fetch_one(&mut *tx)
    .await?;
    let id = if sticky { locate(c, pr, totals.comment_id).await? } else { None };
    let current = c.json(&format!("pulls/{pr}")).await?;
    if current["head"]["sha"] != sha || current["state"] != "open" || current["head"]["repo"]["id"] != repo {
        return Ok(false);
    }
    let send_notes = if sticky {
        let body = render(
            payload["body"].as_str().context("summary")?,
            sha,
            totals.runs,
            totals.cost_nanos,
            totals.missing,
            show,
        );
        let request = if let Some(id) = id {
            c.http.patch(format!("{}/issues/comments/{id}", c.url))
        } else {
            c.http.post(format!("{}/issues/{pr}/comments", c.url))
        };
        let item = request
            .bearer_auth(&c.token)
            .json(&json!({"body":body}))
            .send()
            .await?
            .error_for_status()?
            .json::<Value>()
            .await?;
        let saved = item["id"].as_i64().context("summary id")?;
        sqlx::query!("UPDATE review_summaries SET comment_id=$3 WHERE repo_id=$1 AND pr=$2", repo, pr, saved)
            .execute(&mut *tx)
            .await?;
        // A published score counts even if supplementary inline notes fail.
        let inline = payload["comments"].as_array().is_some_and(|notes| !notes.is_empty());
        // GitHub requires a body for COMMENT. Keep the score in the editable summary only.
        payload["body"] = json!(format!(
            "[Nitpick summary](#issuecomment-{saved}) · Inline findings for `{}`",
            sha.get(..8).unwrap_or(sha)
        ));
        inline
    } else {
        post_review(c, pr, &payload).await?;
        false
    };
    sqlx::query!("UPDATE reviewed_heads SET published_at=clock_timestamp(), score=$4,cost_nanos=$5 WHERE repo_id=$1 AND pr=$2 AND sha=$3",repo,pr,sha,i16::from(score),cost)
        .execute(&mut *tx).await?;
    tx.commit().await?;
    if send_notes {
        post_review(c, pr, &payload).await?;
    }
    Ok(true)
}

async fn post_review(c: &Repo, pr: i64, payload: &Value) -> Result<()> {
    c.http
        .post(format!("{}/pulls/{pr}/reviews", c.url))
        .bearer_auth(&c.token)
        .json(payload)
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

#[test]
fn rejects_copied_markers_and_other_prs() {
    let mut item = json!({"user":{"id":361976541,"type":"Bot"},"body":MARKER,"issue_url":"repo/issues/5"});
    assert!(ours(&item, "repo/issues/5"));
    assert!(!ours(&item, "repo/issues/2"));
    item["user"]["id"] = json!(123);
    assert!(!ours(&item, "repo/issues/5"));
}
#[test]
fn totals_respect_missing_and_private_costs() {
    assert!(render("text", "abcdefgh", 1, 0, 0, true).contains("Total cost $0.00"));
    assert!(render("text", "abcdefgh", 2, 1234567, 0, true).contains("Total cost $0.001234567"));
    assert!(render("text", "abcdefgh", 3, 1234567, 1, true).contains("(1 missing)"));
    assert!(!render("text", "abcdefgh", 1, 0, 1, true).contains('$'));
    assert!(!render("text", "abcdefgh", 2, 1234567, 0, false).contains('$'));
}

#[sqlx::test(migrations = "../migrations")]
async fn creates_then_edits_and_ignores_stale_heads(pool: sqlx::PgPool) {
    use axum::{Router, routing::get};
    use std::sync::{Arc, Mutex};
    let id = Uuid::now_v7();
    sqlx::query!("INSERT INTO users (id, email, password_hash) VALUES ($1, $2, 'unused')", id, "summary@example.com")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query!("INSERT INTO review_settings VALUES ($1,$2,$3,$4,$5,$6) ON CONFLICT(user_id) DO UPDATE SET secret=$2,model=$3,focus=$4,inline_notes=$5,drafts=$6",id,b"dummy".as_slice(),"test/mock","",true,false).execute(&pool).await.unwrap();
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
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let issue = format!("{url}/issues/12");
    let log = Arc::new(Mutex::new(Vec::new()));
    let create = log.clone();
    let edit = log.clone();
    let app = Router::new()
        .route("/pulls/12", get(|| async { Json(json!({"state":"open","head":{"sha":"abc","repo":{"id":1}}})) }))
        .route(
            "/issues/12/comments",
            get(|| async { Json(json!([])) }).post(move |Json(v): Json<Value>| async move {
                create.lock().unwrap().push(("post", v));
                Json(json!({"id":33}))
            }),
        )
        .route(
            "/issues/comments/33",
            get(move || async move {
                Json(json!({"id":33,"user":{"id":361976541,"type":"Bot"},"body":MARKER,"issue_url":issue}))
            })
            .patch(move |Json(v): Json<Value>| async move {
                edit.lock().unwrap().push(("patch", v));
                Json(json!({"id":33}))
            }),
        );
    let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let c = Repo { url, token: "test".into(), http: client().unwrap() };
    sqlx::query!("INSERT INTO reviewed_heads(repo_id,pr,sha) VALUES (1,12,'abc'),(1,12,'stale')")
        .execute(&pool)
        .await
        .unwrap();
    for sha in ["abc", "stale", "abc"] {
        let run = Run { score: 4, repo: 1, pr: 12, sha, user: id, cost: Some(1250000), sticky: true, show: true };
        assert_eq!(publish(&pool, &c, run, json!({"body":"Review","comments":[]})).await.unwrap(), sha == "abc");
    }
    let saved = sqlx::query!("SELECT sha,score,cost_nanos FROM reviewed_heads WHERE published_at IS NOT NULL")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(saved.len(), 1);
    assert_eq!((saved[0].sha.as_str(), saved[0].score, saved[0].cost_nanos), ("abc", Some(4), Some(1250000)));
    task.abort();
    let calls = log.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!((calls[0].0, calls[1].0), ("post", "patch"));
    let body = calls[1].1["body"].as_str().unwrap();
    assert!(body.contains("2 reviews") && body.contains("Total cost $0.0025"));
}
