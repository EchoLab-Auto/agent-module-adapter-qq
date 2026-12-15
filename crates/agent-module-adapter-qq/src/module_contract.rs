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
    /// 方法 → 能力位名（如 `{"set_gate_mode": "gating"}`）：宿主按它门控，
    /// 不认识具体方法名。未声明的方法不受能力位门控。
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub method_capabilities: std::collections::BTreeMap<String, String>,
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
    /// 跨实例共享写入的方法名（宿主在写成功后对同平台其它实例对齐一次）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shared_write_methods: Vec<String>,
    /// 工具参数里承载本机文件路径的键（出站闸门按它查敏感目录）。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outbound_file_keys: Vec<String>,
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

/// 面板 UI 扩展的宿主自定义贡献分类（宿主 `echo_defs::panel_ui::PANEL_UI_CONTRIBUTION_KIND` 的镜像）。
///
/// 进程外模块拿不到宿主 `Ctx` 里的 `PanelUiRegistrar`，只能经框架的
/// `Contribution::Custom` 上报；宿主在 `panel_ui::register_external_contributions`
/// 里认领 `custom_kind == "panel_ui"` 的贡献（其余分类原样忽略）。
pub const PANEL_UI_KIND: &str = "panel_ui";

/// 本模块面板 UI 扩展的固定 id（`Contribution::Custom.name`）。
///
/// 与 `panel-extensions/<id>/index.js` 的 `<id>` 同值（= 包 id `echo-agent.instance.qq`）。
/// **多实例共用同一个 id / bundle**：UI 是按平台一份的通用界面（数据源仍是
/// 实例描述符 `ui`），不是每实例一份——同 id 的重复贡献由宿主去重 / 同名覆盖。
pub const PANEL_UI_EXTENSION_ID: &str = "echo-agent.instance.qq";

/// 面板 UI bundle 的**站点相对路径**（`panel-extensions/<扩展 id>/index.js`）。
///
/// 固定路径、不带 hash：面板按它 `import()`，名字一变已构建的扩展立刻失联。
pub const PANEL_UI_BUNDLE: &str = "panel-extensions/echo-agent.instance.qq/index.js";

/// 面板 UI SDK 契约版本（宿主 `echo_defs::panel_ui::PANEL_UI_SDK_VERSION` 的镜像）。
///
/// 面板加载前逐字比对，不符即拒绝——没有「尽量兼容」。
pub const PANEL_UI_SDK_VERSION: &str = "1";

/// 面板 UI 贡献的展示名（面板设置页 / 诊断页「已加载的 UI 模块」列表用）。
pub const PANEL_UI_DISPLAY_NAME: &str = "QQ 实例";

/// 本模块的面板 UI 贡献（宿主 `panel_ui` 契约的线上形状）。
///
/// ```json
/// { "custom_kind": "panel_ui",
///   "name": "echo-agent.instance.qq",
///   "payload": { "name": "QQ 实例",
///                "bundle": "panel-extensions/echo-agent.instance.qq/index.js",
///                "sdk_version": "1" } }
/// ```
///
/// - `Custom.name` 承载**扩展 id**——宿主 `PanelUiContribution::from_payload(&name, &payload)`
///   就是这么读的（id 不在 payload 里重复一份）；
/// - `payload` 的键与 `echo_defs::panel_ui::PanelUiContribution::to_payload` 一致：
///   `name` / `bundle` / `sdk_version`。
///
/// 宿主按 `panel_ui.rs::validate` 校验：id 非空、不含空白与 `/`、≤128 字节；
/// bundle 非空、站点相对（不含 `://`、不以 `/` 开头、不含 `..`）；sdk_version 非空。
/// 写错任一项 → 宿主只记一条 warn，面板上这个入口静默消失——所以这组常量由
/// 测试逐条对照宿主规则锁住（见 `module.rs` tests）。
pub fn panel_ui_contribution() -> Contribution {
    Contribution::Custom {
        kind: PANEL_UI_KIND.to_string(),
        name: PANEL_UI_EXTENSION_ID.to_string(),
        payload: serde_json::json!({
            "name": PANEL_UI_DISPLAY_NAME,
            "bundle": PANEL_UI_BUNDLE,
            "sdk_version": PANEL_UI_SDK_VERSION,
        }),
    }
}
