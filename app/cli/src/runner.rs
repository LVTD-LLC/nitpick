use anyhow::{Context, Result, ensure};
use serde_json::Value;
use std::env;
mod engine;
mod pi;
mod reference;
#[tokio::main]
pub async fn run(repo: String, number: u64, post: bool, pi: Option<String>) -> Result<i32> {
    ensure!(
        repo.split('/').count() == 2 && repo.split('/').all(engine::component) && number > 0,
        "expected OWNER/REPO and a positive PR number"
    );
    let url = format!("https://api.github.com/repos/{repo}");
    let token = env::var("NITPICK_GITHUB_TOKEN")?;
    let model = env::var("NITPICK_MODEL").unwrap_or_else(|_| engine::REVIEWER.into());
    let focus = env::var("NITPICK_FOCUS").unwrap_or_default();
    let http = engine::client()?;
    let path = format!("{url}/pulls/{number}");
    let current = || http.get(&path).bearer_auth(&token);
    let pr = current().send().await?.error_for_status()?.json::<Value>().await?;
    ensure!(
        pr["state"] == "open"
            && pr["head"]["repo"]["id"].is_number()
            && pr["head"]["repo"]["id"] == pr["base"]["repo"]["id"],
        "only open same-repo PRs are supported"
    );
    let sha = pr["head"]["sha"].as_str().context("missing head")?;
    let files = http
        .get(format!("{path}/files?per_page=100"))
        .bearer_auth(&token)
        .send()
        .await?
        .error_for_status()?
        .json::<Vec<Value>>()
        .await?;
    ensure!(pr["changed_files"] == files.len() && files.iter().all(|f| f["patch"].is_string()), "incomplete diff");
    let diff = engine::patch(&files)?;
    let mut context = engine::context(&http, &url, &token, &pr, &files).await;
    let sources = if env::var("NITPICK_DOCS").as_deref() == Ok("1") {
        reference::enrich(&diff, &mut context.text).await
    } else {
        Vec::new()
    };
    let mut result = if let Some(selected) = pi {
        pi::review(&selected, &focus, &diff, context).await?
    } else {
        let verification =
            env::var("NITPICK_VERIFIER_MODEL").unwrap_or_else(|_| engine::initial_verifier(&model).to_owned());
        engine::review(&env::var("NITPICK_OPENROUTER_API_KEY")?, &model, &verification, &focus, &diff, context).await?
    };
    result.sources = sources;
    let status = i32::from(result.score < 4);
    if post {
        let latest = current().send().await?.error_for_status()?.json::<Value>().await?;
        ensure!(latest["head"]["sha"] == sha && latest["state"] == "open", "pull request changed");
        http.post(format!("{path}/reviews"))
            .bearer_auth(&token)
            .json(&engine::payload(result, sha, &files, true))
            .send()
            .await?
            .error_for_status()?;
    } else {
        println!("{}", serde_json::to_string_pretty(&result)?);
    }
    Ok(status)
}
