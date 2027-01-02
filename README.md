# Little-Mungbean

> English  •  [中文](README_ZH.md)  •  [Official website](https://mungbean.cc/en/)  •  [Documentation](https://mungbean.cc/en/doc.html)  •  [LINUX DO]([https://linux.do/](https://mungbean.cc/zh/Little-Mungbean%E2%80%A2CC-Switch%E2%80%A2Magpie%E2%80%A2Comprehensive-Comparison.html))

Little Mungbean • A free, open-source, simple and lightweight AI Gateway Router Manager. It allows Codex, Claude and Antigravity to share a switchable, observable local gateway. It supports multi-API provider management, multi-account management, model injection, local protocol conversion, MCP Server & Skills installation and management, Token usage statistics, account quota queries, and more...

<!-- ![Little-Mungbean](imgs/Little-Mungbean-en/png/12345678.png) -->
<!-- [![Demo Video](assets/demo-poster-en.gif)](https://c.networkpe.top/Little-Mungbean.mp4) -->
<!-- https://github.com/user-attachments/assets/d100e23c-f212-4c81-881f-830bf285dd5c -->
![Little-Mungbean](assets/demo-poster-en.gif)

- **Little Mungbean** is a tool similar to CC-Switch and Magpie, built purely for beginners—no convoluted concepts, just something anyone can pick up and get instantly.
- I built it because your lion-hearted (and lion-sized) dev tried CC-Switch back in the day, and constantly mapping things back and forth drove me crazy. Little Mungbean manages each API independently, injecting its full bundle of models straight into your Agent so you can switch models right inside. Super convenient.
- The UI is clean, compact, and super visual. Right from the main screen, you can see everything at a glance: which API each Agent is connected to, which account is logged in, running status, request status, request logs, token usage stats, and account quotas.
- I don't plan to add support for more Agents anytime soon to keep things lightweight and avoid bloat—this eagle-swift dev thinks the "Big Three" are plenty. It also supports quick setup for third-party tools: just right-click an Agent CLI card to hook up T3-Code, Paseo, or Orca.
- Also, as a tall, built dev, my golden rule is that a good app should be dead simple: one input box and three buttons max. Anything more than that is trash, haha.

## Features

- **One-Click Multi-Agent Installation** • Supports one-click installation for Codex CLI, Codex Desktop, Claude Code, Claude Desktop, Antigravity CLI, Antigravity Desktop.
- **Real-Time Multi-Agent Status Detection** • Automatically detects and displays Agent installation, running, connection and login status.
- **Multi-API Provider Management** • Save endpoint URLs and API Keys for multiple API providers; support renaming, drag sorting and fast connection switching.
- **Multi-API Provider Switching** • Multiple Agents connect independently. Connections between Agents and API providers can be flexibly switched. One provider can connect to multiple Agents at the same time, or multiple providers can connect to multiple Agents.
- **Multi-API Provider Usage Statistics** • Track request count and token usage separately for each API provider.
- **Multi-Account Management** • Manage multiple accounts, with renaming, drag sorting, and fast switching to log into Agents.
- **Account Login Switching** • Switch between API gateway routing mode and Agent official account login mode, or switch logins between different accounts. No need to log out of the Agent; original configurations are restored automatically. Account login is not delegated to Little Mungbean. Little Mungbean never stores account passwords — only the account configuration directory is recorded.
- **Gateway Model Fetch Management** • Fetch available model lists independently for each API provider. Enable or disable injection of infrequently used or legacy models into Agents per provider.
- **Model Injection** • Each Agent can independently select either the Default Model List or Gateway Model List. Inject provider models into the Agent’s model selector for direct use.
- **Local Protocol Conversion** • Supports protocol conversion for OpenAI, Anthropic, Gemini and more. Same-family models are forwarded directly by default, with live toggle control. See FAQs below for details.
- **MCP Server Management & Marketplace** • Manage local and marketplace MCP Servers. Supports manual addition, marketplace installation, editing, search, toggle, deletion, deployment to multiple target Agents, and visiting MCP Server homepage.
- **Skills Management & Marketplace** • Manage local and marketplace Skills. Supports manual addition, marketplace installation, importing folders/ZIP archives, editing, search, toggle, deletion, deployment to multiple target Agents, and visiting Skill homepage.
- **Agent Connection Token** • Little-Mungbean acts as a local API provider, offering a local API endpoint and key (corresponding to the APIs connected by the six Agents), so other local programs can call Little Mungbean’s local gateway API provider.
- **Third-Party Tool Quick Integration** • Right-click the Agent CLI card (Codex CLI, Codex Desktop, Antigravity CLI) to quickly connect T3-Code, Orca and Paseo to the corresponding Agent CLI with one click.
- **API Usage Ring Chart** • Visually view model request counts, token consumption and cache hits per API provider; or remaining quota and quota reset countdown per account.
- **Model Request Heatmap** • You can intuitively view model calls, request timestamps and token usage for 1D, 1W, 1M or all periods.
- **Operation Logs** • Record every operation and error message.
- **Request Logs** • Log Agent, provider, model, status code, token usage, latency, time-to-first-token, endpoint and protocol conversion details.
<!-- - **Network Proxy** • Little-Mungbean automatically uses the system proxy. Simply enable the system proxy in your proxy software, then use Little-Mungbean.
Supported proxies: HTTP, HTTPS, SOCKS4/4a, SOCKS5/5h, PAC.
TUN / VPN: Traffic is handled by the system and proxy software, no separate configuration is required inside Little-Mungbean. -->
- **Secure Configuration Protection** • API Keys are encrypted locally. The gateway only listens on the loopback address. No telemetry, ads or behavioral analytics.
- **Other Features** • Single-file, no installation required, with support for Chinese and English interfaces and log output.

## Agent status indicators

- **⚪Gray⊗** • Not installed
- **⚪Gray** • Not running
- **🔵Blue** • Running • API not connected • account not logged in
- **🟢Green** • API connected
- **🟡Yellow** • Logged-in account

## Agent Flow indicator

- **⚫Black** • Not connected to API • Not logged in • Does not indicate data transmission
- **🟢Green** • API request in progress • Data transmission in progress...
- **🟡Yellow** • Logged-in account • Does not indicate data transmission

## Usage

1. Open Little-Mungbean and enter an endpoint and API Key, or choose a provider preset.
2. Fetch models and select the model to inject into the Agent.
3. Select a Agent and click **Start • Connect**.

After changing the endpoint or API Key, click **Restart • Connect**. Little-Mungbean automatically restarts the related Agent. Protocol conversion can be toggled independently without restarting the Agent.

Closing the Little-Mungbean window keeps the local gateway running in the system tray. **Exit** stops the gateway. On the next startup, Little-Mungbean restores API connections for  Agents that are still running with a saved session, using their existing local endpoint.

## Network proxies

Little-Mungbean automatically uses your system proxy for model requests, model lists, markets, and downloads. Usually, enabling **System Proxy** in your proxy app is all you need.

- **Supported proxies** • HTTP, HTTPS, SOCKS4/4a, SOCKS5/5h, and PAC (automatic proxy scripts). Use `socks5h://` to let the proxy resolve destination domain names.
- **Custom settings** • Set `HTTP_PROXY`, `HTTPS_PROXY`, or `ALL_PROXY` before starting Little-Mungbean; lowercase names also work. These override the system proxy for the relevant protocol. Use `NO_PROXY` to bypass the proxy for specified addresses. Local gateway connections always bypass proxies.
- **TUN / VPN** • Routing is handled by your operating system and proxy app; no separate setup in Little-Mungbean is needed.

## FAQs

### What is Local API Gateway Mode?

Agents first connect to Little-Mungbean's local gateway. The gateway then forwards requests to the actual API model providers, including official APIs or third-party API relay services.

The Little Mungbean local gateway handles request routing, API provider switching, key management, usage statistics, protocol conversion and more, allowing different Agents to easily call different APIs and models.

### What is Account Mode?

In Account Mode, the Agent connects and communicates directly through the logged-in official AI provider account, bypassing Little-Mungbean’s local gateway routing. Account authorization is granted to the Agent, not to Little-Mungbean. Little-Mungbean also does not receive account passwords; it only saves account configurations to support multi-account management and switching.

### What is Protocol Conversion?

Protocol conversion means the AI gateway/proxy automatically translates one API format used by the Agent into another format supported by the upstream model, performing bidirectional transformation for requests and responses, including streaming responses.

Local protocol conversion currently supports these main formats:

- OpenAI Chat Completions
- OpenAI Responses
- Anthropic Messages
- Gemini GenerateContent

### When should I enable Local Protocol Conversion?

Enable local protocol conversion when you need to use cross-family models, for example:

- Use Claude, Gemini or other model-family models inside Codex.
- Use GPT, Grok, Gemini or other model-family models inside Claude.

### When should I disable Local Protocol Conversion?

- When you do not need cross-family models.
- Disable it if your provider already provides server-side protocol conversion, to avoid duplicate conversion.
- Grok natively supports OpenAI Responses, so local protocol conversion is usually unnecessary when using Grok in Codex.

### What does right‑clicking an Agent to copy the connection address and connection token mean?

Little-Mungbean acts as a local API provider, offering a local API endpoint and key (corresponding to the APIs connected by the six Agents), so other local programs can call Little Mungbean’s local gateway API provider.

### What is Agent CLI? Can I close the CLI window after starting the connection?

- Agent CLI is the terminal command-line version of the Agent. It offers a poor experience when used alone and is typically used with third-party tools.
- You may close the CLI window after the connection starts. Third-party tool connections and local connection tokens remain valid after closing.

### Where are API Keys stored?

API Keys are encrypted and stored locally on your machine. The gateway only listens on the local loopback address and does not expose the port to LAN or public networks. There is no telemetry, ads or behavioral analytics.

### How do I clear the Little-Mungbean configuration directory?

Exit Little Mungbean, then run the command for your terminal. This deletes locally saved API settings, keys, usage statistics, and other data.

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

### How can I send feedback?

Bug reports and feedback: [issues](https://github.com/znnz-api/Little-Mungbean/issues) 

## License

This project is licensed under [Apache License 2.0](LICENSE).
