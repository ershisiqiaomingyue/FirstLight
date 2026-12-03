//! 会话里能调的东西（模型、思考强度）—— 把 ACP 的 `configOptions` 摊成 UI 能吃的形状。
//!
//! 各家给这一组选项起名不统一：dsh 用 `model` + `reasoning_effort`
//! （`category` 分别是 `model` / `thought_level`），别的引擎可能把思考强度叫
//! `effort`、或塞进 `mode`。所以这里按 **category** 分类，而不是按 id 认死名字；
//! id 只在回写时原样带回（ACP 要求用 agent 给的那个 id 和 value）。

use serde::Serialize;
use serde_json::Value;

/// 思考强度的展示顺序。值一律小写比较，认不出的一律排在最后。
const EFFORT_RANK: [&str; 8] = ["none", "off", "minimal", "low", "medium", "high", "xhigh", "max"];

/// 选项归类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum OptionKind {
    Model,
    /// 思考强度 / 推理预算（ACP 的 `thought_level`）。
    Effort,
    /// 交互模式（只读、计划、自动执行这类）。
    Mode,
    Other,
}

impl OptionKind {
    fn from_category(category: &str) -> Self {
        match category {
            "model" => OptionKind::Model,
            "thought_level" => OptionKind::Effort,
            "mode" => OptionKind::Mode,
            _ => OptionKind::Other,
        }
    }
}

/// 下拉里的一项。`group` 是引擎给的分组名（dsh 的模型按供应商分组）。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OptionChoice {
    pub value: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// 一个可调的选项。
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionOption {
    pub id: String,
    pub name: String,
    pub kind: OptionKind,
    pub current: String,
    pub choices: Vec<OptionChoice>,
}

/// 会话的控制面。
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionControls {
    pub model: Option<SessionOption>,
    pub effort: Option<SessionOption>,
    pub mode: Option<SessionOption>,
    /// 归不到上面三类的原样留着，免得以后引擎加选项就丢。
    pub other: Vec<SessionOption>,
}

impl SessionControls {
    pub fn is_empty(&self) -> bool {
        self.model.is_none() && self.effort.is_none() && self.mode.is_none() && self.other.is_empty()
    }
}

/// 把 `session/new`（或后续 `config_options` 通知）里的选项摊开。
pub fn controls_from_options(options: &[Value]) -> SessionControls {
    let mut controls = SessionControls::default();
    for option in options {
        let Some(parsed) = parse_option(option) else {
            continue;
        };
        match parsed.kind {
            OptionKind::Model => controls.model = Some(parsed),
            OptionKind::Effort => controls.effort = Some(parsed),
            OptionKind::Mode => controls.mode = Some(parsed),
            OptionKind::Other => controls.other.push(parsed),
        }
    }
    controls
}

fn parse_option(option: &Value) -> Option<SessionOption> {
    let id = option.get("id")?.as_str()?.to_string();
    let name = option
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(&id)
        .to_string();
    let category = option
        .get("category")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let kind = OptionKind::from_category(category);
    let current = option
        .get("currentValue")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let mut choices = Vec::new();
    collect_choices(option.get("options"), None, None, &mut choices);
    if kind == OptionKind::Effort {
        choices.sort_by_key(|choice| effort_rank(&choice.value));
    }
    Some(SessionOption {
        id,
        name,
        kind,
        current,
        choices,
    })
}

/// `options` 可能是扁平的，也可能是 `{group,name,options:[…]}` 一层分组（dsh 就是）。
/// 分组标识优先保留 provider id；`name` 只是展示名，不能代替真实 provider。
fn collect_choices(
    options: Option<&Value>,
    group_id: Option<&str>,
    group_label: Option<&str>,
    out: &mut Vec<OptionChoice>,
) {
    let Some(items) = options.and_then(Value::as_array) else {
        return;
    };
    for item in items {
        if let Some(nested) = item.get("options").and_then(Value::as_array) {
            let provider_id = item
                .get("group")
                .and_then(Value::as_str)
                .or(group_id);
            let label = item
                .get("name")
                .and_then(Value::as_str)
                .or(group_label);
            collect_choices(Some(&Value::Array(nested.clone())), provider_id, label, out);
            continue;
        }
        let Some(value) = item.get("value").and_then(Value::as_str) else {
            continue;
        };
        out.push(OptionChoice {
            value: value.to_string(),
            label: item
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or(value)
                .to_string(),
            group: group_label.map(str::to_string),
            group_id: group_id.map(str::to_string),
            description: item
                .get("description")
                .and_then(Value::as_str)
                .map(str::to_string),
        });
    }
}

