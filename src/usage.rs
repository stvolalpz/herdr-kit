//! Plan limits, asked of the official CLIs: no keys or keychain are read here.
use crate::{claude, codex::Codex, history::ms, hub::Hub};
use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use std::{process::Stdio, sync::Mutex, time::{Duration, SystemTime}};

pub struct Usage {
    last: Mutex<Value>,
    busy: tokio::sync::Mutex<()>,
    /// The key of a reset nobody has heard the end of.
    attempt: tokio::sync::Mutex<Option<String>>,
}

/// `plan`: the limit of the whole plan, not of one model.
fn window(name: &str, plan: bool, percent: &Value, resets: Value) -> Option<Value> {
    Some(json!({"name": name, "plan": plan, "percent": percent.as_f64()?, "resets": resets}))
}

fn claude_windows(r: &Value) -> Vec<Value> {
    let rl = &r["rate_limits"];
    if let Some(l) = rl["limits"].as_array().filter(|l| !l.is_empty()) {
        return l.iter().filter_map(|l| {
            let scope = l["scope"]["model"]["display_name"].as_str().or(l["scope"]["surface"].as_str());
            let (name, plan) = match (l["kind"].as_str()?, scope) { ("session", _) => (tr!("5h").into(), true), ("weekly_all", _) => (tr!("Week").into(), true), (_, Some(s)) => (s.to_owned(), false), (k, _) => (k.to_owned(), false) };
            window(&name, plan, &l["percent"], l["resets_at"].clone())
        }).collect();
    }
    [("five_hour", tr!("5h")), ("seven_day", tr!("Week"))].iter().filter_map(|(k, n)| window(n, true, &rl[k]["utilization"], rl[k]["resets_at"].clone())).collect()
}

fn gemini_group(name: &str) -> bool {
    let s = name.trim().to_ascii_lowercase();
    s.starts_with("gemini") && !s.contains("claude") && !s.contains("gpt")
}

fn gemini_window_name(raw: &str) -> (String, u8) {
    let s = raw.trim();
    let low = s.to_ascii_lowercase();
    if low == "5h" || low.contains("five hour") || low.contains("5-hour") || low.contains("5 hour") {
        (tr!("5h").into(), 0)
    } else if low == "weekly" || low.contains("weekly") || low.contains("week") || low.contains("7 day") || low.contains("7-day") {
        (tr!("Week").into(), 1)
    } else {
        let trimmed = s.strip_suffix(" Limit Remaining").or_else(|| s.strip_suffix(" Remaining")).unwrap_or(s).trim();
        (if trimmed.is_empty() { tr!("Limit").into() } else { trimmed.to_owned() }, 2)
    }
}

fn gemini_windows(r: &Value) -> Vec<Value> {
    let mut items: Vec<(u8, usize, Value)> = vec![];
    if let Some(resp) = r["response"].as_str() {
        for (idx, line) in resp.lines().enumerate() {
            let line = line.trim_matches('\r');
            if line.trim().is_empty() { continue }
            let parts: Vec<&str> = line.split('\t').map(str::trim).collect();
            if parts.len() < 3 || !gemini_group(parts[0]) { continue }
            let Ok(rem) = parts[2].trim_end_matches('%').trim().parse::<f64>() else { continue };
            if !rem.is_finite() { continue }
            // `agy` reports remaining %, while Herdr Kit stores used %.
            let used = (100.0 - rem.clamp(0.0, 100.0)).clamp(0.0, 100.0);
            let resets = parts.get(3).copied().filter(|s| !s.is_empty()).map_or(Value::Null, |s| Value::String(s.to_owned()));
            let (name, rank) = gemini_window_name(parts[1]);
            if let Some(w) = window(&name, true, &json!(used), resets) {
                items.push((rank, idx, w));
            }
        }
    }
    if items.is_empty() && let Some(groups) = r["command"]["data"]["groups"].as_array() {
        let mut idx = 0usize;
        for g in groups {
            if !g["name"].as_str().is_some_and(gemini_group) { continue }
            for b in g["buckets"].as_array().into_iter().flatten() {
                let Some(frac) = b["remaining_fraction"].as_f64().filter(|x| x.is_finite()) else { continue };
                let rem = (frac * 100.0).round().clamp(0.0, 100.0);
                let used = (100.0 - rem).clamp(0.0, 100.0);
                let resets = b["reset_time"].as_str().filter(|s| !s.is_empty()).map_or(Value::Null, |s| Value::String(s.to_owned()));
                let raw = b["window"].as_str().or(b["name"].as_str()).unwrap_or("");
                let (name, rank) = gemini_window_name(raw);
                if let Some(w) = window(&name, true, &json!(used), resets) {
                    items.push((rank, idx, w));
                    idx += 1;
                }
            }
        }
    }
    items.sort_by_key(|(rank, idx, _)| (*rank, *idx));
    items.into_iter().map(|(_, _, w)| w).collect()
}

