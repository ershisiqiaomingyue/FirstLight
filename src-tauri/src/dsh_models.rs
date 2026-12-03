//! 将 DeepSeek Harness 桌面 profile 的 provider 配置覆盖到 ACP profile。
//!
//! DSH 的 `desktop` 与 `acp` 是独立 profile。ACP 自己的 patch 可能留有旧模型，
//! 因此启动 ACP 前从桌面 profile 提取 `dsh-llm-pi-ai` provider 配置并生成隔离 overlay。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

const PLUGIN_NAME: &str = "@deepseek-ai/dsh-llm-pi-ai";
const PLUGIN_ID: &str = "llm-pi-ai";
const OVERLAY_NAME: &str = "dsh-desktop-models.json";

pub fn sync_overlay(engine_store_path: &Path) -> Result<Option<PathBuf>, String> {
    let Some(home) = dsh_home() else {
        return Ok(None);
    };
    let desktop_patch = home
        .join("profiles")
        .join("desktop")
        .join("cordis.patch.yml");
    if !desktop_patch.is_file() {
        return Ok(None);
    }

    let source = fs::read_to_string(&desktop_patch).map_err(|error| {
        format!(
            "无法读取 DSH 桌面模型配置 {}：{error}",
            desktop_patch.display()
        )
    })?;
    let block = plugin_block(&source, PLUGIN_NAME, PLUGIN_ID)
        .ok_or_else(|| format!("{} 中没有找到 {PLUGIN_NAME} 配置", desktop_patch.display()))?;
    let entries: Vec<Value> = serde_yaml::from_str(&block)
        .map_err(|error| format!("无法解析 DSH provider 配置：{error}"))?;
    let plugin = entries.first().ok_or("DSH provider 配置为空")?;
    let providers = plugin
        .get("config")
        .and_then(|config| config.get("providers"))
        .filter(|providers| providers.as_object().is_some_and(|items| !items.is_empty()))
        .ok_or("DSH 桌面 profile 没有 provider 列表")?;
    let model_count: usize = providers
        .as_object()
        .into_iter()
        .flat_map(|items| items.values())
        .filter_map(|provider| provider.get("models").and_then(Value::as_array))
        .map(Vec::len)
        .sum();
    if model_count == 0 {
        return Err("DSH 桌面 profile 的 provider 列表没有模型".into());
    }

    let mut overlay = vec![json!({"id": PLUGIN_ID, "config": {"providers": providers}})];
    if let Some(default_block) = plugin_block(
        &source,
        "@deepseek-ai/dsh-agent-default-model",
        "agent-default-model",
    ) {
        if let Ok(entries) = serde_yaml::from_str::<Vec<Value>>(&default_block) {
            if let Some(entry) = entries.first() {
                overlay.push(entry.clone());
            }
        }
    }
    let overlay_path = overlay_path(engine_store_path);
    let parent = overlay_path
        .parent()
        .ok_or("无法确定 DSH 模型 overlay 目录")?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("无法创建 DSH 模型缓存目录 {}：{error}", parent.display()))?;
    let temporary_path = overlay_path.with_extension("json.tmp");
    fs::write(
        &temporary_path,
        serde_json::to_vec_pretty(&overlay).map_err(|error| error.to_string())?,
    )
    .map_err(|error| format!("无法写入 DSH 模型 overlay：{error}"))?;
    if overlay_path.exists() {
        fs::remove_file(&overlay_path)
            .map_err(|error| format!("无法替换旧 DSH 模型 overlay：{error}"))?;
    }
    fs::rename(&temporary_path, &overlay_path)
        .map_err(|error| format!("无法启用 DSH 模型 overlay：{error}"))?;
    Ok(Some(overlay_path))
}

