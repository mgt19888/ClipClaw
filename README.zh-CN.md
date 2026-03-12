# ClipClaw

[![CI](https://github.com/mgt19888/ClipClaw/actions/workflows/ci.yml/badge.svg)](https://github.com/mgt19888/ClipClaw/actions/workflows/ci.yml)
[![Release](https://github.com/mgt19888/ClipClaw/actions/workflows/release.yml/badge.svg)](https://github.com/mgt19888/ClipClaw/actions/workflows/release.yml)
[![Latest Release](https://img.shields.io/github/v/release/mgt19888/ClipClaw)](https://github.com/mgt19888/ClipClaw/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

> 面向 Agent 的剪贴板 Harness。
>
> 从剪贴板捕获上下文，安全地结构化处理，并通过稳定接口交给任意 Agent。

[English README](README.md)

## 安装

### 普通用户

大多数用户应该直接安装 GitHub Releases 提供的预编译二进制，**不需要 Rust 环境**。

#### macOS / Linux

```bash
curl -fsSL https://raw.githubusercontent.com/mgt19888/ClipClaw/main/scripts/install.sh | bash
```

#### Windows PowerShell

```powershell
irm https://raw.githubusercontent.com/mgt19888/ClipClaw/main/scripts/install.ps1 | iex
```

### 贡献者

如果你要从源码构建：

```bash
cargo install --path . --locked
```

完整安装说明和 skill 安装见 `docs/installation.md`。

## 为什么是 ClipClaw

下一代 Agent 产品不会只靠模型能力取胜。
真正拉开差距的，是围绕模型搭建环境的能力：输入、工具、安全边界、反馈回路，以及接口设计。

这就是 Harness 层。

ClipClaw 选择从真实工作流中信号最强的输入之一切入：剪贴板。
人们每天都在复制日志、报错、堆栈、代码片段、链接、表格、Prompt、客户消息和笔记，但 Agent 往往只能以一种零散、手工、不安全的方式接收到这些上下文。

ClipClaw 把这些原始流变成清晰的产品表面：

- 在本地捕获剪贴板内容
- 对内容进行分类和规范化
- 检测并脱敏敏感信息
- 打包成稳定的 `Context Bundle`
- 通过 CLI、文件或本地协议导出给任意 Agent

这不是一个剪贴板管理器。
这是一个面向 Agent Harness 的剪贴板上下文接入层。

## 产品判断

ClipClaw 建立在一个简单判断之上：

**剪贴板是人和 Agent 之间缺失的上下文总线。**

一个好的 Harness 不应该装作无所不能。
它应该让上下文变得：

- 更容易捕获
- 更安全地传递
- 更容易审计
- 更容易接入
- 更容易被 Agent 正确消费

如果未来是 `Humans steer. Agents execute.`，那么剪贴板就是人类“施加引导”最快的方式之一。

## 我们在构建什么

ClipClaw 是一个本地优先的 CLI，用来把复制过的内容变成 Agent 可直接消费的上下文。

### 核心职责

- **Capture** —— 读取当前剪贴板或 stdin
- **Normalize** —— 识别内容类型，例如 `text`、`url`、`code`、`json`、`table`、`markdown`
- **Protect** —— 检测密钥、邮箱、手机号以及其他风险内容
- **Bundle** —— 把多条剪贴板记录组合成一个任务上下文包
- **Export** —— 为 Codex、Claude、ChatGPT 或自定义 Harness 输出 JSON 或 Markdown

### 主链路

```bash
clipclaw grab
clipclaw list
clipclaw bundle create bugfix-session
clipclaw bundle add last:3
clipclaw bundle export --target codex --format markdown
```

## 为什么它是一个 Harness 产品

ClipClaw 在产品定义和工程实现上都坚持 harness-first。

### 1. 环境优先，而不是“魔法”优先

我们不是在做一个什么都替你猜的 Agent。
我们在做的是 Agent 周围的运行环境，让它因为上下文更好而表现更好。

### 2. 稳定协议优先，而不是界面黏性优先

核心产品不是某个窗口。
核心产品是一个其他 Agent 和工具都能消费的稳定接口。

### 3. 本地优先

剪贴板内容天然高敏感。
采集、存储、过滤和导出默认都应先在本地完成。

### 4. 安全先于聪明

在上下文进入 Agent 之前，应该先被检查、打标签，并在必要时脱敏。

### 5. 向后兼容的 contract

长期价值来自 schema 和协议面，而不只是命令列表。

## 设计原则

### Humans steer, agents execute

由人来决定什么重要。
ClipClaw 帮助 Agent 以干净、结构化的方式接收这种意图。

### 小表面，高杠杆

我们想做的是一个很小、但能嵌入很多工作流的产品。
一个 CLI，一个 schema，多种接入方式。

### 结构化胜过原始粘贴

堆栈、文档链接和代码块不应该被同样对待。
ClipClaw 会为它们补上类型、元数据、安全信息和打包结构。

### 默认可组合

每一项能力都应该能被脚本和其他工具调用。

## 适合谁

ClipClaw 面向：

- 使用 Codex、Claude、ChatGPT、Cursor 或终端 Agent 的开发者
- 需要从多个来源收集碎片内容的研究者
- 在正式提问前需要先整理素材包的写作者
- 想要一个可靠上下文输入层的工具开发者

## 它不是什么

ClipClaw 不是：

- 通用剪贴板历史工具
- 云同步服务
- 重型 Agent 编排平台
- 知识库产品
- GUI 优先的效率套件

这些未来可以有，但前提是它们能增强 Harness，而不是模糊核心。

## 当前 CLI 能力

### Capture

```bash
clipclaw grab
clipclaw list --limit 20
clipclaw show <item-id>
```

### Export

```bash
clipclaw export <item-id> --format json
clipclaw export <item-id> --format markdown --stdout
```

### Bundle

```bash
clipclaw bundle create <name> --target claude
clipclaw bundle add <bundle-id> last:3 --role evidence
clipclaw bundle show <bundle-id>
clipclaw bundle export <bundle-id> --format markdown --target claude --stdout
```

### Safety

```bash
clipclaw redact <item-id> --policy mask
clipclaw doctor
```

## 核心 Contract：Context Bundle

整个产品围绕一个小而稳定的 schema 展开。

`ClipboardItem` 保存：

- 内容本身
- 内容类型
- 来源元数据
- 捕获时间
- 哈希
- 标签
- 敏感级别
- 已执行的处理动作

`ContextBundle` 保存：

- bundle 元数据
- 目标 Agent
- 对剪贴板条目的引用
- `primary`、`reference`、`evidence`、`instruction` 等角色
- policy 检查结果与导出状态

这才是真正的产品表面。
如果 contract 设计得好，ClipClaw 就可以为很多 Agent 工作流提供能力，而不会变得臃肿。

参见：

- `docs/context-bundle-schema.md`
- `docs/cli-commands.md`
- `docs/clipclaw-cli-prd.md`
- `docs/harness-architecture.md`

## 开发哲学

我们不是给它贴上 harness 标签，而是真的按 harness 的方式来构建。

这意味着：

- 在做集成之前，先定义上下文 contract
- 命令面保持小而稳定
- 安全检查进入默认链路
- 从第一天起就为第三方接入优化
- 从第一天起就考虑向后兼容
- 在 v0 阶段优先显式工作流，而不是隐藏自动化

## 当前状态

ClipClaw 已经有一个可用的 Rust CLI 基础版本，专门服务于面向 Agent 的剪贴板工作流。

仓库里现在已经有：

- 适配 macOS、Windows 和 Linux 的跨平台剪贴板采集
- 本地优先的条目存储和 context bundle
- JSON 和 Markdown 导出路径
- 基础脱敏和敏感信息检测
- 面向无 Rust 用户的 GitHub Releases 安装脚本
- CI、标签触发发版流程，以及面向 Agent 的 skill 包装层

下一步：

- 针对 Claude Code 和 Codex 风格工作流继续打磨目标导出模板
- 在不扩张 CLI 表面的前提下扩展 policy 控制和 bundle 元数据
- 补更多关于存储、导出和安装路径的覆盖
- 仅在 CLI contract 稳定后，再探索更薄的一层本地协议接口

## 长期方向

ClipClaw 会按层演进：

### v0.1

- 当前可交付的本地 CLI
- 剪贴板采集与本地历史
- bundle 创建与导出
- JSON 和 Markdown 输出
- 基础策略检查

### v0.2

- 更丰富的 bundle 角色和导出模板
- 更好的类型识别、截断与去重
- 更强的策略控制和更安全的默认行为
- 更贴合 Claude Code / Codex 的工作流打磨

### v0.3

- 本地 HTTP API 或 MCP 兼容层
- 轻量集成 SDK
- 围绕同一稳定 context contract 的更多自动化能力

目标不是把产品做得更大。
目标是成为 Agent 可以信任的默认剪贴板 Harness。

## 贡献方向

最有价值的贡献，是那些能让 ClipClaw 保持：

- 小
- 稳
- 本地优先
- 可组合
- 安全

如果你想参与，优先改进 contract、CLI 体验或 policy 模型。
具体流程见 `CONTRIBUTING.md`，安全问题报告方式见 `SECURITY.md`。

## 愿景

未来会有很多 Agent。
会有很多模型。
会有很多 shell、应用和界面。

但它们始终都需要干净的上下文。

ClipClaw 就是为这一层而生的。