fn parse_agy_json(stdout: &str) -> Result<Value> {
    let trimmed = stdout.trim();
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) { return Ok(v) }
    for line in trimmed.lines().rev() {
        let l = line.trim();
        if l.starts_with('{') && let Ok(v) = serde_json::from_str::<Value>(l) { return Ok(v) }
    }
    bail!("agy: invalid JSON")
}

async fn gemini_limits() -> Result<Vec<Value>> {
    let bin = crate::acp::known::row("antigravity")
        .and_then(|r| r.program())
        .or_else(|| crate::acp::known::program("agy", &["~/AppData/Local/agy/bin", "~/.local/bin"]))
        .unwrap_or_else(|| "agy".into());
    let mut cmd = tokio::process::Command::new(&bin);
    cmd.args(["usage", "--json"])
        .current_dir(crate::home())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(0x08000000);
    let out = match tokio::time::timeout(Duration::from_secs(20), cmd.output()).await {
        Ok(r) => r.with_context(|| said!("Couldn't start {0}", "agy"))?,
        Err(_) => bail!(said!("{0} didn't answer", "agy")),
    };
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    if !out.status.success() {
        let msg = stderr.trim();
        let msg = if msg.is_empty() { stdout.trim() } else { msg };
        if msg.is_empty() { bail!("agy exited with {}", out.status) } else { bail!("agy: {msg}") }
    }
    let v = parse_agy_json(&stdout)?;
    if let Some(status) = v["status"].as_str() && !status.eq_ignore_ascii_case("SUCCESS") {
        let detail = v["error"].as_str().or(v["response"].as_str()).map(str::trim).filter(|s| !s.is_empty()).unwrap_or(status);
        bail!("agy: {detail}");
    }
    let windows = gemini_windows(&v);
    if windows.is_empty() { bail!("agy: no Gemini limits") }
    Ok(windows)
}

fn codex_windows(r: &Value) -> Vec<Value> {
    let one = json!({"codex": r["rateLimits"]});
    let all = r["rateLimitsByLimitId"].as_object().filter(|m| !m.is_empty()).or(one.as_object());
    let mut out = vec![];
    for (id, s) in all.into_iter().flatten() {
        for w in [&s["primary"], &s["secondary"]] {
            let span = match w["windowDurationMins"].as_u64() { Some(m) if m >= 10_000 => tr!("Week").into(), Some(m) if m >= 1440 => tr!("{0}d", m / 1440), Some(m) => tr!("{0}h", m / 60), None => tr!("Limit").into() };
            let name = if id == "codex" { span } else { format!("{} · {span}", s["limitName"].as_str().unwrap_or(id)) };
            out.extend(window(&name, id == "codex", &w["usedPercent"], w["resetsAt"].as_u64().map_or(Value::Null, |t| (t * 1000).into())));
        }
    }
    out
}

