# ADR 0001: ClipClaw Is a Harness-First Local CLI

## Status

Accepted

## Context

ClipClaw 可以有多种起点：

- 作为剪贴板管理器
- 作为桌面应用
- 作为云端同步产品
- 作为 Agent 的上下文 Harness

为了降低冷启动复杂度，同时最大化对 Agent 工作流的价值，项目需要明确第一性定位。

## Decision

ClipClaw 的第一阶段定位为：

- 本地优先
- CLI 优先
- Harness 优先
- Protocol 优先

项目的核心不是 UI，而是：

- 采集入口
- 结构化 schema
- policy 检查
- bundle 机制
- 导出协议面

## Consequences

### Positive

- 更容易被其他工具接入
- 产品边界更清晰
- 用户信任成本更低
- 工程范围可控

### Negative

- 初期视觉吸引力不如桌面应用
- 对普通消费者用户不够直观
- 需要靠文档和接口清晰度建立认知

## Rejected Alternatives

### Alternative A: 先做 GUI 剪贴板管理器

不选原因：

- 容易滑向通用效率工具
- 难以建立与 Agent 工作流的差异化

### Alternative B: 先做云同步和跨端

不选原因：

- 安全和运维成本过高
- 会模糊第一阶段的核心价值

### Alternative C: 先做自主 Agent

不选原因：

- 会过早引入模型和策略复杂度
- 不能优先验证 Harness 价值
