//! Local references, not a call graph. Only rank blobs selected before any model request.
use super::{Report, Value};
use std::collections::BTreeSet;

fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').filter(|w| !w.is_empty())
}

fn calls(line: &str) -> impl Iterator<Item = &str> {
    line.match_indices('(').filter_map(|(i, _)| {
        let prefix = &line[..i];
        let name = prefix.trim_end().rsplit(|c: char| !c.is_ascii_alphanumeric() && c != '_').next()?;
        (name.len() >= 4
            && name.len() <= 80
            && !matches!(
                name,
                "return"
                    | "match"
                    | "while"
                    | "Some"
                    | "None"
                    | "self"
                    | "function"
                    | "print"
                    | "unwrap"
                    | "clone"
                    | "into"
                    | "from"
                    | "expect"
                    | "assert"
                    | "format"
                    | "String"
                    | "push"
                    | "filter"
                    | "collect"
                    | "iter"
                    | "switch"
                    | "catch"
                    | "require"
            ))
        .then_some(name)
    })
}

pub fn symbols(files: &[Value]) -> BTreeSet<&str> {
    let patches = || files.iter().take(12).filter_map(|f| f["patch"].as_str()).flat_map(str::lines);
    let mut names = BTreeSet::new();
    for line in patches().filter(|l| l.starts_with("@@")).chain(patches()) {
        for name in calls(line) {
            names.insert(name);
            if names.len() == 32 {
                return names;
            }
        }
    }
    names
}

pub fn nearby(path: &str, changed: &str) -> Option<u8> {
    let (dir, _) = changed.rsplit_once('/').unwrap_or(("", changed));
    let ext = changed.rsplit_once('.')?.1;
    if ext == "md" || path.rsplit_once('.')?.1 != ext {
        return None;
    }
    if path.strip_suffix(ext)?.strip_suffix('.')? == dir {
        return Some(4);
    }
    let (other, file) = path.rsplit_once('/').unwrap_or(("", path));
    let test = file.contains("test") || file.contains("spec") || matches!(other, "tests" | "test" | "spec");
    if other == dir || test { Some(if test { 5 } else { 6 }) } else { None }
}

#[derive(Default)]
pub struct Evidence {
    pub text: String,
    extra: Vec<Window>,
}
struct Window {
    snippet: String,
    names: BTreeSet<String>,
    rank: u8,
}

fn anchor(patch: &str) -> usize {
    patch
        .lines()
        .find_map(|line| line.strip_prefix("@@ -")?.split([',', ' ']).next()?.parse::<usize>().ok())
        .unwrap_or(1)
        .saturating_sub(1)
}

fn excerpt(path: &str, text: &str, at: usize) -> String {
    let start = text.ceil_char_boundary(at.saturating_sub(1200).min(text.len().saturating_sub(4000)));
    let end = text.floor_char_boundary((start + 4000).min(text.len()));
    let line = 1 + text[..start].bytes().filter(|b| *b == b'\n').count();
    format!("\nBase revision: {path} (excerpt from line {line})\n{}\n", &text[start..end])
}

impl Evidence {
    pub fn add(&mut self, rank: u8, path: &str, text: &str, files: &[Value], symbols: &BTreeSet<&str>) {
        let mut names = BTreeSet::new();
        let mut pos = None;
        if rank >= 4 || rank == 1 {
            let mut offset = 0;
            for line in text.split_inclusive('\n') {
                for name in calls(line).filter(|n| symbols.contains(n)) {
                    pos.get_or_insert(offset + line.find(name).unwrap_or_default());
                    names.insert(name.to_string());
                }
                offset += line.len();
            }
            if rank >= 4 && names.is_empty() {
                return;
            }
        }
        let at = files
            .iter()
            .find(|f| f["filename"] == path)
            .and_then(|f| f["patch"].as_str())
            .map(|p| text.split_inclusive('\n').take(anchor(p)).map(str::len).sum())
            .or(pos)
            .unwrap_or_default();
        self.extra.push(Window { snippet: excerpt(path, text, at), names, rank });
    }

