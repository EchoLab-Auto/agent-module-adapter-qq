//! QQ 模块与 EchoAgent 宿主之间的领域 DTO。
//!
//! `echo-fabric-arch` v0.14 起只提供 `Contribution::Custom`；这里显式定义
//! 分类名与载荷，模块与宿主按同一 JSON 形状交换，不再借用框架的领域类型。

use echo_module_sdk::Contribution;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 聊天平台实例的宿主自定义贡献分类。
pub const INSTANCE_KIND: &str = "echo-agent.instance";
/// 能力（工具 / 技能）的宿主自定义贡献分类。
///
/// 2026-12 起宿主只认这一个分类：一个贡献装该模块的**全部**能力（载荷是
/// `{"capabilities": [ {"capability": "tool"|"skill", …}, … ]}`）。此前的
/// `echo-agent.tool` / `echo-agent.skill` 两条旧分类已被宿主删除——仍发旧分类
/// 的模块不会报错，它的能力会被忽略（宿主只记一条 warn 点名模块）。
///
/// 本仓**不依赖** `echo-defs`（见 workspace README：只依赖模块 SDK），所以
/// 分类名与载荷形状在这里按线上契约手写一份；宿主侧由
/// `echo_defs::capability` 与 `decls_from_custom` 校验。
pub const CAPABILITY_KIND: &str = "echo-agent.capability";

fn default_category() -> String {
    "module".to_string()
}

/// 平台工具的线上声明。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolContribution {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub parameters: Value,
    #[serde(default = "default_category")]
    pub category: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_hint_secs: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package: Option<String>,
    #[serde(default)]
    pub visible_reply: bool,
}

/// 模块实例能力位；宿主未声明即拒绝调用。
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceCapabilities {
    #[serde(default)]
    pub send_text: bool,
    #[serde(default)]
    pub send_media: bool,
    #[serde(default)]
    pub groups: bool,
    #[serde(default)]
    pub friends: bool,
    #[serde(default)]
    pub gating: bool,
    #[serde(default)]
    pub login: bool,
}

/// 模块实例的自定义贡献载荷。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InstanceContribution {
    pub name: String,
    pub platform: String,
    pub display_name: String,
    #[serde(default)]
    pub capabilities: InstanceCapabilities,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub config_schema: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session_labels: Option<Value>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ToolContribution>,
}

impl InstanceContribution {
    /// 编码为框架通用贡献；实例 op 继续使用 `name:<op>`。
    pub fn into_custom(self) -> Contribution {
        Contribution::Custom {
            kind: INSTANCE_KIND.to_string(),
            name: self.name.clone(),
            payload: serde_json::to_value(self).expect("instance contribution is serializable"),
        }
    }
}

/// 模块贡献的技能（SKILL.md 形态）。
///
/// 正文来自 `include_str!`——技能内容随模块二进制走，宿主不需要能读到本机
/// 文件路径（联邦/容器部署下读不到）。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SkillContribution {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub keywords: Vec<String>,
    #[serde(default)]
    pub always: bool,
    #[serde(default)]
    pub system: bool,
    #[serde(default)]
    pub category: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 所属包 id：包级门控按它聚合工具与技能。
    pub package: Option<String>,
    /// SKILL.md 全文（含 frontmatter）。
    pub body: String,
}

impl SkillContribution {
    /// 编码为框架通用贡献；`name` 与载荷同名（宿主按它做键，不一致会被拒）。
    ///
    /// 载荷包一层 `{"capabilities": [...]}`：协议的判别键叫 `capability`，
    /// 与宿主 `CapabilityDecl` 的 serde 形状一致。手写而不是复用定义层类型，
    /// 理由见 [`CAPABILITY_KIND`] 的说明。
    pub fn into_custom(self) -> Contribution {
        let mut entry = serde_json::to_value(&self).expect("skill contribution is serializable");
        if let Some(object) = entry.as_object_mut() {
            object.insert(
                "capability".to_string(),
                serde_json::Value::String("skill".to_string()),
            );
        }
        Contribution::Custom {
            kind: CAPABILITY_KIND.to_string(),
            name: self.name.clone(),
            payload: serde_json::json!({ "capabilities": [entry] }),
        }
    }
}
