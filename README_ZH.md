# 小绿豆 • Little-Mungbean

> [English](README.md) • 中文 • [官方网站](https://mungbean.cc/zh/) • [文档](https://mungbean.cc/zh/doc.html)  •  [LINUX DO](https://mungbean.cc/zh/Little-Mungbean%E2%80%A2CC-Switch%E2%80%A2Magpie%E2%80%A2Comprehensive-Comparison.html)

小绿豆 • Little Mungbean • 一个免费、开源、简单、轻量的 AI 网关路由管理器，让 Codex、Claude、Antigravity 共享一个可切换、可观测的本地网关，支持多 API 供应商管理、多账号管理、模型注入、本地协议转换、MCP Server 与 Skills 安装与管理、Token 用量统计、账号额度查询等功能...

<!-- ![Little-Mungbean](imgs/Little-Mungbean-zh/png/12345678.png) -->
<!-- [![演示视频](assets/demo-poster-zh.gif)](https://c.networkpe.top/Little-Mungbean.mp4) -->
<!-- https://github.com/user-attachments/assets/d100e23c-f212-4c81-881f-830bf285dd5c -->
![Little-Mungbean](assets/demo-poster-zh.gif)

- **小绿豆**是类似 CC-Switch / Magpie 的产品，纯小白工具，没有复杂概念，菜鸟选手一看秒懂。
- 开发原因就是壮如雄狮的作者以前尝试使用 CC-Switch，映射来映射去，实在头疼。小绿豆采用不同 API 独立管理并将整套模型注入 Agent，在 Agent 里直接切换模型，这点非常方便。
- 小绿豆界面简洁、紧凑、可视化极好，哪个 Agent 连接的哪个 API、登录的哪个账号、Agent 运行状态、请求状态、请求日志、Token 用量统计、账号额度查询、都可在程序主界面一览无余。
- 小绿豆短期不会加入更多 Agent 支持，避免程序变的臃肿复杂，快如雄鹰的作者认为三巨头 Agent 足够了，小绿豆也支持第三方工具快捷接入，右击Agent CLI 卡片可快捷接入 T3-Code 、 Paseo 、 Orca。
- 就这样被坏人打败了吗？[LINUX DO](https://linux.do/) 有一些天生坏种，平庸之恶，谁举报的，本帅就草泥马比，大家一起草泥马比，哈哈哈，天天草泥马比，来这里 [小绿豆 • CC Switch • Magpie • 综合对比](https://mungbean.cc/zh/Little-Mungbean%E2%80%A2CC-Switch%E2%80%A2Magpie%E2%80%A2Comprehensive-Comparison.html) 举报看看呀？
- 傻逼 [LINUX DO](https://linux.do/) 审核员，我也操你妈逼，有没有原则呀？你麻痹那些傻逼坏人是你亲爹呀？举报你就删？我操你妈逼。
- 傻逼 [LINUX DO](https://linux.do/) 全是傻屌，整天在那佬佬佬...佬尼玛逼呀，傻逼 [LINUX DO](https://linux.do/) 全体沙雕(除本帅)亲娘的比，狗操的们，老子超雄体已激活，纷争开始了。

## 主要功能

- **多 Agent 一键安装** • 支持一键安装 Codex CLI、Codex Desktop、Claude Code、Claude Desktop、Antigravity CLI、Antigravity Desktop。
- **多 Agent 实时状态检测** • 自动检测并显示 Agent 安装、运行、连接、登录状态。
- **多 API 供应商管理** • 支持保持多 API 供应商的接口地址和 API Key，支持重命名、拖动排序、快速切换连接。
- **多 API 供应商切换** • 多 Agent 独立接入，Agent 与 API 供应商连接灵活切换，可一个供应商同时连接多个 Agent ，或多个供应商连接多个 Agent 。
- **多 API 供应商用量统计** • 每个 API 供应商独立统计请求数和 Token 用量。
- **多账号管理** • 支持多账号管理，重命名、拖动排序、快速切换并登录 Agent。
- **账号登录切换** • 可在 API 网关路由模式与 Agent 官方账号登录模式切换、或不同账号切换登录。Agent 无需退出账号登录，并自动恢复原始配置。账号登录不授权给小绿豆，小绿豆也不接受账号密码，只记录账号配置目录。
- **网关模型拉取管理** • 每个 API 供应商可独立拉取可用模型列表，并按独立 API 供应商启用/关闭不常用或老旧模型注入 Agents。
- **模型注入** • 不同于 CCswitch 的隐射模型，小绿豆支持每个 API 供应商的模型列表完整注入每个 Agent 的可选模型列表，方便从 Agent 直接选择模型并使用。使用跨族模型可能需要开启协议转换，详情请见下方常见问题。
- **本地协议转换** • 支持 OpenAI、Anthropic、Gemini 等协议转换；同族模型优先直接转发，并支持热开关。详情见下方常见问题。
- **MCP Server 管理与市场** • 本地与市场 MCP Server 管理，支持手动添加、市场安装、编辑、搜索、开关、删除、多目标 Agents 应用、查看 MCP Server 服务网站。
- **Skills 管理与市场** • 本地与市场 Skills 管理，支持手动添加、市场安装、导入 目录/ZIP、编辑、搜索、开关、删除、多目标 Agents 应用、查看 Skill 服务网站。
- **Agent 连接令牌** • 小绿豆相当于一个本机 API 供应商，提供本机 API 接口地址与密钥 (对应六个 Agent 已连接的 API)，方便其他本机程序调用小绿豆的本地网关 API 供应商。
- **第三方工具快捷接入** • 右击 Agent CLI 卡片 (Codex CLI、Codex Desktop、Antigravity CLI)，支持一键快捷将 T3-Code、Orca、Paseo 接入对应的 Agent CLI。
- **API 用量统计环** • 可直观查看不同 API 供应商的模型请求数、Token 使用量、缓存命中。或不同账号的剩余额度、额度重置倒计时。
- **模型请求热力图** • 可直观查看 1天、1周、1月或全部周期的模型调用、请求此时、Token 用量。
- **运行日志** • 记录每一步操作记录与错误提示。
- **请求日志** • 记录 Agent、供应商、模型、状态码、Token、耗时、首字延迟、请求端点和协议转换等信息。
<!-- - **网络代理** • 小绿豆会自动使用系统代理，只需在代理软件中开启系统代理，再使用小绿豆即可。
支持的代理 : HTTP、HTTPS、SOCKS4/4a、SOCKS5/5h、PAC。
TUN / VPN : 由系统和代理软件接管流量，无需在小绿豆中单独配置。 -->
- **安全配置保护** • API Key 使用本地加密保存，网关仅监听本机回环地址。不包含遥测、广告或行为分析功能。
- **其他** • 单文件、免安装、支持中文和英文界面及日志输出。

## Agent 状态灯

- **⚪灰灯⊗** • 未安装
- **⚪灰灯** • 未运行
- **🔵蓝灯** • 运行中 • 未连接 API • 未登录账号
- **🟢绿灯** • 已连接 API
- **🟡黄灯** • 已登录账号

## Agent 流动光点状态

- **⚫黑点** • 未连接 API • 未登录账号 • 不表示数据传输
- **🟢绿点** • API 请求进行中 • 表示数据传输中...
- **🟡黄点** • 已登录账号 • 不表示数据传输

## 使用方式

1. 打开 Little-Mungbean，输入接口地址和 API Key，或选择供应商预设。
2. 拉取模型，并选择要注入到 Agent 的模型。
3. 选择 Agent，点击 **启动 • 连接**。

切换接口地址或 API Key 后，点击 **重启 • 连接**，Little-Mungbean 会自动重启相关 Agent。协议转换可以单独热切换，无需重启 Agent。

关闭 Little-Mungbean 窗口后，本地网关会继续在系统托盘运行。选择 **退出** 会停止网关。再次打开小绿豆时，仍在运行且已保存会话的 Agents 会通过原来的本地地址恢复 API 连接。

## 网络代理

小绿豆会自动使用系统代理，模型请求、模型列表、市场和下载都适用。通常只需在代理软件中开启 **系统代理**，再使用小绿豆即可。

- **支持的代理** • HTTP、HTTPS、SOCKS4/4a、SOCKS5/5h，以及 PAC（自动代理脚本）。使用 `socks5h://` 可让代理解析目标域名。
- **自定义代理** • 在启动小绿豆前设置 `HTTP_PROXY`、`HTTPS_PROXY` 或 `ALL_PROXY`（也支持小写），对应协议会优先使用这些设置。`NO_PROXY` 可指定不走代理的地址；Agents 与本地网关之间的连接始终直连。
- **TUN / VPN** • 由系统和代理软件接管流量，无需在小绿豆中单独配置。

## 常见问题

### API 本地网关模式是什么？

Agent 先连接到小绿豆的本地网关，再由网关将请求转发到真正的 API 模型服务商，包括官方 API 或第三方 API 中转站。

小绿豆本地网关负责请求路由、API 供应商切换、密钥管理、用量统计、协议转换等，让不同 Agent 能够更方便地调用不同 API、不同模型。

### 账号模式是什么？

账号模式下，Agent 直接通过已登录的 AI 服务商官方账号连接和对话，不走小绿豆的本地网关路由。账号登录授权给 Agent，不授权给小绿豆，小绿豆也不接收账号密码，只记录账号配置以实现多账号管理与切换账号登录。

### 什么是协议转换？

协议转换是指在 AI 网关或代理中，将 Agent 使用的一种 API 格式自动翻译成上游模型支持的另一种格式，并对请求和响应进行双向转换，包含流式响应。

当前涉及的本地协议转换主要格式包括：

- OpenAI Chat Completions
- OpenAI Responses
- Anthropic Messages
- Gemini GenerateContent

### 什么情况建议开启本地协议转换？

当你需要使用跨族的模型时，建议开启本地协议转换，例如：

- 在 Codex 中使用 Claude、Gemini 或其他模型族的模型。
- 在 Claude 中使用 GPT、Grok、Gemini 或其他模型族的模型。

### 什么情况建议关闭本地协议转换？

- 不需要使用跨族模型时。
- 供应商已经提供服务端协议转换时，建议关闭本地协议转换，避免重复转换。
- Grok 原生支持 OpenAI Responses，因此在 Codex 中使用 Grok 通常不需要开启本地协议转换。

### 右击 Agent 复制连接地址与连接令牌是什么？

小绿豆相当于一个本机 API 供应商，提供本机 API 接口地址与密钥 (对应六个 Agent 已连接的 API)，方便其他本机程序调用小绿豆的本地网关 API 供应商。

### Agent CLI 是什么？启动连接后可以关闭 CLI 窗口吗？

- Agent CLI 是终端命令行版 Agent，单独使用用户体验不好，通常是搭配第三方工具使用。
- 启动连接后可以关闭 CLI 窗口，关闭 CLI 窗口后第三方工具连接以及本机连接令牌依然有效。

### API Key 会保存在哪里？

API Key 会在本机加密保存。网关只监听本机回环地址，不对局域网或公网开放监听端口。不包含遥测、广告或行为分析功能。

### 如何清理小绿豆配置目录？

退出小绿豆后，在对应的终端执行以下命令。这会清除本机保存的 API、KEY、用量统计等数据。

**Windows CMD**

```bat
rd /s /q "%LOCALAPPDATA%\Little-Mungbean"
```

**Windows PowerShell**

```powershell
Remove-Item "$env:LOCALAPPDATA\Little-Mungbean" -Recurse -Force
```

**macOS Terminal**

```sh
rm -rf "$HOME/Library/Application Support/Little-Mungbean"
```

### 如何反馈问题？

BUG与意见反馈邮箱：[issues](https://github.com/znnz-api/Little-Mungbean/issues) 

## 开源协议

本项目使用 [Apache License 2.0](LICENSE) 开源。
