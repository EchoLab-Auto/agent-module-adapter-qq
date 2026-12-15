# QQ 面板扩展

模块通过 `panel_ui` 贡献 `echo-agent.instance.qq`，所有实例共用同一份扩展。界面需要支持 `activeTeam` 和 `InstanceUiRenderer` 的 Panel SDK；先升级 Panel，再发布扩展和适配器。登录、消息门控和管理员表单来自本仓 `src/ui.rs` 的描述符。

在 `panel-ui` 中执行 `npm ci && npm run build`。可用 `python3 smoke.py /path/to/EchoAgentPanel/web/dist` 验证真实构建产物（需要安装 Playwright 和 Chromium；测试使用模拟账号，不访问服务）。

按工作区模块相同的方式部署：在 Panel 机器的 `~/.config/echo-agent-panel/extensions.list` 添加 `echo-agent.instance.qq=/绝对路径/agent-module-adapter-qq`，运行 Panel 仓库的 `bash scripts/deploy-extensions.sh`，再用 `--check` 核对。静态目录应包含 `panel-extensions/echo-agent.instance.qq/index.js`。仅部署前端不会注册入口，还需安装本版适配器并让 Core 重新加载模块。未加载成功时保留旧的通用管理面板。

容器用户：基础镜像不再自带 QQ。用 `scripts/install.sh` 将可执行文件安装到 Core 派生镜像，在 Panel 的扩展目录部署上述 bundle。按需合并 `napcat/core.compose.toml`，在 `docker compose` 中用 `-f docker-compose.yml -f /path/to/napcat/compose.override.yml` 加入协议端；旧部署保留原有配置和数据卷，不要重新初始化。默认不挂载 Docker socket，容器内文件复制等功能需另行配置。