/// Resets the person may use when they like. null: this Codex or this plan doesn't tell of them.
fn codex_resets(r: &Value) -> Value {
    let c = &r["rateLimitResetCredits"];
    let Some(count) = c["availableCount"].as_u64() else { return Value::Null };
    let until = c["credits"].as_array().into_iter().flatten().filter(|x| x["status"] == "available").filter_map(|x| x["expiresAt"].as_u64()).min();
    json!({"count": count, "until": until.map(|t| t * 1000)})
}
fn codex_part(r: &Value, now: u64) -> Value {
    json!({"windows": codex_windows(r), "resets": codex_resets(r), "at": now})
}
fn merge_part(old: &Value, k: &str, r: Result<Value>) -> Value {
    match r {
        Ok(v) => v,
        Err(e) => {
            let mut o = if old[k].is_object() { old[k].clone() } else { json!({"windows": []}) };
            o["error"] = e.to_string().into();
            o
        }
    }
}
/// How much of the plan is used, all its windows together.
fn spent(part: &Value) -> f64 {
    part["windows"].as_array().into_iter().flatten().filter(|w| w["plan"] == true).filter_map(|w| w["percent"].as_f64()).sum()
}

/// The last numbers, so a new window shows them at once.
fn cache() -> std::path::PathBuf {
    crate::state_dir().join("usage.json")
}

