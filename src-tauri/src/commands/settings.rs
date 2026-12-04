use crate::db::now_epoch_ms;
use crate::gemini::{
    get_env_gemini_keys, mask_api_key, merge_unique_keys, parse_api_keys,
    reset_gemini_key_cooldowns, DEFAULT_GEMINI_MODEL,
};
use crate::AppState;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::State;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct MaskedKeyEntry {
    index: usize,
    masked: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSettingsPayload {
    pub api_key: Option<String>,
    pub api_keys: Option<Value>,
    pub selected_model: Option<String>,
    pub clear_custom_keys: Option<bool>,
    pub append_keys: Option<bool>,
}

fn format_masked_entries(keys: &[String]) -> Vec<MaskedKeyEntry> {
    keys.iter()
        .enumerate()
        .map(|(i, k)| MaskedKeyEntry {
            index: i + 1,
            masked: mask_api_key(k),
        })
        .collect()
}

fn summarize_masked_key(keys: &[String]) -> String {
    match keys.len() {
        0 => String::new(),
        1 => mask_api_key(&keys[0]),
        n => format!("{n} API Key ({}, ...)", mask_api_key(&keys[0])),
    }
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Value, String> {
    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let row: rusqlite::Result<(Option<String>, Option<String>)> = conn.query_row(
        "SELECT apiKey, selectedModel FROM Settings WHERE id = 'singleton' LIMIT 1",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    );

    let (raw_key, raw_model) = row.unwrap_or((None, None));
    let selected_model = raw_model
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_GEMINI_MODEL.to_string());

    let custom_keys = parse_api_keys(raw_key.as_deref());
    let env_keys = get_env_gemini_keys();
    let all_keys = merge_unique_keys(&[&custom_keys, &env_keys]);

    Ok(json!({
        "success": true,
        "hasCustomKey": !custom_keys.is_empty(),
        "customKeyCount": custom_keys.len(),
        "envKeyCount": env_keys.len(),
        "totalActiveKeys": all_keys.len(),
        "maskedKey": summarize_masked_key(&custom_keys),
        "maskedKeys": format_masked_entries(&custom_keys),
        "maskedEnvKeys": format_masked_entries(&env_keys),
        "selectedModel": selected_model,
        "isEnvKeyPresent": !env_keys.is_empty()
    }))
}

#[tauri::command]
pub fn save_settings(
    state: State<'_, AppState>,
    payload: SaveSettingsPayload,
) -> Result<Value, String> {
    let chosen_model = payload
        .selected_model
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| DEFAULT_GEMINI_MODEL.to_string());

    let conn = state.db.connect().map_err(|e| e.to_string())?;
    let existing: rusqlite::Result<Option<String>> = conn.query_row(
        "SELECT apiKey FROM Settings WHERE id = 'singleton' LIMIT 1",
        [],
        |r| r.get(0),
    );
    let row_exists = existing.is_ok();
    let existing_raw_key = existing.ok().flatten();

    let mut final_api_key = existing_raw_key.clone();

    if payload.clear_custom_keys == Some(true) {
        final_api_key = None;
    } else {
        let incoming_raw: Option<String> = match payload.api_keys {
            Some(Value::Array(arr)) => {
                let joined: Vec<String> = arr
                    .into_iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect();
                Some(joined.join("\n"))
            }
            Some(Value::String(s)) => Some(s),
            _ => payload.api_key.filter(|s| !s.trim().is_empty()),
        };

        if let Some(raw) = incoming_raw {
            let incoming_keys = parse_api_keys(Some(&raw));
            if payload.append_keys == Some(true) {
                let old_keys = parse_api_keys(existing_raw_key.as_deref());
                let merged = merge_unique_keys(&[&old_keys, &incoming_keys]);
                final_api_key = if merged.is_empty() {
                    None
                } else {
                    Some(merged.join("\n"))
                };
            } else {
                final_api_key = if incoming_keys.is_empty() {
                    None
                } else {
                    Some(incoming_keys.join("\n"))
                };
            }
        }
    }

    let now_ms = now_epoch_ms();
    if row_exists {
        conn.execute(
            "UPDATE Settings SET apiKey = ?1, selectedModel = ?2, updatedAt = ?3 WHERE id = 'singleton'",
            params![final_api_key, chosen_model, now_ms],
        )
        .map_err(|e| e.to_string())?;
    } else {
        conn.execute(
            "INSERT INTO Settings (id, apiKey, selectedModel, updatedAt, createdAt) VALUES ('singleton', ?1, ?2, ?3, ?4)",
            params![final_api_key, chosen_model, now_ms, now_ms],
        )
        .map_err(|e| e.to_string())?;
    }

    reset_gemini_key_cooldowns();

    let custom_keys = parse_api_keys(final_api_key.as_deref());
    let env_keys = get_env_gemini_keys();
    let all_keys = merge_unique_keys(&[&custom_keys, &env_keys]);

    Ok(json!({
        "success": true,
        "message": "Pengaturan model AI dan daftar API Key berhasil disimpan.",
        "selectedModel": chosen_model,
        "hasCustomKey": !custom_keys.is_empty(),
        "customKeyCount": custom_keys.len(),
        "envKeyCount": env_keys.len(),
        "totalActiveKeys": all_keys.len(),
        "maskedKey": summarize_masked_key(&custom_keys),
        "maskedKeys": format_masked_entries(&custom_keys)
    }))
}
