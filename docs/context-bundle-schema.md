# Context Bundle Schema

## 1. 目标

`Context Bundle` 是 ClipClaw 的核心 Harness Contract。

它的作用不是单纯存数据，而是定义：

- 什么内容被采集
- 这些内容从哪里来
- 它们经过了哪些处理
- 哪些策略检查已经执行
- 最终以什么方式导出给 Agent

这个 contract 必须满足四个要求：

- 对人类可理解
- 对程序可解析
- 对安全处理可追踪
- 对协议演进可向后兼容

## 2. 顶层结构

```json
{
  "version": "1.0",
  "bundle": {
    "id": "bun_01J...",
    "name": "bugfix-session",
    "target": "codex",
    "created_at": "2026-03-12T10:00:00+08:00",
    "summary": "Logs, code snippets, and docs for current bugfix",
    "policy": {
      "export_mode": "warn",
      "blocked": false,
      "findings": []
    },
    "items": []
  }
}
```

## 3. 核心对象

### 3.1 `ClipboardItem`

```json
{
  "id": "cli_01J...",
  "content": "TypeError: cannot read property...",
  "content_type": "text",
  "source": {
    "app": "Terminal",
    "title": "zsh - npm test",
    "captured_at": "2026-03-12T09:58:21+08:00"
  },
  "hash": "sha256:...",
  "language": "en",
  "tags": ["error", "bugfix"],
  "sensitivity": {
    "level": "low",
    "detections": []
  },
  "transforms": {
    "trimmed": true,
    "deduplicated": false,
    "redacted": false,
    "truncated": false,
    "normalized": true
  },
  "preview": "TypeError: cannot read property..."
}
```

### 3.2 `BundleItemRef`

```json
{
  "item_id": "cli_01J...",
  "role": "evidence",
  "weight": 0.8,
  "note": "Primary failing stack trace"
}
```

### 3.3 `BundlePolicy`

```json
{
  "export_mode": "warn",
  "blocked": false,
  "findings": [
    {
      "type": "email",
      "severity": "low",
      "action": "warn"
    }
  ]
}
```

## 4. 字段定义

### 4.1 `content_type`

建议枚举：

- `text`
- `url`
- `code`
- `json`
- `table`
- `markdown`
- `unknown`

### 4.2 `sensitivity.level`

建议枚举：

- `none`
- `low`
- `medium`
- `high`
- `blocked`

### 4.3 `role`

建议枚举：

- `primary`
- `reference`
- `evidence`
- `instruction`
- `context`

### 4.4 `policy.export_mode`

建议枚举：

- `allow`
- `warn`
- `mask`
- `block`

## 5. 设计约束

### 5.1 引用而不是嵌入

Bundle 中建议引用 `ClipboardItem`，而不是把完整条目直接拷贝进去。这样做的原因：

- 避免重复存储
- 更适合审计和重放
- 便于 bundle 多次编辑

### 5.2 所有处理都要留痕

任何对内容做的处理都应该落在 `transforms` 或 `policy.findings` 中，而不是静默发生。

### 5.3 schema 要小

第一版 schema 应尽量小，优先保证稳定和易接入，而不是一次塞进所有未来能力。

## 6. Markdown 导出约定

除了 JSON，ClipClaw 还需要稳定输出 Markdown，便于直接交给 Agent。

推荐结构：

```md
# Context Bundle: bugfix-session

Target: codex
Created At: 2026-03-12T10:00:00+08:00
Policy: warn
Summary: Logs, code snippets, and docs for current bugfix

## Item 1
Role: evidence
Source App: Terminal
Type: text
Sensitivity: low

```text
TypeError: cannot read property...
```
```

## 7. 协议演进规则

- 顶层必须带 `version`
- 新字段只做向后兼容追加
- 第三方必须忽略未知字段
- 敏感信息若已脱敏，仍要保留原始检测结论
- 导出格式变化不能破坏既有字段语义

## 8. 最小接入要求

第三方如果只做最小接入，只需要支持：

- 读取 `version`
- 读取 `bundle`
- 消费 `bundle.items`
- 解析 `content`、`content_type`、`sensitivity`
- 理解 `policy.blocked` 以及 `policy.findings`

## 9. 为什么这是 Harness Contract

因为它不仅描述数据，还描述了 Agent 接收到的数据边界：

- 来源边界
- 处理边界
- 安全边界
- 导出边界

这让 ClipClaw 能作为一个真正的 Harness 层，而不是一个单纯的数据转储工具。
