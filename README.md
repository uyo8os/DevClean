# DevClean

面向 Windows 用户和开发者的本地磁盘空间分析工具。**v0.1.0 仅支持只读分析，不提供文件删除。** 不需要后台服务、云账号或管理员权限。

## 可以做什么

- 查看系统盘容量、已用和可用空间，比较与上次扫描之间的可用空间变化，浏览其他可访问的本地盘符。
- 综合扫描或分别检测 Codex 和开发缓存。Codex 专项分类统计历史与归档会话、日志、缓存、数据库和工作树等。开发环境覆盖 Go、Rust、Node.js、PHP、Python、Java、.NET 的常见位置。
- 输入完整目录或选择本地盘符。扫描可暂停、继续和取消，结果按大小或数量排序，支持按日期过滤、复制路径和在资源管理器中定位。
- 在设置中切换浅色、深色或跟随系统，调整线程数、清空应用内扫描记录。窗口尺寸和位置会在正常退出时保存。

## 实机截图

以下截图来自 Windows x64 便携版 v0.1.0。磁盘容量由本机实时读取，首次启动时还没有历史数据。

![浅色首页展示系统盘使用率、其他本地磁盘和首次扫描引导](docs/screenshots/home.jpg)

深色模式下可以调整扫描线程数，查看本地记录的保留期限及便携数据位置。

![深色设置页展示主题、扫描线程数和只读模式](docs/screenshots/settings-dark.jpg)

## 下载与使用

目标平台为 Windows 10 22H2 x64 和 Windows 11 x64。需要 [Microsoft Edge WebView2 Evergreen Runtime](https://developer.microsoft.com/microsoft-edge/webview2/)。无需安装 Node、Rust 或外部数据库。

发布后可在 [Releases](https://github.com/uyo8os/DevClean/releases) 下载。开发构建可在 [Actions](https://github.com/uyo8os/DevClean/actions) 中选择已成功的 Windows CI，登录 GitHub 后下载 DevClean-windows-x64 Artifact，保留期 7 天。没有成功运行或发布时不会有下载项。

1. 解压 Artifact，使用 PowerShell 的 Get-FileHash -Algorithm SHA256 对照 SHA256SUMS.txt。
2. 安装版运行名称以 setup.exe 结尾的程序，按提示为当前用户安装。缺少 WebView2 时安装器可能联网。未签名版本可能出现 SmartScreen 提醒，请先核对来源和校验值。
3. 便携版将 portable.zip 完整解压到可信、可写的目录，保留 portable.flag 并启动 DevClean.exe。偏好、窗口状态与汇总在同级 DevCleanData 中。系统临时文件和 WebView2 运行时缓存仍可能写入用户目录。
4. 点击“开始扫描”检测常见开发目录，或选择“指定目录”输入本机绝对路径。扫描只在主动操作后启动。

## 开发和自动构建

在配置好 Windows C++ Build Tools、SDK、Node.js 24、pnpm 11.25.0、Rust Stable MSVC 的环境中执行以下命令。

```powershell
pnpm install --frozen-lockfile
pnpm tauri dev
```

详见[开发教程](docs/DEVELOPMENT.md)和[验证清单](docs/TESTING.md)。在 GitHub 仓库启用 Actions，进入 Windows CI 或 Windows Release 并选择 Run workflow 即可构建，不需要额外服务器。手动运行仅生成 Artifact。正式发布需要仓库维护者推送与三处配置一致的版本标签。

## 常见问题

**为什么没有清理按钮？** 首版没有启用清理。占用空间并非可释放空间，删除开发依赖、数据库、会话或凭据可能造成数据丢失。请勿依据结果直接删除未知文件。

**为什么文件数和资源管理器不同？** 硬链接只计一次，链接、脱机文件、云占位与无权限项会跳过。应用可读取部分被占用文件的属性。磁盘分配不可用时显示横线。

**为什么看不到历史文件列表？** 保存的是汇总。新扫描成功或退出后旧明细失效，请重新扫描。历史不足时不会补造趋势数据。

**为什么未检测到某个工具？** 仅检测支持的环境变量、Go 配置和默认目录。若工具使用自定义路径，请用指定目录。WSL、Docker、清理、缓存迁移和完整历史对比不在本期范围内。

[架构](docs/ARCHITECTURE.md) · [规则](docs/RULES.md) · [隐私与风险](docs/SAFETY.md) · [进度](docs/PROGRESS.md) · [完整规划](docs/ROADMAP.md) · [版本记录](CHANGELOG.md)
