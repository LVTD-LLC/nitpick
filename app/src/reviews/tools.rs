//! Agent access shares the dashboard's account boundary and repository verification.
use super::*;

pub fn list() -> Vec<Value> {
    let specs = [
        (
            "get_review_settings",
            "Read model, preferences, repository status and approved GitHub choices. Never returns keys.",
            json!({}),
            vec![],
            true,
            false,
        ),
        (
            "set_review_preferences",
            "Update review preferences with permission. docs adds upstream references, sticky updates one PR summary, show_cost publishes totals. Paid tokens can incur charges. Never send credentials.",
            json!({"model":{"type":"string"},"focus":{"type":"string"},"drafts":{"type":"boolean"},"inline":{"type":"boolean"},"docs":{"type":"boolean"},"sticky":{"type":"boolean"},"show_cost":{"type":"boolean"}}),
            vec![],
            false,
            false,
        ),
        (
            "enable_repositories",
            "Enable public review posting only for approved repository IDs from get_review_settings after the user confirms.",
            json!({"ids":{"type":"array","items":{"type":"integer"},"minItems":1,"maxItems":50}}),
            vec!["ids"],
            false,
            false,
        ),
        (
            "disconnect_repository",
            "Stop automatic reviews for a connected owner/repository with user confirmation.",
            json!({"repository":{"type":"string"}}),
            vec!["repository"],
            false,
            true,
        ),
        (
            "review_diff",
            "Send a secret-free unified diff to the configured model with permission. May incur charges. Does not publish.",
            json!({"diff":{"type":"string","maxLength":100000}}),
            vec!["diff"],
            false,
            false,
        ),
    ];
    specs
        .into_iter()
        .map(|(name, description, props, required, read, destructive)| {
            json!({
                "name":name,"description":description,
                "inputSchema":{"type":"object","properties":props,"required":required,"additionalProperties":false},
                "annotations":{"readOnlyHint":read,"destructiveHint":destructive,"openWorldHint":!read}
            })
        })
        .collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Preferences {
    model: Option<String>,
    focus: Option<String>,
    inline: Option<bool>,
    drafts: Option<bool>,
    docs: Option<bool>,
    sticky: Option<bool>,
    show_cost: Option<bool>,
}

pub async fn call(s: &SharedState, user: &app_auth::User, name: &str, args: Value) -> Result<Option<Value>, ApiError> {
    let id = user.id;
    let bad = || ApiError::status(StatusCode::BAD_REQUEST, "Invalid arguments or missing review configuration");
    let result = match name {
        "get_review_settings" => {
            let cfg = sqlx::query!(
                "SELECT model,focus,inline_notes,drafts,sticky,show_cost,docs FROM review_settings WHERE user_id=$1",
                id
            )
            .fetch_optional(&s.pool)
            .await?;
            let repos = sqlx::query!("SELECT repo,status FROM review_repos WHERE owner_id=$1 ORDER BY repo", id)
                .fetch_all(&s.pool)
                .await?;
            let choices =
                sqlx::query_scalar!("SELECT choices FROM review_link WHERE user_id=$1 AND expires_at>now()", id)
                    .fetch_optional(&s.pool)
                    .await?
                    .flatten();
            json!({"setup":"https://nitpick.sh/reviews","preferences":cfg.map(|c|json!({"model":c.model,"focus":c.focus,"inline":c.inline_notes,"drafts":c.drafts,"docs":c.docs.unwrap_or(c.model.ends_with(":free")),"sticky":c.sticky,"show_cost":c.show_cost})),
                "repositories":repos.iter().map(|r|json!({"repo":r.repo,"status":r.status})).collect::<Vec<_>>(),"choices":choices})
        }
        "set_review_preferences" => {
            let p: Preferences = serde_json::from_value(args).map_err(|_| bad())?;
            if p.model.as_ref().is_some_and(|m| !m.contains('/') || m.len() > 120 || m.chars().any(char::is_whitespace))
                || p.focus.as_ref().is_some_and(|f| f.len() > 800)
            {
                return Err(bad());
            }
            let res = sqlx::query!(
                "UPDATE review_settings SET model=COALESCE($2,model),focus=COALESCE($3,focus),
                inline_notes=COALESCE($4,inline_notes),drafts=COALESCE($5,drafts),docs=COALESCE($6,docs),sticky=COALESCE($7,sticky),show_cost=COALESCE($8,show_cost) WHERE user_id=$1",
                id,
                p.model,
                p.focus,
                p.inline,
                p.drafts,p.docs,p.sticky,p.show_cost
            )
            .execute(&s.pool)
            .await?;
            if res.rows_affected() != 1 {
                return Err(bad());
            }
            json!({"updated":true})
        }
        "enable_repositories" => {
            let ids: Vec<i64> = serde_json::from_value(args["ids"].clone()).map_err(|_| bad())?;
            link::connect(s, id, &ids).await.map_err(|_| {
                ApiError::status(
                    StatusCode::FORBIDDEN,
                    "Confirm GitHub admin access at https://nitpick.sh/reviews?tab=github",
                )
            })?;
            json!({"enabled":ids})
        }
        "disconnect_repository" => {
            let repo = args["repository"].as_str().ok_or_else(bad)?;
            let res = sqlx::query!("DELETE FROM review_repos WHERE owner_id=$1 AND repo=$2", id, repo)
                .execute(&s.pool)
                .await?;
            json!({"disconnected":res.rows_affected()==1})
        }
        "review_diff" => {
            let diff = args["diff"].as_str().ok_or_else(bad)?;
            if diff.trim().is_empty() || diff.len() > 100_000 {
                return Err(bad());
            }
            let report = review(s, id, diff, "")
                .await
                .map_err(|_| ApiError::status(StatusCode::BAD_GATEWAY, "Review failed; check model and key"))?;
            json!(report)
        }
        _ => return Ok(None),
    };
    Ok(Some(result))
}