/// 过滤 DSH ACP 仍然返回的内置/旧账号模型，只保留桌面 profile 中存在的 provider 与模型 ID。
pub fn filter_options(options: &mut [Value]) {
    for option in options
        .iter_mut()
        .filter(|option| option["category"] == "model")
    {
        filter_legacy_official_flash(option);
    }
    let Some(home) = dsh_home() else { return };
    let path = home
        .join("profiles")
        .join("desktop")
        .join("cordis.patch.yml");
    let Ok(source) = fs::read_to_string(path) else {
        return;
    };
    let Some(block) = plugin_block(&source, PLUGIN_NAME, PLUGIN_ID) else {
        return;
    };
    let Ok(entries) = serde_yaml::from_str::<Vec<Value>>(&block) else {
        return;
    };
    let Some(providers) = entries
        .first()
        .and_then(|entry| entry.get("config"))
        .and_then(|config| config.get("providers"))
    else {
        return;
    };
    let Some(providers) = providers.as_object() else {
        return;
    };
    let mut models: std::collections::HashMap<String, std::collections::HashSet<String>> =
        providers
            .iter()
            .map(|(provider_id, provider)| {
                let ids = provider
                    .get("models")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .filter_map(|model| model.get("id").and_then(Value::as_str).map(str::to_string))
                    .collect();
                (provider_id.clone(), ids)
            })
            .collect();
    let configured_providers: std::collections::HashSet<_> = models.keys().cloned().collect();
    for option in options {
        if option.get("category").and_then(Value::as_str) == Some("model") {
            if let Some(choices) = option.get("options").and_then(Value::as_array) {
                include_official_choices(choices, &configured_providers, &mut models);
            }
            if let Some(choices) = option.get_mut("options").and_then(Value::as_array_mut) {
                filter_choice_groups(choices, &models);
            }
            if let Some(current) = option.get("currentValue").and_then(Value::as_str) {
                if !model_value_allowed(current, &models) {
                    let choices = option.get("options").and_then(Value::as_array);
                    let fallback = default_model(&source)
                        .filter(|default| {
                            choices.is_some_and(|items| choice_exists(items, default))
                        })
                        .or_else(|| choices.and_then(|items| first_choice_value(items)));
                    if let (Some(default), Some(current)) =
                        (fallback, option.get_mut("currentValue"))
                    {
                        *current = Value::String(default);
                    }
                }
            }
        }
    }
}

fn legacy_official_flash(value: &str) -> bool {
    model_value_parts(value).is_some_and(|(provider, model)| {
        matches!(provider.as_str(), "deepseek-official" | "deepseek-account")
            && model == "deepseek-v4-flash"
    })
}

fn filter_legacy_official_flash(option: &mut Value) {
    fn retain_choices(choices: &mut Vec<Value>) {
        choices.retain_mut(|choice| {
            if let Some(children) = choice.get_mut("options").and_then(Value::as_array_mut) {
                retain_choices(children);
                return !children.is_empty();
            }
            !choice["value"].as_str().is_some_and(legacy_official_flash)
        });
    }

    let Some(choices) = option.get_mut("options").and_then(Value::as_array_mut) else {
        return;
    };
    retain_choices(choices);
    if let Some(current) = option["currentValue"]
        .as_str()
        .filter(|value| legacy_official_flash(value))
    {
        let (provider, _) = model_value_parts(current).expect("legacy model id has a provider");
        let canonical = json!([provider, "deepseek-flash"]).to_string();
        let choices = option["options"].as_array().expect("model choices");
        let replacement = if choice_exists(choices, &canonical) {
            canonical
        } else {
            first_choice_value(choices).unwrap_or_default()
        };
        option["currentValue"] = Value::String(replacement);
    }
}