impl Usage {
    pub fn new() -> Self {
        Self { last: Mutex::new(std::fs::read_to_string(cache()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(json!({"at": 0, "gemini": null, "codex": null}))), busy: Default::default(), attempt: Default::default() }
    }
    pub fn last(&self) -> Value {
        self.last.lock().unwrap().clone()
    }
    /// Fresh numbers at most every `age` ms; a failed read keeps the old ones and says so.
    pub async fn read(&self, codex: &Codex, hub: &Hub, age: u64) -> Value {
        let _one = self.busy.lock().await;
        let old = self.last();
        let now = ms(SystemTime::now());
        if now.saturating_sub(old["at"].as_u64().unwrap_or(0)) < age && old["gemini"].is_object() && old["codex"].is_object() {
            return old;
        }
        // A slow optional CLI must not hold up the two existing meters or a
        // Codex reset. Publish them first and release the lock while it finishes.
        let primary = async move {
            let (a, b) = tokio::join!(gemini_limits(), codex.limits());
            self.tell(hub, json!({
                "at": now, "claude": old["claude"],
                "gemini": merge_part(&old, "gemini", a.map(|w| json!({"windows": w, "at": now}))),
                "codex": merge_part(&old, "codex", b.map(|r| codex_part(&r, now))),
            }));
            drop(_one);
        };
        let ((), c) = tokio::join!(primary, claude::limits());
        let _one = self.busy.lock().await;
        let mut v = self.last();
        // Another refresh may have won, or a reset changed just the Codex part.
        if v["at"] != now { return v }
        let third = match c {
            Ok(None) => Value::Null,
            Ok(Some(r)) => {
                let windows = claude_windows(&r);
                if windows.is_empty() { Value::Null } else { json!({"windows": windows, "at": now}) }
            }
            Err(e) => merge_part(&v, "claude", Err(e)),
        };
        if v["claude"] == third { return v }
        v["claude"] = third;
        self.tell(hub, v)
    }
    fn tell(&self, hub: &Hub, v: Value) -> Value {
        *self.last.lock().unwrap() = v.clone();
        let _ = crate::cache::write(&cache(), v.to_string());
        hub.publish("usage", Some("all"), v.clone());
        v
    }
    /// Uses one reset of Codex and says how it ended, in the words of its protocol. Until that is known the next try goes under the same key, so it can't use up a second one.
    pub async fn reset(&self, codex: &Codex, hub: &Hub) -> Result<Value> {
        let Ok(mut attempt) = self.attempt.try_lock() else { bail!(said!("A reset is already being used")) };
        let key = attempt.get_or_insert_with(|| uuid::Uuid::new_v4().to_string()).clone();
        let end = codex.reset(&key).await?;
        *attempt = None;
        let _one = self.busy.lock().await;
        let mut v = self.last();
        let before = spent(&v["codex"]);
        // The new numbers may come a moment later than the answer.
        for n in 0..if end == "reset" { 5 } else { 1 } {
            if n > 0 { tokio::time::sleep(Duration::from_millis(400)).await }
            let Ok(r) = codex.limits().await else { continue };
            v["codex"] = codex_part(&r, ms(SystemTime::now()));
            if spent(&v["codex"]) < before { break }
        }
        self.tell(hub, v);
        Ok(json!(end))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scoped_windows_do_not_limit_the_whole_plan() {
        let windows = claude_windows(&json!({"rate_limits": {"limits": [
            {"kind": "session", "percent": 20},
            {"kind": "weekly_scoped", "percent": 98, "scope": {"model": {"display_name": "Large"}}}
        ]}}));
        assert_eq!(windows[0]["plan"], true);
        assert_eq!(windows[1]["plan"], false);
        let old = claude_windows(&json!({"rate_limits": {"seven_day": {"utilization": 34}}}));
        assert_eq!(old[0]["percent"].as_f64(), Some(34.0));
    }
    #[test]
    fn gemini_and_codex_shapes_become_windows() {
        let g = gemini_windows(&json!({
            "status": "SUCCESS",
            "response": "Gemini Models\tWeekly Limit Remaining\t99%\t2027-01-04T04:42:02Z\nGemini Models\tFive Hour Limit Remaining\t94%\t2026-12-29T11:05:00Z\nClaude and GPT models\tWeekly Limit Remaining\t10%\t2027-01-04T04:42:02Z\nClaude and GPT models\tFive Hour Limit Remaining\t5%\t2026-12-29T11:05:00Z\n"
        }));
        assert_eq!(g, [
            json!({"name": "5h", "plan": true, "percent": 6.0, "resets": "2026-12-29T11:05:00Z"}),
            json!({"name": "Week", "plan": true, "percent": 1.0, "resets": "2027-01-04T04:42:02Z"}),
        ]);
        let fallback = gemini_windows(&json!({
            "response": "",
            "command": {"data": {"groups": [
                {"name": "Claude and GPT models", "buckets": [{"window": "5h", "remaining_fraction": 0.1}]},
                {"name": "Gemini Models", "buckets": [
                    {"window": "weekly", "remaining_fraction": 0.9806, "reset_time": "2027-01-04T04:42:02Z"},
                    {"window": "5h", "remaining_fraction": 1.0}
                ]}
            ]}}
        }));
        assert_eq!(fallback, [
            json!({"name": "5h", "plan": true, "percent": 0.0, "resets": null}),
            json!({"name": "Week", "plan": true, "percent": 2.0, "resets": "2027-01-04T04:42:02Z"}),
        ]);
        let x = codex_windows(&json!({"rateLimits": {"primary": {"usedPercent": 7, "windowDurationMins": 10080, "resetsAt": 5}, "secondary": null}}));
        assert_eq!(x, [json!({"name": "Week", "plan": true, "percent": 7.0, "resets": 5000})]);
    }
    #[test]
    fn error_keeps_last_windows_or_returns_empty() {
        let prev = json!({"gemini": {"windows": [{"name": "5h", "plan": true, "percent": 6.0, "resets": null}], "at": 100}});
        let kept = merge_part(&prev, "gemini", Err(anyhow::anyhow!("boom")));
        assert_eq!(kept["windows"][0]["percent"], 6.0);
        assert_eq!(kept["at"], 100);
        assert_eq!(kept["error"], "boom");
        let empty = merge_part(&json!({"gemini": null}), "gemini", Err(anyhow::anyhow!("boom")));
        assert_eq!(empty, json!({"windows": [], "error": "boom"}));
    }
    #[test]
    fn resets_are_counted_and_the_first_to_go_is_named() {
        let credit = |status: &str, until: Value| json!({"id": "c", "status": status, "expiresAt": until});
        let r = json!({"rateLimitResetCredits": {"availableCount": 3, "credits": [credit("available", json!(9)), credit("available", json!(7)), credit("redeemed", json!(2)), credit("available", Value::Null)]}});
        assert_eq!(codex_resets(&r), json!({"count": 3, "until": 7000}));
        assert_eq!(codex_resets(&json!({"rateLimitResetCredits": {"availableCount": 0, "credits": null}})), json!({"count": 0, "until": null}));
        assert_eq!(codex_resets(&json!({"rateLimitResetCredits": null})), Value::Null);
    }
}