    pub fn prepare(&mut self) {
        // Prefer concrete references over generic README text. Keep room for the second look.
        self.extra.sort_by_key(|w| (if w.rank == 3 { 7 } else { w.rank }, std::cmp::Reverse(w.names.len())));
        let n = if self.extra.len() <= 6 { self.extra.len() } else { 4 };
        for w in self.extra.drain(..n) {
            self.text.push_str(&w.snippet);
        }
    }

    pub fn investigate(&mut self, draft: &Report) {
        let hints: BTreeSet<_> =
            words(&draft.summary).chain(draft.findings.iter().flat_map(|f| words(&f.comment))).collect();
        self.extra.sort_by_key(|w| std::cmp::Reverse(w.names.iter().filter(|n| hints.contains(n.as_str())).count()));
        for w in self.extra.drain(..).take(2) {
            self.text.push_str(&w.snippet);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn caller_and_late_hunk_beat_prefix_noise() {
        let files = [
            json!({"filename":"src/billing/rates.rs","patch":"@@ -5001 +5001 @@ fn charge_total()\n-old()\n+normalize() "}),
        ];
        let symbols = symbols(&files);
        let mut ev = Evidence::default();
        for (path, body) in [("src/billing.rs", "charge_total(0)"), ("src/billing/unrelated.rs", "overcharge_total(0)")]
        {
            ev.add(nearby(path, "src/billing/rates.rs").unwrap(), path, &("α\n".repeat(5000) + body), &files, &symbols);
        }
        ev.add(2, "src/billing/rates.rs", &("β\n".repeat(5000) + "contract"), &files, &symbols);
        ev.prepare();
        assert!(ev.text.contains("charge_total(0)") && ev.text.contains("contract"));
        assert!(!ev.text.contains("unrelated"));
        assert!(ev.text.len() < 8300);
    }
    #[test]
    fn draft_can_prioritize_only_prefetched_matches() {
        let files = [json!({"patch":"+charge_total(normalize())"})];
        let mut ev = Evidence::default();
        for i in 0..10 {
            ev.add(
                6,
                &format!("{i}.py"),
                if i == 9 { "normalize()" } else { "charge_total()" },
                &files,
                &symbols(&files),
            );
        }
        ev.prepare();
        assert!(!ev.text.contains("9.py"));
        ev.investigate(
            &serde_json::from_value(json!({"summary":"normalize() ../../other.py","findings":[],"score":4})).unwrap(),
        );
        assert!(ev.text.contains("9.py") && !ev.text.contains("other.py"));
        assert_eq!(ev.text.matches("Base revision:").count(), 6);
    }
}

#[tokio::test]
#[ignore = "six free-route OpenRouter calls on synthetic data; inspect output for the actual failure"]
async fn caller_ablation() -> anyhow::Result<()> {
    use super::{REVIEWER, VERIFIER, patch, priority, review};
    let key = std::env::var("NITPICK_OPENROUTER_API_KEY")?;
    let files = [
        serde_json::json!({"filename":"src/labels.py","patch":"@@ -1,2 +1,2 @@\n def status_label(active):\n-    return 'active' if active else 'paused'\n+    return 'running' if active else 'paused'"}),
    ];
    let diff = patch(&files)?;
    for (case, expected) in [("baseline", None), ("regression", Some("active")), ("clean", Some("running"))] {
        if std::env::var("NITPICK_CASE").is_ok_and(|only| only != case) {
            continue;
        }
        let mut ev = Evidence::default();
        let path = "src/panel.py";
        if let Some(key) = expected {
            let code = format!(
                "from .labels import status_label\ndef badge(active):\n    return {{'{key}': 'green', 'paused': 'gray'}}[status_label(active)]"
            );
            ev.add(priority(path, &files).unwrap(), path, &code, &files, &symbols(&files));
        }
        ev.prepare();
        let result = review(&key, REVIEWER, VERIFIER, "", &diff, ev).await?;
        println!("{case}: {}", serde_json::to_string(&result)?);
        if case == "regression" {
            assert!(
                result
                    .findings
                    .iter()
                    .any(|f| f.path == "src/labels.py" && f.line == 2 && f.comment.contains("running"))
            );
        } else {
            assert!(result.findings.is_empty());
        }
    }
    Ok(())
}