/// 强度排序位次。`off` 与 `none` 同级，认不出的一律垫底。
pub fn effort_rank(value: &str) -> usize {
    let lowered = value.to_ascii_lowercase();
    EFFORT_RANK
        .iter()
        .position(|known| *known == lowered)
        .unwrap_or(EFFORT_RANK.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// dsh 的真实回包（`session/new` 的 configOptions）：模型按供应商分组，
    /// 强度是扁平的四个档。这条用真数据和真 id，改坏了会立刻红。
    #[test]
    fn dsh_session_options_split_into_model_and_effort() {
        let options = json!([
            {
                "id": "model",
                "name": "Model",
                "category": "model",
                "type": "select",
                "currentValue": "[\"deepseek-official\",\"deepseek-v4-flash\"]",
                "options": [
                    {
                        "group": "deepseek-official",
                        "name": "DeepSeek",
                        "options": [
                            {"value": "[\"deepseek-official\",\"deepseek-v4-flash\"]", "name": "deepseek-v4-flash"},
                            {"value": "[\"deepseek-official\",\"deepseek-v4-pro\"]", "name": "DeepSeek-V4-Pro"}
                        ]
                    },
                    {
                        "group": "deepseek-cn",
                        "name": "DeepSeek 中国",
                        "options": [
                            {"value": "[\"deepseek-cn\",\"deepseek-v4-flash\"]", "name": "deepseek-v4-flash"}
                        ]
                    }
                ]
            },
            {
                "id": "reasoning_effort",
                "name": "Reasoning effort",
                "category": "thought_level",
                "type": "select",
                "currentValue": "high",
                "options": [
                    {"value": "max", "name": "Max"},
                    {"value": "off", "name": "Off"},
                    {"value": "high", "name": "High"},
                    {"value": "low", "name": "Low"}
                ]
            }
        ]);
        let controls = controls_from_options(options.as_array().unwrap());

        let model = controls.model.expect("应当认出模型选项");
        assert_eq!(model.id, "model");
        assert_eq!(model.current, "[\"deepseek-official\",\"deepseek-v4-flash\"]");
        assert_eq!(model.choices.len(), 3);
        assert_eq!(model.choices[1].group.as_deref(), Some("DeepSeek"));
        assert_eq!(model.choices[1].group_id.as_deref(), Some("deepseek-official"));
        assert_eq!(model.choices[2].group.as_deref(), Some("DeepSeek 中国"));
        assert_eq!(model.choices[2].group_id.as_deref(), Some("deepseek-cn"));

        let effort = controls.effort.expect("应当认出思考强度选项");
        assert_eq!(effort.id, "reasoning_effort");
        let values: Vec<&str> = effort.choices.iter().map(|c| c.value.as_str()).collect();
        assert_eq!(values, ["off", "low", "high", "max"], "强度要按档位排序");
        assert!(controls.mode.is_none());
    }

    /// 认不出 category 的选项不许丢 —— 引擎将来加东西不能连坐。
    #[test]
    fn unknown_category_is_kept_as_other() {
        let options = json!([
            {"id": "fast_mode", "name": "Fast mode", "category": "speed", "type": "select",
             "currentValue": "on", "options": [{"value": "on", "name": "On"}]}
        ]);
        let controls = controls_from_options(options.as_array().unwrap());
        assert_eq!(controls.other.len(), 1);
        assert_eq!(controls.other[0].id, "fast_mode");
        assert!(!controls.is_empty());
    }
}