fn filter_choice_groups(
    choices: &mut Vec<Value>,
    models: &std::collections::HashMap<String, std::collections::HashSet<String>>,
) {
    choices.retain_mut(|choice| {
        if choice.get("options").is_some() {
            let provider = choice
                .get("group")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let Some(allowed) = models.get(provider.as_str()) else {
                return false;
            };
            let Some(children) = choice.get_mut("options").and_then(Value::as_array_mut) else {
                return false;
            };
            children.retain(|item| {
                item.get("value")
                    .and_then(Value::as_str)
                    .is_some_and(|value| {
                        model_value_allowed_for_provider(value, &provider, allowed)
                    })
            });
            !children.is_empty()
        } else {
            let provider = choice
                .get("groupId")
                .or_else(|| choice.get("group"))
                .and_then(Value::as_str);
            let Some(provider) = provider else {
                return false;
            };
            let label = choice
                .get("group")
                .and_then(Value::as_str)
                .or_else(|| choice.get("name").and_then(Value::as_str))
                .unwrap_or_default();
            if !models.contains_key(provider) && !is_official_account_group(label) {
                return false;
            }
            models.get(provider).is_some_and(|allowed| {
                choice
                    .get("value")
                    .and_then(Value::as_str)
                    .is_some_and(|value| model_value_allowed_for_provider(value, provider, allowed))
            })
        }
    });
}

fn include_official_choices(
    choices: &[Value],
    configured_providers: &std::collections::HashSet<String>,
    models: &mut std::collections::HashMap<String, std::collections::HashSet<String>>,
) {
    for choice in choices {
        if let Some(children) = choice.get("options").and_then(Value::as_array) {
            let label = choice
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let Some(provider_id) = choice.get("group").and_then(Value::as_str) else {
                continue;
            };
            if !is_official_account_group(label) || configured_providers.contains(provider_id) {
                continue;
            }
            let ids = children
                .iter()
                .filter_map(|item| item.get("value").and_then(Value::as_str))
                .filter_map(model_value_parts)
                .filter_map(|(provider, model)| (provider == provider_id).then_some(model))
                .collect();
            models.insert(provider_id.to_string(), ids);
        } else {
            let label = choice
                .get("group")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let Some(provider_id) = choice.get("groupId").and_then(Value::as_str) else {
                continue;
            };
            if !is_official_account_group(label) || configured_providers.contains(provider_id) {
                continue;
            }
            let Some((provider, model)) = choice
                .get("value")
                .and_then(Value::as_str)
                .and_then(model_value_parts)
            else {
                continue;
            };
            if provider == provider_id {
                models
                    .entry(provider_id.to_string())
                    .or_default()
                    .insert(model);
            }
        }
    }
}

fn choice_exists(choices: &[Value], value: &str) -> bool {
    choices.iter().any(|choice| {
        choice.get("value").and_then(Value::as_str) == Some(value)
            || choice
                .get("options")
                .and_then(Value::as_array)
                .is_some_and(|items| choice_exists(items, value))
    })
}

fn first_choice_value(choices: &[Value]) -> Option<String> {
    choices.iter().find_map(|choice| {
        choice
            .get("value")
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| {
                choice
                    .get("options")
                    .and_then(Value::as_array)
                    .and_then(|items| first_choice_value(items))
            })
    })
}

fn model_value_allowed(
    value: &str,
    models: &std::collections::HashMap<String, std::collections::HashSet<String>>,
) -> bool {
    model_value_parts(value).is_some_and(|(provider, model)| {
        models
            .get(&provider)
            .is_some_and(|allowed| allowed.contains(&model))
    })
}

fn model_value_allowed_for_provider(
    value: &str,
    provider: &str,
    allowed: &std::collections::HashSet<String>,
) -> bool {
    model_value_parts(value).is_some_and(|(candidate_provider, model)| {
        candidate_provider == provider && allowed.contains(&model)
    })
}

fn model_value_parts(value: &str) -> Option<(String, String)> {
    let parts = serde_json::from_str::<Vec<String>>(value).ok()?;
    (parts.len() == 2).then(|| (parts[0].clone(), parts[1].clone()))
}

fn is_official_account_group(label: &str) -> bool {
    matches!(
        label.trim().to_ascii_lowercase().as_str(),
        "deepseek" | "deepseek account"
    )
}

