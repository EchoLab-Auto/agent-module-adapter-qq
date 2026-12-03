# agent-module-adapter-qq

QQ / OneBot v11 适配器——独立进程的适配器模块（stdio 协议）。
宿主侧的实例模块契约见 EchoAgentCore 的
[模块开发指南 · 实例模块](https://github.com/EchoLab-Auto/EchoAgentCore/blob/main/document/modules/module-authoring.md)；
本模块的机制文档（五层门控 / 多实例 / 容器生命周期 / 文件收发）见 [document/qq-gating.md](document/qq-gating.md)。

## 布局

| 路径 | 内容 |
|---|---|
| `crates/agent-module-adapter-qq` | 适配器主体：反向 WS 接入、NapCat 容器管理、门控 / 过滤、事件转换、模块入口 |
| `crates/echo-core` | OneBot v11 协议类型（事件 / 消息段 / action） |
| `crates/echo-server` | 反向 WebSocket 服务端与 handler 分发 |
| `document/qq-gating.md` | 模块机制文档：门控管道 / 运行时可变性 / 多实例 / 容器生命周期 / 文件与语音 |
| `napcat/` | 手工部署参考：`setup.sh`（OB11Config 接口配反向 WS）、`napcat.json`、`docker-compose.yml`（**非**运行时依赖——实例 compose 由模块渲染） |
| `tools/napcat_qr_web.py` | 手动扫码登录辅助：把容器内登录二维码转成网页（无 Core 参与） |

模块内部模块（`crates/agent-module-adapter-qq/src/`）：`types.rs`（领域词汇：入站消息 / 出站目标 / 事件 / 状态）、`filter.rs` + `config_store.rs`（门控过滤管道与 TOML 持久化）、`media.rs`（宿主媒体登记通道抽象）、`module.rs`（`ModuleHandler` 实现）。全部为模块自有代码，不再依赖任何 echo-* 中间 crate。

## 模块形态

二进制 `agent-module-adapter-qq` 经 stdio 承载协议帧（4 字节 LE 长度前缀 + JSON）。
宿主下发配置（`Hello.config`）：

```jsonc
{
  "name": "qq",                  // 实例名（= Invoke 前缀；缺省 "qq"）
  "persona": "default",          // 归属人格（可选）
  "state_file": "/path/qq.toml", // 运行期状态持久化文件（可选；门控 / 名单 / owner，
                                 //  重启时覆盖宿主基线——崩溃不回退）
  "config": { /* QqAdapterConfig：端口 / NapCat / 过滤…… */ }
}
```

从 echo-fabric-arch v0.14 起，模块实现通用 `ModuleHandler`，以
`Contribution::Custom { kind: "echo-agent.instance", name, payload }`
注册实例；DTO 位于 `module_contract.rs`，不再使用框架已删除的 `InstanceModule`
与 `InstanceHandler`。

op 路由（`Invoke("qq:<op>")`）：

| op | 载荷 | 返回 |
|---|---|---|
| `start` / `stop` | `{}` | `{}` |
| `status` | `{}` | `{state, self_id?, started_at?}` |
| `send_text` | `{target, content}` | `{message_id?, success, error?}` |
| `send_media` | `{target, kind: "image"\|"file", source: {url\|path\|data_uri}, file_name?}` | `{message_id?, success, error?}` |
| `get_groups` / `get_friends` | `{}` | `{groups\|friends: [{id, name}]}` |
| `custom` | `{method, payload}` | 平台动作透传（门控 / 名单 / owner / 登录二维码 / `instance_info`…） |

入站消息与连接态经宿主服务 `core_api` 回呼（`submit_input` /
`report_state`；反压 `backpressure` 自动小步重试）。
入站图片下载后经 `core_api.store_media` 登记到宿主媒体库（写临时文件传
path，字节不过协议帧），链路上只留 `/media/<id>` 引用。

## 迁出与收编状态

代码迁出（2026-10，P1.7a–P1.9）已完成：**本仓的 `crates/echo-core` /
`crates/echo-server` / `crates/agent-module-adapter-qq` 是唯一代码源**
（宿主工作区已删除同名 crate），技能 `qq-transport` / `qq-management` 随模块
`include_str!` 内联贡献。

2026-12 收编 Core 仓残留的 QQ 专属资产（「Core 只留平台中立的机制」）：

| 资产 | 原位置 | 现位置 |
|---|---|---|
| 门控机制文档 | EchoAgentCore `document/modules/qq-gating.md` | `document/qq-gating.md` |
| NapCat 手工编排 | EchoAgentCore 根 `docker-compose.yml` | `napcat/docker-compose.yml` |
| NapCat 反向 WS 配置脚本 | EchoAgentCore `napcat/setup.sh` + `napcat.json` | `napcat/` |
| 扫码登录辅助网页 | EchoAgentCore `tools/napcat_qr_web.py` | `tools/napcat_qr_web.py` |

Core 从此不再持有任何 QQ/NapCat 专名、专属文档或专属脚本——它只知道
`[instances.<平台名>]` 这套中性装配协议。

## 构建 / 测试

```bash
cargo test --workspace
ECHO_LOG=debug ./target/debug/agent-module-adapter-qq   # 手动调试（日志走 stderr）
```

`echo-module-sdk` 来自独立框架仓 [echo-fabric-arch](https://github.com/EchoLab-Auto/echo-fabric-arch)，
按 tag 钉住（当前 `tag = "v0.19.4"`，**必须与 EchoAgentCore 根 `Cargo.toml`
的 echo-fabric-arch 系列一致**），`Cargo.lock` 进一步钉死 rev。升级 SDK 只需改这一行 tag。
`sdk` 已 re-export `echo_module_api`，本仓不需要单独声明协议 crate。

## 部署

```bash
scripts/deploy.sh              # 一键：构建 → 安装 → 重启 Core → 健康检查（等待 QQ 重连）
scripts/deploy.sh --check      # 只读健康检查（安装 / Core / 模块进程 / QQ 连接）
scripts/deploy.sh --rollback   # 回滚到上一版本（<target>.rollback）并重启
scripts/deploy.sh --help       # 全部选项
```

`scripts/deploy.sh` 与 Core 自更新脚本（`~/.local/libexec/echo-agent-core/update.sh`）
语义对齐：同目录临时文件 + 原子替换（可安全替换运行中的二进制）、替换前保留
`<target>.rollback` 备份、与 Core 自更新共用 `update.lock`、重启后等待 NapCat
自动重连（40s 窗口，超时才 `docker restart` 兜底）。安装路径缺省读
`core.toml` 的 `[adapters.qq.module] command`，兜底约定目录
`~/.local/libexec/echo-agent-core/modules/agent-module-adapter-qq/agent-module-adapter-qq`。

> 注意：若在 Core 服务的 cgroup 内运行（例如经 Agent 工具调用），`restart` 会
> 连带终止脚本本身（验证与自动回滚不会执行）——请在独立终端运行，或用
> `systemd-run --user --scope` 脱出 cgroup。
