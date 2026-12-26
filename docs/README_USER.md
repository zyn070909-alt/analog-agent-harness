# IC Agent v1.0 · Linux x86_64 快速开始

1. **解压**　在已配置 EDA 工具及许可证的 Linux 主机执行 `tar xzf analog-agent-harness-v1.0.0-linux-x86_64.tar.gz`，然后执行 `cd analog-agent-harness-v1.0.0-linux-x86_64`。
2. **安装**　运行 `./install.sh`，默认安装到 `~/.local/ic-agent`。管理员可用 `./install.sh --system` 安装到 `/opt/ic-agent-v3`，后续以普通用户运行。
3. **配置模型**　设置并导出 `IC_AGENT_BASE_URL` 和 `IC_AGENT_MODEL`。将单行密钥保存到 `~/.config/ic-agent.key`，权限设为 `600`，或导出 `IC_AGENT_API_KEY`。请勿把密钥写入工程。
4. **准备工程并启动**　将 `configs/pdk_template.json` 复制到工程根目录，命名为 `ic_agent_pdk.json`，按本地工艺填写所有占位符和模型段，使用绝对路径，核对 pex_mode（smic55_xrc 或 smic110_xrc）。运行 `~/.local/ic-agent/start.sh`，按回车采用默认端口 8877。
5. **打开工作台**　在同一主机的浏览器访问终端显示的本地地址，使用 `~/.config/ic-agent.web-token` 中的令牌登录。远程使用请通过 SSH 转发端口。注册并打开工程，填写本机 Virtuoso 桥接地址，点击“环境自检”。新建会话，选择起始提示并确认发送，随后在“台账 · Plan”查看结果并导出报告。

旧版 basic_opamp 专用示例使用工艺库相对路径 `../models/spectre/ic-agent-model.scs`。如需运行该示例，请让工艺管理员在本地副本中将此名称链接到授权模型。
