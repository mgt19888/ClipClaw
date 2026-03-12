# ClipClaw CLI Commands

## 1. 命令面目标

ClipClaw 的命令行接口必须体现 Harness 思路：

- 小而稳定
- 明确的人机边界
- 明确的数据边界
- 明确的策略边界
- 对脚本和 Agent 友好

主链路依旧是：

`grab -> inspect -> bundle -> policy -> export`

其中 `inspect` 可以由 `list/show` 提供，`policy` 可以由 `redact/check` 提供。

## 2. 一级命令规划

```bash
clipclaw grab
clipclaw list
clipclaw show <item-id>
clipclaw export <item-id>
clipclaw redact <item-id>
clipclaw bundle create <name>
clipclaw bundle add <bundle-id> <item-ref>
clipclaw bundle show <bundle-id>
clipclaw bundle export <bundle-id>
clipclaw doctor
clipclaw config get <key>
clipclaw config set <key> <value>
clipclaw serve
```

## 3. 命令分层

### 3.1 Capture Layer

#### `clipclaw grab`

作用：读取系统剪贴板或 stdin，将原始输入纳入 Harness。

参数：

- `--stdin`
- `--tag <tag>`
- `--json`

说明：

- 这是 Harness 的入口点
- 默认只负责纳入，不做“过度聪明”的推断

### 3.2 Inspect Layer

#### `clipclaw list`

作用：查看最近被采集的上下文。

参数：

- `--limit <n>`
- `--type <content-type>`
- `--tag <tag>`
- `--json`

#### `clipclaw show <item-id>`

作用：查看单条内容的完整信息，包括元数据、脱敏状态和处理记录。

参数：

- `--raw`
- `--json`

### 3.3 Bundle Layer

#### `clipclaw bundle create <name>`

作用：创建一个新的任务上下文包。

参数：

- `--target <agent>`

#### `clipclaw bundle add <bundle-id> <item-ref>`

作用：把一个或多个上下文条目加入 bundle。

支持的 `item-ref`：

- `cli_01J...`
- `last`
- `last:3`
- `tag:bugfix`

参数：

- `--role primary|reference|evidence|instruction|context`
- `--note <text>`

#### `clipclaw bundle show <bundle-id>`

作用：检查 bundle 当前结构，确认要导出的上下文边界。

#### `clipclaw bundle export <bundle-id>`

作用：将 bundle 导出为指定目标和格式。

参数：

- `--format json|markdown`
- `--target generic|codex|claude|chatgpt`
- `--output <path>`
- `--stdout`

### 3.4 Policy Layer

#### `clipclaw redact <item-id>`

作用：执行敏感检测与脱敏处理。

参数：

- `--policy allow|warn|mask|block`
- `--apply`

说明：

- `warn`：提示风险但允许继续
- `mask`：输出脱敏结果
- `block`：阻止导出

### 3.5 Runtime Layer

#### `clipclaw doctor`

作用：检查 Harness 运行状态。

检查项：

- 剪贴板访问
- 本地数据库
- 配置文件
- 数据目录可写性

#### `clipclaw config get <key>`
#### `clipclaw config set <key> <value>`

作用：读取和设置 Harness 配置。

建议配置项：

- `storage.path`
- `capture.ignore_apps`
- `redaction.policy`
- `export.default_target`
- `export.default_format`

#### `clipclaw serve`

作用：启动本地协议面，供其他工具以 HTTP 或后续 MCP 方式接入。

第一版建议：

- 可先占位
- 不要早于核心 CLI 主链路成熟

## 4. 输出约定

### 4.1 默认输出

默认输出给人类阅读，例如：

```text
Captured item cli_01J...
Type: code
Source: Terminal
Sensitivity: low
```

### 4.2 `--json`

所有关键命令都应支持 `--json`，这是 Harness 被 Agent 和脚本消费的基本能力。

### 4.3 Exit Code

- `0`: 成功
- `1`: 参数或用户输入错误
- `2`: 系统环境错误
- `3`: 策略检查阻止导出

## 5. 第一版克制原则

第一版不要做：

- 守护进程自动后台抓取
- 云端账号体系
- 复杂搜索语言
- 富文本深度解析
- 自动语义选取“最佳上下文”

优先保证：

- 命令含义稳定
- 输出格式稳定
- 策略行为稳定
- 接入方式稳定
