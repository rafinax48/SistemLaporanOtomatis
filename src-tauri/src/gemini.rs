use crate::db::Database;
use once_cell::sync::Lazy;
use reqwest::Client;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const DEFAULT_GEMINI_MODEL: &str = "gemini-3.8-flash";

pub const DEFAULT_GEMINI_CANDIDATE_MODELS: &[&str] = &[
    "gemini-3.8-flash",
    "gemini-4-hydrogen",
    "gemini-3.6-flash",
    "gemini-3.5-flash-lite",
    "gemini-3.5-flash",
    "gemini-flash-latest",
];

#[derive(Debug, Clone)]
pub struct GeminiKeyStatus {
    pub blocked_until_ms: u128,
    pub reason: String,
    pub permanent_fail: bool,
    pub fail_count: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiFailoverAttempt {
    pub key_number: usize,
    pub key_masked: String,
    pub model: String,
    pub status: Option<u16>,
    pub ok: bool,
    pub reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GeminiFailoverResult {
    pub success: bool,
    pub raw_text: Option<String>,
    pub data: Option<Value>,
    pub model_used: Option<String>,
    pub key_number: Option<usize>,
    pub key_masked: Option<String>,
    pub total_keys_configured: usize,
    pub attempts: Vec<GeminiFailoverAttempt>,
    pub error_msg: Option<String>,
}

#[derive(Debug, Clone)]
pub struct GeminiConfig {
    pub keys: Vec<String>,
    pub custom_keys: Vec<String>,
    pub env_keys: Vec<String>,
    pub model_name: String,
}

static GEMINI_KEY_HEALTH: Lazy<Mutex<HashMap<String, GeminiKeyStatus>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

static HTTP_CLIENT: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .unwrap_or_else(|_| Client::new())
});

fn now_ms() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

pub fn reset_gemini_key_cooldowns() {
    if let Ok(mut guard) = GEMINI_KEY_HEALTH.lock() {
        guard.clear();
    }
}

pub fn mask_api_key(key: &str) -> String {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = trimmed.chars().collect();
    if chars.len() <= 10 {
        return "••••••••".to_string();
    }
    let head: String = chars[..8].iter().collect();
    let tail: String = chars[chars.len() - 4..].iter().collect();
    format!("{head}...{tail}")
}

/// Parse single or multiple Gemini API keys separated by newlines, commas, or semicolons,
/// including numbered lists such as `1. API1 = AQ....`.
pub fn parse_api_keys(raw: Option<&str>) -> Vec<String> {
    let Some(text) = raw else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut seen = HashSet::new();

    for raw_token in text.split(|c| c == '\n' || c == '\r' || c == ',' || c == ';') {
        let mut token = raw_token.trim().trim_matches('"').trim_matches('\'').trim();
        if token.is_empty() {
            continue;
        }

        // Strip leading numbering like "1. " or "2) "
        if let Some(pos) = token.find(['.', ')']) {
            let prefix = &token[..pos];
            if !prefix.is_empty() && prefix.chars().all(|c| c.is_ascii_digit() || c.is_whitespace()) {
                token = token[pos + 1..].trim();
            }
        }

        // Strip optional label prefix like "API1 = AQ...." or "KEY_1: AIza..."
        if let Some(sep_pos) = token.find(['=', ':']) {
            let label = token[..sep_pos].trim();
            if !label.is_empty()
                && label.len() <= 24
                && label
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == ' ')
            {
                let rhs = token[sep_pos + 1..]
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .trim();
                if !rhs.is_empty() {
                    token = rhs;
                }
            }
        }

        let lower = token.to_ascii_lowercase();
        if token.len() < 12
            || lower == "your_gemini_api_key_here"
            || lower == "undefined"
            || lower == "null"
        {
            continue;
        }

        if seen.insert(token.to_string()) {
            out.push(token.to_string());
        }
    }

    out
}

pub fn merge_unique_keys(groups: &[&[String]]) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for group in groups {
        for key in *group {
            if seen.insert(key.clone()) {
                out.push(key.clone());
            }
        }
    }
    out
}

