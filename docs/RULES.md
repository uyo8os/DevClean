# Provider 与内置规则

rules/developer.json 在编译时嵌入。每条 Rule 实现 Provider.detect，Codex 单独实现 Provider 及分类器。规则不支持脚本、命令、远程更新、删除或用户动态导入。

| 字段 | 约束 |
| --- | --- |
| id、name | ID 非空且唯一，名称为界面分类 |
| variable、base、fallback、child | 环境变量优先，其次在 USERPROFILE 或 LOCALAPPDATA 下拼接默认相对位置，再追加可选相对子目录 |
| platform、method、risk、selected | 固定 windows、analysis、Protected、false |
| match、exclude、minDays、impact | 固定 metadata、links-offline、0，影响描述非空 |

Serde 拒绝未知字段，校验器拒绝越界组件、未知模式和重复 ID。仅对实际存在、可验证的本机目录执行检测。Go 优先读取进程变量，其次 GOENV 或 APPDATA 下的 go/env，GOMODCACHE 还会回退到 GOPATH 的第一个目录。自定义 npmrc、pnpm 配置、项目路径及 WSL 内部目录未自动解析，可用指定目录补充本地路径。

Codex 探测 CODEX_HOME、用户 .codex、应用数据、OpenAI.Codex 包及部分 IDE 全局存储。分类根据路径段和扩展名判断，未知项单列。会话数量以 sessions、archived_sessions 下的 JSONL 文件数表示，不推断对话内容或关联关系。比较增长需目标日期前 24 小时窗口内有同范围扫描。

新增规则时补充隔离目录测试，执行 cargo test 和 pnpm test，核对未引入额外权限。
