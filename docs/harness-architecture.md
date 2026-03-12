# ClipClaw Harness Architecture

## 1. 架构目标

ClipClaw 的架构目标不是构建一个大而全的桌面应用，而是构建一个稳定的 Harness：

- 低摩擦接入
- 高可追踪性
- 本地优先安全边界
- 对未来协议面友好

## 2. 高层结构

```text
System Clipboard / stdin
          |
          v
      Capture Layer
          |
          v
    Normalize Layer
          |
          v
      Policy Layer
          |
          v
      Bundle Layer
          |
          v
      Export Layer
          |
          +--> CLI stdout/file
          +--> Local HTTP
          +--> MCP (later)
```

## 3. 组件说明

### 3.1 Capture Layer

职责：

- 读取系统剪贴板
- 支持 stdin 输入
- 记录基础来源信息

边界：

- 不负责做复杂推理
- 不负责自动替用户做任务决策

### 3.2 Normalize Layer

职责：

- 类型识别
- 内容清洗
- 生成 hash 与 preview
- 执行基础去重与截断

### 3.3 Policy Layer

职责：

- 敏感信息检测
- 风险等级判断
- 导出策略裁决

设计原则：

- 策略必须可解释
- 阻止必须明确
- 处理必须留痕

### 3.4 Bundle Layer

职责：

- 将多个 `ClipboardItem` 组合成 `Context Bundle`
- 表达每条内容在任务中的角色
- 明确导出边界

### 3.5 Export Layer

职责：

- 输出 JSON / Markdown
- 为不同目标 Agent 提供轻度适配
- 保持 schema 语义稳定

## 4. 核心数据流

1. 用户复制内容或通过 stdin 输入内容
2. `grab` 将原始内容采集入库
3. Normalize 生成结构化条目
4. Policy 打标签并生成风险发现
5. 用户将多个条目加入 bundle
6. Export 按目标协议导出

## 5. 信任边界

### 5.1 不可信输入

所有来自剪贴板和 stdin 的内容，默认都视为不可信输入。

### 5.2 本地可信处理

ClipClaw 在本地进行分类、规则检测、脱敏和打包。

### 5.3 外部导出边界

一旦导出给 Agent，数据就离开 ClipClaw 的直接控制范围。因此导出前的 policy 检查是必须环节。

## 6. 关键架构决策

### 决策 A：CLI-first

原因：

- 最低接入成本
- 最适合冷启动
- 最容易被其他工具组合

### 决策 B：Local-first

原因：

- 剪贴板天然高敏感
- 不需要云端也能提供核心价值
- 有利于建立用户信任

### 决策 C：Protocol-first

原因：

- 真正的长期资产是 schema 和导出协议
- UI 可以演化，contract 必须稳定

## 7. 失败模式

### 7.1 错误识别类型

缓解：

- 保留 `unknown`
- 不因为分类不确定而阻断主流程

### 7.2 误传敏感信息

缓解：

- 默认检测
- 支持 `warn/mask/block`
- 导出前显式提示

### 7.3 Bundle 膨胀

缓解：

- 第一版不做自动扩容
- 鼓励小 bundle
- 支持预览导出结果

### 7.4 协议面失稳

缓解：

- 顶层 `version`
- 新字段只追加不破坏
- 所有关键命令支持 `--json`

## 8. 推荐实现顺序

1. Schema
2. Storage
3. `grab/list/show`
4. Bundle
5. Export
6. Policy
7. `doctor`
8. `serve`

## 9. 非目标提醒

本架构暂不覆盖：

- 云同步
- GUI 主产品
- 多用户协作
- 自动语义检索
- 自主代理决策引擎

这些都可能成为未来扩展，但不是 Harness Foundation。