fn default_model(source: &str) -> Option<String> {
    let block = plugin_block(
        source,
        "@deepseek-ai/dsh-agent-default-model",
        "agent-default-model",
    )?;
    let entries = serde_yaml::from_str::<Vec<Value>>(&block).ok()?;
    let config = entries.first()?.get("config")?;
    Some(
        serde_json::to_string(&vec![
            config.get("provider")?.as_str()?.to_string(),
            config.get("model")?.as_str()?.to_string(),
        ])
        .ok()?,
    )
}

pub fn overlay_path(engine_store_path: &Path) -> PathBuf {
    engine_store_path
        .parent()
        .and_then(Path::parent)
        .unwrap_or_else(|| Path::new("."))
        .join("run")
        .join("probes")
        .join(OVERLAY_NAME)
}

pub fn apply_overlay_arg(args: &mut Vec<String>, overlay: Option<&Path>, known_path: &Path) {
    let mut cleaned = Vec::with_capacity(args.len() + 2);
    let mut index = 0;
    while index < args.len() {
        if args[index] == "--patch"
            && args
                .get(index + 1)
                .is_some_and(|path| Path::new(path) == known_path)
        {
            index += 2;
            continue;
        }
        cleaned.push(args[index].clone());
        index += 1;
    }
    if let Some(overlay) = overlay {
        cleaned.push("--patch".into());
        cleaned.push(overlay.to_string_lossy().into_owned());
    }
    *args = cleaned;
}

fn dsh_home() -> Option<PathBuf> {
    std::env::var_os("DSH_HOME")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join(".dsh")))
}

fn plugin_block(source: &str, plugin_name: &str, plugin_id: &str) -> Option<String> {
    let lines: Vec<&str> = source.lines().collect();
    let start = lines.iter().position(|line| {
        line.starts_with("- name:") && line.contains(plugin_name)
            || line.trim() == format!("- id: {plugin_id}")
    })?;
    let end = lines
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, line)| line.starts_with("- id:") || line.starts_with("- name:"))
        .map_or(lines.len(), |(index, _)| index);
    Some(lines[start..end].join("\n"))
}

#[cfg(test)]
mod tests {
    use super::{apply_overlay_arg, filter_options, plugin_block};
    use serde_json::{json, Value};
    use std::path::Path;

