# 验证清单

所有测试应在独立临时目录创建样本，禁止扫描或清理真实用户数据、真实 Codex 目录、Docker 数据或系统缓存。依赖安装与编译输出留在工程和构建工具各自的缓存中。

## 自动化

```powershell
pnpm install --frozen-lockfile
pnpm typecheck
pnpm lint
pnpm test
pnpm build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --manifest-path src-tauri/Cargo.toml --locked --all-targets -- -D warnings
cargo test --manifest-path src-tauri/Cargo.toml --locked
cargo test --manifest-path src-tauri/Cargo.toml --locked scanner::benchmark::ten_thousand_files -- --ignored --nocapture
```

- Vitest 与 jsdom 验证单位和使用率、只读提示、设置和扫描空状态、错误恢复与暂停取消、分类筛选、切换目录时隔离旧结果，以及异步概览响应顺序。
- Rust 验证 Windows 属性过滤、父路径和网络路径拒绝、中文长路径与空格、硬链接、只读文件、占用文件、可用时的符号链接、分页、取消后保留上次明细和汇总、规则解析、Codex 分类和数据库异常恢复。
- sandbox_providers 用当前测试程序启动清空环境的子进程，临时构造 .cargo、Codex、npm、Composer 和自定义 Go 缓存，验证从目录识别到分类入库和日期查询。provider_child 仅由此测试运行。
- 基准测试单独运行，在临时目录生成一万个 128 字节文件，双线程扫描。扫描耗时不包含样本构造和回收。进程 CPU 和工作集需在 Windows 上对测试进程另行采样，不能当作桌面端数据。

## 发布前手工验证

1. 在 Windows 10 22H2 和 Windows 11 的普通用户账户中分别解压便携版、安装和卸载 NSIS 版，确认 WebView2 缺失时有提示。检查不同缩放比例、深浅主题、窗口跨屏恢复。
2. 使用测试专用本地目录，放入小文件、稀疏文件、硬链接、指向测试目录的 Junction 和无权访问的子目录。验证链接不下钻、重复身份只统计一次、无法读取项计入跳过。云占位测试须在隔离的同步测试环境中验证无召回。
3. 扫描中暂停、恢复、取消。核对取消不写入完成汇总，重新扫描后检查分页、路径复制、打开目录、日期和分类过滤。
4. 模拟意外关闭后重新启动，检查任务恢复、偏好持久化、仅汇总持久化及清空记录。确认用户文件未变。
5. 核对三份发布文件、SHA-256 和标签版本。无授权不得推送、创建 Release 或签名。

早期阶段没有清理和迁移操作，相应执行计划、身份二次验证、清理确认、回滚及空间释放测试随对应阶段引入。
