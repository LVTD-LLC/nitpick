use anyhow::{Context, Result, ensure};
use std::io::Read;
use std::process::{Command, Stdio};

fn diff(base: Option<&str>) -> Result<String> {
    let mut cmd = Command::new("git");
    cmd.args(["diff", "--no-ext-diff", "--no-textconv", "--no-color", "--src-prefix=a/", "--dst-prefix=b/"]);
    if let Some(base) = base {
        ensure!(!base.starts_with('-') && !base.is_empty(), "expected a base ref");
        cmd.arg(format!("{base}...HEAD"));
    } else {
        cmd.arg("HEAD");
    }
    let mut child = cmd.arg("--").stdout(Stdio::piped()).spawn()?;
    let mut patch = Vec::new();
    let read = child.stdout.take().context("missing git stdout")?.take(100_001).read_to_end(&mut patch);
    if read.is_err() || patch.len() > 100_000 {
        let _ = child.kill();
    }
    let status = child.wait()?;
    read?;
    ensure!(patch.len() <= 100_000, "diff exceeds 100 KB; split the change");
    ensure!(status.success(), "git diff failed; check your base ref");
    Ok(String::from_utf8(patch)?)
}

fn exit_code(response: &serde_json::Value) -> Result<i32> {
    let score = response["score"].as_u64().context("missing score")?;
    ensure!((1..=5).contains(&score), "invalid score");
    Ok(i32::from(score < 4))
}
#[tokio::main]
pub async fn run(base: Option<String>) -> Result<i32> {
    let patch = diff(base.as_deref())?;
    ensure!(!patch.is_empty(), "no tracked changes to review");
    let token = std::env::var("NITPICK_TOKEN").context("set NITPICK_TOKEN from nitpick.sh/settings")?;
    let result = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(100))
        .build()?
        .post("https://nitpick.sh/api/v1/reviews")
        .bearer_auth(token)
        .json(&serde_json::json!({"diff":patch}))
        .send()
        .await?
        .error_for_status()?
        .json::<serde_json::Value>()
        .await?;
    let status = exit_code(&result)?;
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(status)
}

#[test]
fn rejects_options_and_invalid_scores() {
    assert!(diff(Some("--output=bad")).is_err());
    for (score, code) in [(0, None), (3, Some(1)), (4, Some(0)), (6, None)] {
        assert_eq!(exit_code(&serde_json::json!({"score":score})).ok(), code);
    }
}