    #[test]
    fn removes_the_legacy_official_flash_alias_without_touching_custom_providers() {
        let mut option = json!({
            "currentValue": "[\"deepseek-official\",\"deepseek-v4-flash\"]",
            "options": [
                {"group": "deepseek-official", "options": [
                    {"value": "[\"deepseek-official\",\"deepseek-v4-flash\"]"},
                    {"value": "[\"deepseek-official\",\"deepseek-flash\"]"},
                    {"value": "[\"deepseek-official\",\"deepseek-v4-pro\"]"}
                ]},
                {"value": "[\"deepseek-account\",\"deepseek-v4-flash\"]"},
                {"value": "[\"custom\",\"deepseek-v4-flash\"]"}
            ]
        });
        super::filter_legacy_official_flash(&mut option);
        assert_eq!(
            option["currentValue"],
            "[\"deepseek-official\",\"deepseek-flash\"]"
        );
        assert_eq!(option["options"][0]["options"].as_array().unwrap().len(), 2);
        assert_eq!(
            option["options"][1]["value"],
            "[\"custom\",\"deepseek-v4-flash\"]"
        );
        assert_eq!(option["options"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn extracts_only_the_provider_plugin_without_parsing_later_js_tags() {
        let source = "- name: '@deepseek-ai/dsh-llm-pi-ai'\n  config:\n    providers:\n      local:\n        models:\n          - id: current-model\n            name: Current\n- name: dsh-other\n  config: !!js process.env.VALUE\n";
        let block = plugin_block(source, "@deepseek-ai/dsh-llm-pi-ai", "llm-pi-ai").unwrap();
        assert!(block.contains("current-model"));
        assert!(!block.contains("!!js"));
    }

    #[test]
    fn filters_dsh_models_to_configured_provider_and_model_ids() {
        let original = std::env::var_os("DSH_HOME");
        let root = std::env::temp_dir().join(format!("fl-dsh-model-filter-{}", std::process::id()));
        let profile = root.join("profiles/desktop/cordis.patch.yml");
        std::fs::create_dir_all(profile.parent().unwrap()).unwrap();
        std::fs::write(&profile, "- name: '@deepseek-ai/dsh-llm-pi-ai'\n  config:\n    providers:\n      agent2:\n        models:\n          - id: current-model\n            name: Current\n").unwrap();
        std::env::set_var("DSH_HOME", &root);
        let mut options = serde_json::from_value::<Vec<Value>>(json!([{"id":"model","category":"model","currentValue":"[\"old\",\"old-model\"]","options":[{"group":"old","name":"Old","options":[{"value":"[\"old\",\"old-model\"]","name":"Old"}]},{"group":"agent2","name":"Agent2","options":[{"value":"[\"agent2\",\"current-model\"]","name":"Current"},{"value":"[\"agent2\",\"deepseek-v4.1-flash-1017\"]","name":"Stale"}]},{"group":"deepseek-official","name":"DeepSeek Account","options":[{"value":"[\"deepseek-official\",\"DeepSeek-V4-Pro\"]","name":"DeepSeek-V4-Pro"}]}]}])).unwrap();
        filter_options(&mut options);
        let values = options[0]["options"][0]["options"].as_array().unwrap();
        assert_eq!(values.len(), 1);
        assert_eq!(values[0]["name"], "Current");
        assert_eq!(options[0]["options"].as_array().unwrap().len(), 2);
        assert_eq!(options[0]["options"][1]["name"], "DeepSeek Account");
        assert_eq!(options[0]["currentValue"], "[\"agent2\",\"current-model\"]");
        let mut saved_options = serde_json::from_value::<Vec<Value>>(json!([{"category":"model","currentValue":"[\"agent2\",\"deepseek-v4.1-flash-1017\"]","options":[{"group":"Agent2Api","groupId":"agent2","value":"[\"agent2\",\"current-model\"]","name":"Current"},{"group":"Agent2Api","groupId":"agent2","value":"[\"agent2\",\"deepseek-v4.1-flash-1017\"]","name":"Stale"},{"group":"DeepSeek Account","groupId":"deepseek-official","value":"[\"deepseek-official\",\"DeepSeek-V4-Pro\"]","name":"DeepSeek-V4-Pro"}]}])).unwrap();
        let choices = saved_options[0]["options"].as_array_mut().unwrap();
        choices.insert(
            2,
            json!({
                "group": "DeepSeek Account",
                "groupId": "deepseek-official",
                "value": "[\"deepseek-official\",\"deepseek-flash\"]",
                "name": "DeepSeek-V4.1-Flash"
            }),
        );
        filter_options(&mut saved_options);
        let choices = saved_options[0]["options"].as_array().unwrap();
        assert_eq!(choices.len(), 3);
        assert_eq!(choices[2]["name"], "DeepSeek-V4-Pro");
        assert_eq!(
            saved_options[0]["currentValue"],
            "[\"agent2\",\"current-model\"]"
        );
        match original {
            Some(value) => std::env::set_var("DSH_HOME", value),
            None => std::env::remove_var("DSH_HOME"),
        }
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn replaces_only_firstlight_model_overlay_argument() {
        let path = Path::new("C:/Users/test/.fl/dev/run/probes/dsh-desktop-models.json");
        let mut args = vec![
            "--profile".into(),
            "acp".into(),
            "--patch".into(),
            path.display().to_string(),
        ];
        apply_overlay_arg(&mut args, None, path);
        assert_eq!(args, vec!["--profile", "acp"]);
        apply_overlay_arg(&mut args, Some(path), path);
        assert_eq!(
            args,
            vec![
                "--profile".to_string(),
                "acp".to_string(),
                "--patch".to_string(),
                path.display().to_string(),
            ]
        );
    }
}