pub fn get_env_gemini_keys() -> Vec<String> {
    let mut collected = Vec::new();
    if let Ok(val) = std::env::var("GEMINI_API_KEYS") {
        collected.extend(parse_api_keys(Some(&val)));
    }
    if let Ok(val) = std::env::var("GEMINI_API_KEY") {
        collected.extend(parse_api_keys(Some(&val)));
    }
    for i in 1..=20 {
        let var_name = format!("GEMINI_API_KEY_{i}");
        if let Ok(val) = std::env::var(&var_name) {
            collected.extend(parse_api_keys(Some(&val)));
        }
    }
    merge_unique_keys(&[&collected])
}

pub fn get_gemini_config(db: &Database) -> GeminiConfig {
    let mut custom_raw: Option<String> = None;
    let mut model_name = DEFAULT_GEMINI_MODEL.to_string();

    if let Ok(conn) = db.connect() {
        let row: rusqlite::Result<(Option<String>, Option<String>)> = conn.query_row(
            "SELECT apiKey, selectedModel FROM Settings WHERE id = 'singleton' LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        );
        if let Ok((api_key, selected_model)) = row {
            if let Some(k) = api_key {
                if !k.trim().is_empty() {
                    custom_raw = Some(k);
                }
            }
            if let Some(m) = selected_model {
                if !m.trim().is_empty() {
                    model_name = m.trim().to_string();
                }
            }
        }
    }

    let custom_keys = parse_api_keys(custom_raw.as_deref());
    let env_keys = get_env_gemini_keys();
    let keys = merge_unique_keys(&[&custom_keys, &env_keys]);

    GeminiConfig {
        keys,
        custom_keys,
        env_keys,
        model_name,
    }
}

fn get_ordered_keys(keys: &[String]) -> Vec<(usize, String)> {
    let now = now_ms();
    let health = GEMINI_KEY_HEALTH
        .lock()
        .map(|g| g.clone())
        .unwrap_or_default();

    let mut healthy = Vec::new();
    let mut temp_cooled: Vec<(u128, usize, String)> = Vec::new();
    let mut perm_failed: Vec<(u128, usize, String)> = Vec::new();

    for (idx, key) in keys.iter().enumerate() {
        match health.get(key) {
            Some(status) if status.blocked_until_ms > now => {
                if status.permanent_fail {
                    perm_failed.push((status.blocked_until_ms, idx, key.clone()));
                } else {
                    temp_cooled.push((status.blocked_until_ms, idx, key.clone()));
                }
            }
            _ => healthy.push((idx, key.clone())),
        }
    }

    temp_cooled.sort_by_key(|(until, _, _)| *until);
    let mut active_pool: Vec<(usize, String)> = healthy;
    active_pool.extend(temp_cooled.into_iter().map(|(_, idx, k)| (idx, k)));

    if !active_pool.is_empty() {
        return active_pool;
    }

    perm_failed.sort_by_key(|(until, _, _)| *until);
    perm_failed.into_iter().map(|(_, idx, k)| (idx, k)).collect()
}

fn mark_key_healthy(key: &str) {
    if let Ok(mut guard) = GEMINI_KEY_HEALTH.lock() {
        guard.remove(key);
    }
}

fn mark_key_cooldown(key: &str, duration_ms: u128, reason: &str, permanent_fail: bool) {
    if let Ok(mut guard) = GEMINI_KEY_HEALTH.lock() {
        let prev_fails = guard.get(key).map(|s| s.fail_count).unwrap_or(0);
        guard.insert(
            key.to_string(),
            GeminiKeyStatus {
                blocked_until_ms: now_ms() + duration_ms,
                reason: reason.to_string(),
                permanent_fail,
                fail_count: prev_fails + 1,
            },
        );
    }
}

fn classify_http_error(status: u16, err_text: &str) -> (bool, bool, bool, bool) {
    let lower = err_text.to_ascii_lowercase();
    let is_auth_or_invalid_key = status == 401
        || status == 403
        || (status == 400
            && (lower.contains("api_key")
                || lower.contains("api key")
                || lower.contains("permission")
                || lower.contains("unauthenticated")
                || lower.contains("expired")
                || lower.contains("suspended")
                || lower.contains("billing")));

    let is_rate_limit_or_quota = status == 429
        || lower.contains("resource_exhausted")
        || lower.contains("quota")
        || lower.contains("rate limit")
        || lower.contains("too many requests");

    let is_model_not_found = status == 404
        || (status == 400
            && (lower.contains("is not found")
                || lower.contains("not supported for generatecontent")));

    let is_server_or_transient = status >= 500;

    (
        is_auth_or_invalid_key,
        is_rate_limit_or_quota,
        is_model_not_found,
        is_server_or_transient,
    )
}

pub fn extract_json_or_raw(raw_text: &str) -> Value {
    let mut clean = raw_text.trim();
    if let Some(idx) = clean.find("```json") {
        let after = &clean[idx + 7..];
        clean = after.split("```").next().unwrap_or(after).trim();
    } else if let Some(idx) = clean.find("```") {
        let after = &clean[idx + 3..];
        clean = after.split("```").next().unwrap_or(after).trim();
    }

    serde_json::from_str::<Value>(clean).unwrap_or_else(|_| json!({ "raw": raw_text }))
}

struct SingleCallOutcome {
    ok: bool,
    raw_text: Option<String>,
    stop_model: bool,
    fatal_payload_error: bool,
}

pub async fn call_gemini_with_failover(
    keys: &[String],
    candidate_models: &[String],
    contents: Vec<Value>,
    generation_config: Value,
    timeout_secs: u64,
    parse_json: bool,
) -> GeminiFailoverResult {
    if keys.is_empty() {
        return GeminiFailoverResult {
            success: false,
            raw_text: None,
            data: None,
            model_used: None,
            key_number: None,
            key_masked: None,
            total_keys_configured: 0,
            attempts: Vec::new(),
            error_msg: Some(
                "Google Gemini API Key belum disetel. Masukkan minimal satu API Key di menu Pengaturan AI (⚙️)."
                    .to_string(),
            ),
        };
    }

    let ordered_keys = get_ordered_keys(keys);
    let mut models = Vec::new();
    let mut seen_models = HashSet::new();
    for m in candidate_models {
        if !m.trim().is_empty() && seen_models.insert(m.clone()) {
            models.push(m.clone());
        }
    }
    if models.is_empty() {
        models.push(DEFAULT_GEMINI_MODEL.to_string());
    }

    let mut attempts = Vec::new();
    let mut dead_keys = HashSet::new();
    let mut model_not_found = HashSet::new();
    let mut model_overload_count: HashMap<String, usize> = HashMap::new();
    let mut model_timeout_count: HashMap<String, usize> = HashMap::new();
    let mut last_error = "Gagal memanggil Gemini API.".to_string();

    let try_single = async |orig_idx: usize,
                            key: &str,
                            model: &str,
                            attempts: &mut Vec<GeminiFailoverAttempt>,
                            dead_keys: &mut HashSet<String>,
                            model_not_found: &mut HashSet<String>,
                            model_overload_count: &mut HashMap<String, usize>,
                            model_timeout_count: &mut HashMap<String, usize>,
                            last_error: &mut String|
           -> SingleCallOutcome {
        let key_num = orig_idx + 1;
        let masked = mask_api_key(key);
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent?key={key}"
        );
        let payload = json!({
            "contents": contents,
            "generationConfig": generation_config
        });

        let resp_res = HTTP_CLIENT
            .post(&url)
            .json(&payload)
            .timeout(Duration::from_secs(timeout_secs))
            .send()
            .await;

        match resp_res {
            Ok(res) => {
                let status = res.status().as_u16();
                if !res.status().is_success() {
                    let err_text = res.text().await.unwrap_or_default();
                    let snippet: String = err_text.chars().take(160).collect();
                    let short_err = format!("HTTP {status}: {snippet}");
                    *last_error = format!("[Key #{key_num} {masked} | {model}] {short_err}");

                    attempts.push(GeminiFailoverAttempt {
                        key_number: key_num,
                        key_masked: masked.clone(),
                        model: model.to_string(),
                        status: Some(status),
                        ok: false,
                        reason: Some(short_err.clone()),
                    });

                    let (is_auth, is_quota, is_not_found, is_server) =
                        classify_http_error(status, &err_text);

                    if is_auth {
                        mark_key_cooldown(key, 30 * 60 * 1000, &short_err, true);
                        dead_keys.insert(key.to_string());
                        return SingleCallOutcome {
                            ok: false,
                            raw_text: None,
                            stop_model: false,
                            fatal_payload_error: false,
                        };
                    }
                    if is_quota {
                        let lower = err_text.to_ascii_lowercase();
                        let cooldown_ms = if lower.contains("per day") || lower.contains("daily") {
                            5 * 60 * 1000
                        } else {
                            65 * 1000
                        };
                        mark_key_cooldown(key, cooldown_ms, &short_err, false);
                        return SingleCallOutcome {
                            ok: false,
                            raw_text: None,
                            stop_model: false,
                            fatal_payload_error: false,
                        };
                    }
                    if is_not_found {
                        model_not_found.insert(model.to_string());
                        return SingleCallOutcome {
                            ok: false,
                            raw_text: None,
                            stop_model: true,
                            fatal_payload_error: false,
                        };
                    }
                    if is_server {
                        let count = model_overload_count.entry(model.to_string()).or_insert(0);
                        *count += 1;
                        return SingleCallOutcome {
                            ok: false,
                            raw_text: None,
                            stop_model: *count >= 2,
                            fatal_payload_error: false,
                        };
                    }

                    return SingleCallOutcome {
                        ok: false,
                        raw_text: None,
                        stop_model: false,
                        fatal_payload_error: true,
                    };
                }

                let body_json: Value = res.json().await.unwrap_or(Value::Null);
                let raw_text = body_json
                    .get("candidates")
                    .and_then(|c| c.get(0))
                    .and_then(|c| c.get("content"))
                    .and_then(|c| c.get("parts"))
                    .and_then(|p| p.get(0))
                    .and_then(|p| p.get("text"))
                    .and_then(|t| t.as_str())
                    .unwrap_or("")
                    .to_string();

                if raw_text.is_empty() {
                    let msg = "Respons Gemini kosong (tidak ada teks kandidat).".to_string();
                    *last_error = format!("[Key #{key_num} {masked} | {model}] {msg}");
                    attempts.push(GeminiFailoverAttempt {
                        key_number: key_num,
                        key_masked: masked,
                        model: model.to_string(),
                        status: Some(200),
                        ok: false,
                        reason: Some(msg),
                    });
                    return SingleCallOutcome {
                        ok: false,
                        raw_text: None,
                        stop_model: false,
                        fatal_payload_error: false,
                    };
                }

                mark_key_healthy(key);
                attempts.push(GeminiFailoverAttempt {
                    key_number: key_num,
                    key_masked: masked,
                    model: model.to_string(),
                    status: Some(200),
                    ok: true,
                    reason: None,
                });

                SingleCallOutcome {
                    ok: true,
                    raw_text: Some(raw_text),
                    stop_model: false,
                    fatal_payload_error: false,
                }
            }
            Err(err) => {
                let is_timeout = err.is_timeout();
                let msg = if is_timeout {
                    format!("Timeout ({timeout_secs}s)")
                } else {
                    err.to_string()
                };
                *last_error = format!("[Key #{key_num} {masked} | {model}] {msg}");
                attempts.push(GeminiFailoverAttempt {
                    key_number: key_num,
                    key_masked: masked,
                    model: model.to_string(),
                    status: None,
                    ok: false,
                    reason: Some(msg),
                });

                if is_timeout {
                    let count = model_timeout_count.entry(model.to_string()).or_insert(0);
                    *count += 1;
                    if *count >= 2 {
                        return SingleCallOutcome {
                            ok: false,
                            raw_text: None,
                            stop_model: true,
                            fatal_payload_error: false,
                        };
                    }
                }

                SingleCallOutcome {
                    ok: false,
                    raw_text: None,
                    stop_model: false,
                    fatal_payload_error: false,
                }
            }
        }
    };

    // Pass 1: Preferred model across all keys
    let primary_model = &models[0];
    for (orig_idx, key) in &ordered_keys {
        let out = try_single(
            *orig_idx,
            key,
            primary_model,
            &mut attempts,
            &mut dead_keys,
            &mut model_not_found,
            &mut model_overload_count,
            &mut model_timeout_count,
            &mut last_error,
        )
        .await;

        if out.ok {
            let raw = out.raw_text.unwrap_or_default();
            let parsed = if parse_json {
                Some(extract_json_or_raw(&raw))
            } else {
                None
            };
            return GeminiFailoverResult {
                success: true,
                raw_text: Some(raw),
                data: parsed,
                model_used: Some(primary_model.clone()),
                key_number: Some(orig_idx + 1),
                key_masked: Some(mask_api_key(key)),
                total_keys_configured: keys.len(),
                attempts,
                error_msg: None,
            };
        }
        if out.stop_model {
            break;
        }
        if out.fatal_payload_error {
            return GeminiFailoverResult {
                success: false,
                raw_text: None,
                data: None,
                model_used: None,
                key_number: None,
                key_masked: None,
                total_keys_configured: keys.len(),
                attempts,
                error_msg: Some(last_error),
            };
        }
    }

    // Pass 2: Fallback models across viable keys
    for model in &models[1..] {
        if model_not_found.contains(model) {
            continue;
        }
        let viable: Vec<&(usize, String)> = ordered_keys
            .iter()
            .filter(|(_, k)| !dead_keys.contains(k))
            .collect();
        if viable.is_empty() {
            break;
        }

        for (orig_idx, key) in viable {
            let out = try_single(
                *orig_idx,
                key,
                model,
                &mut attempts,
                &mut dead_keys,
                &mut model_not_found,
                &mut model_overload_count,
                &mut model_timeout_count,
                &mut last_error,
            )
            .await;

            if out.ok {
                let raw = out.raw_text.unwrap_or_default();
                let parsed = if parse_json {
                    Some(extract_json_or_raw(&raw))
                } else {
                    None
                };
                return GeminiFailoverResult {
                    success: true,
                    raw_text: Some(raw),
                    data: parsed,
                    model_used: Some(model.clone()),
                    key_number: Some(orig_idx + 1),
                    key_masked: Some(mask_api_key(key)),
                    total_keys_configured: keys.len(),
                    attempts,
                    error_msg: None,
                };
            }
            if out.stop_model {
                break;
            }
            if out.fatal_payload_error {
                return GeminiFailoverResult {
                    success: false,
                    raw_text: None,
                    data: None,
                    model_used: None,
                    key_number: None,
                    key_masked: None,
                    total_keys_configured: keys.len(),
                    attempts,
                    error_msg: Some(last_error),
                };
            }
        }
    }

    GeminiFailoverResult {
        success: false,
        raw_text: None,
        data: None,
        model_used: None,
        key_number: None,
        key_masked: None,
        total_keys_configured: keys.len(),
        attempts,
        error_msg: Some(last_error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_api_keys_formats() {
        let input = r#"
            1. API1 = AQ.DummyTestKeyOne1234567890abcdefghijklmnopqr1111
            2. API2 = AQ.DummyTestKeyTwo1234567890abcdefghijklmnopqr2222,
            "AIzaSyDummyValidTestKey12345678"
            your_gemini_api_key_here
            AQ.DummyTestKeyOne1234567890abcdefghijklmnopqr1111
        "#;
        let parsed = parse_api_keys(Some(input));
        assert_eq!(parsed.len(), 3);
        assert!(parsed[0].starts_with("AQ.DummyTestKeyOne"));
        assert!(parsed[2].starts_with("AIzaSy"));
    }

    #[test]
    fn test_mask_api_key() {
        assert_eq!(
            mask_api_key("AQ.DummyTestKeyOne1234567890abcdefghijklmnopqr1111"),
            "AQ.Dummy...1111"
        );
        assert_eq!(mask_api_key("short"), "••••••••");
    }
}
