# DevClean 长期规划（需求基线，非已发布功能）

以第 29 节为里程碑，当前状态见 PROGRESS.md。第 31 节仅适用于首轮开发。

# DevClean — Windows 智能磁盘清理工具

## 1. 项目目标

请从零开始开发一款名为 DevClean 的 Windows 桌面磁盘清理工具。

项目定位为面向普通用户和软件开发者的轻量化、现代化、开源磁盘清理工具。

重点解决以下问题：

- Windows 系统盘空间不足。
- Codex 等 AI 编程工具长期使用产生大量数据。
- 软件开发过程中产生大量编译缓存和依赖缓存。
- Docker、WSL2 虚拟磁盘持续增长。
- 用户不知道哪些文件占用了大量磁盘空间。
- 传统清理工具无法有效识别开发环境缓存。
- 缓存清理后反复增长。
- 开发工具默认将缓存存储在 C 盘。

项目需要具备良好的扩展性、安全性、可维护性。

禁止只创建 UI 演示、静态页面、模拟扫描结果或者空壳项目。

所有已经交付的功能必须具备真实可用的后端实现。

---

## 2. 技术选型

严格使用以下技术栈。

### 后端

- Rust Stable
- Tauri 2.x
- Tokio
- Rayon
- windows-rs
- Serde
- rusqlite，启用 bundled
- tracing
- thiserror

### 前端

- Vue 3
- TypeScript
- Vite
- Vue Router
- Pinia
- Naive UI
- Tailwind CSS
- Lucide Vue Next
- ECharts，按需加载

### 工程化

- pnpm
- ESLint
- Prettier
- rustfmt
- Clippy
- GitHub Actions
- GitHub Releases

开发前检查上述依赖的官方文档和兼容性。

使用当前稳定且相互兼容的版本，不使用实验版本、
alpha、beta、rc 版本，除非确实没有稳定方案。

提交 Cargo.lock 和 pnpm-lock.yaml。

不要使用 Electron。
不要额外引入 Node.js 后端。
不要要求用户安装 Python、Java 或其他服务端运行环境。
不要使用外部数据库。
不要依赖云端服务。

---

## 3. 支持平台

第一阶段支持：

- Windows 10 22H2 x64
- Windows 11 x64

预留 Windows ARM64 支持能力。

支持：

- 便携版 EXE
- NSIS 安装版
- 高 DPI 显示
- 中文用户名
- 中文目录
- 带空格路径
- Windows 长路径
- 多磁盘分区
- 非管理员运行
- 浅色、深色、跟随系统主题

默认使用普通用户权限启动。

仅在确实需要管理员权限的操作中请求 UAC 提权。

不要求用户通过 Microsoft Store 安装程序。

检测 WebView2 环境，缺失时提供明确安装指引。

---

## 4. 软件界面设计

采用现代化 Windows 11 Fluent Design 风格。

参考以下软件的整体设计理念：

- Microsoft PC Manager
- Windows 11 设置
- WizTree
- TreeSize
- SpaceSniffer
- DevToys

保持原创设计。

### UI 要求

- 简洁、精致、专业。
- 左侧固定导航栏。
- 右侧功能内容区域。
- 支持导航栏收起。
- 圆角卡片。
- 轻量阴影。
- 统一图标体系。
- 合理的留白与间距。
- 清晰的信息层级。
- 蓝紫色作为默认主题色。
- 支持深色模式。
- 支持浅色模式。
- 支持跟随系统主题。
- 默认简体中文。
- 预留国际化能力。
- 支持窗口大小调整。
- 记住上次窗口大小和位置。
- 支持扫描进度、取消、错误提示。
- 大量文件列表使用虚拟滚动。

避免：

- 廉价渐变背景。
- 大面积高饱和颜色。
- 过度动画。
- 网页后台管理系统风格。
- 大量无意义的统计卡片。
- 使用 Emoji 代替正式图标。
- 使用虚假扫描进度。
- 使用虚假磁盘数据。

默认窗口尺寸建议为 1180 × 760。
最小窗口尺寸建议为 960 × 640。

---

## 5. 左侧导航菜单

设计以下一级功能：

1. 首页概览
2. 智能清理
3. AI 专项清理
4. 开发环境清理
5. 磁盘空间分析
6. 大文件管理
7. 重复文件分析
8. Docker 与 WSL
9. 缓存迁移
10. 空间变化追踪
11. 清理记录
12. 设置

导航菜单按照功能进行合理分组。

未完成功能不得伪装成已经可用。
可以暂时隐藏尚未实现的页面。

---

## 6. 首页概览

首页展示真实的系统磁盘信息。

包括：

- 系统盘总容量
- 已使用空间
- 剩余空间
- 空间使用百分比
- 所有磁盘分区
- 上次扫描时间
- 上次清理时间
- 历史累计实际释放空间
- 最近磁盘空间变化
- 占用空间最大的目录
- 一键开始扫描

磁盘使用情况使用环形图或横向分段进度条。

不同类型文件采用不同颜色。

首次运行且没有扫描数据时，展示空状态和扫描引导。

禁止使用模拟数据填充首页。

---

## 7. 智能清理

支持以下功能：

- 快速扫描
- 深度扫描
- 自定义扫描
- 暂停扫描
- 继续扫描
- 取消扫描
- 分类展示
- 按大小排序
- 按文件数量排序
- 展开查看文件明细
- 打开文件所在目录
- 排除指定文件
- 排除指定目录
- 清理前确认
- 清理结果报告

扫描结果必须显示：

- 分类名称
- 文件路径
- 文件数量
- 逻辑大小
- 磁盘实际占用空间，能够获取时展示
- 预计可释放空间
- 最后修改时间
- 风险等级
- 清理后可能产生的影响
- 是否需要管理员权限

支持按风险等级筛选。

---

## 8. Windows 系统专项清理

实现以下扫描分类：

### 临时文件

- 当前用户 TEMP
- 系统 TEMP
- 过期安装临时文件
- 应用程序临时文件

### 系统日志

- Windows 错误报告
- Windows 崩溃转储
- Minidump
- 应用崩溃转储
- 已确认可处理的过期日志

### 系统缓存

- 缩略图缓存
- DirectX Shader Cache
- NVIDIA Shader Cache
- AMD Shader Cache
- Intel Shader Cache
- Windows 更新缓存
- Delivery Optimization 缓存
- Microsoft Store 缓存
- 回收站

### 高级系统清理

- Windows.old
- Windows 组件存储分析
- 休眠文件占用分析
- 系统还原点占用分析

高级系统功能优先调用微软官方支持的维护接口。

禁止直接递归删除以下目录或文件：

- Windows
- System32
- WinSxS
- Installer
- DriverStore
- Program Files
- ProgramData 根目录
- pagefile.sys
- hiberfil.sys

不得自动关闭休眠、虚拟内存、系统还原等系统功能。

不得提供所谓注册表垃圾一键清理。

无法确认安全性的项目仅提供空间分析。

---

## 9. AI 编程工具专项清理

这是本项目的核心特色功能之一。

### 9.1 OpenAI Codex

重点支持：

- Codex CLI
- Codex Windows 桌面端
- Codex IDE 扩展
- WSL 环境中的 Codex

实现自动检测：

- CODEX_HOME 环境变量
- 默认用户目录下的 .codex
- Windows 应用数据目录
- 不同安装方式产生的实际数据目录

扫描并分类识别实际存在的内容：

- sessions
- archived_sessions
- log
- tmp
- history.jsonl
- shell_snapshots
- 缓存目录
- 临时工作目录
- 桌面端应用缓存
- Code Cache
- GPUCache
- 崩溃报告
- 日志文件
- SQLite 数据库及相关文件
- Git worktree 占用
- 其他已确认用途的数据

不要假设所有版本都有相同的目录结构。

实现独立的 Codex 空间分析页面。

展示：

- Codex 总占用空间
- 历史会话数量
- 历史会话占用空间
- 归档会话占用空间
- 日志占用空间
- 临时文件占用空间
- 数据库占用空间
- 缓存占用空间
- 最近 7 天增长空间
- 最近 30 天增长空间
- 占用空间最大的文件

支持按时间筛选：

- 7 天以前
- 15 天以前
- 30 天以前
- 60 天以前
- 90 天以前
- 180 天以前
- 自定义日期

Codex 清理安全要求：

- 禁止删除 auth.json。
- 禁止删除 config.toml。
- 禁止删除账号登录信息。
- 禁止直接删除 SQLite 数据库。
- 禁止单独删除 SQLite WAL、SHM 文件。
- 禁止直接删除整个 .codex 目录。
- 禁止删除正在使用的会话。
- 禁止删除当前工作目录。
- 禁止自动删除 Git worktree。
- 历史会话默认不勾选。
- 归档会话默认不勾选。
- 无法确认关联关系的会话仅允许分析。
- 优先使用官方提供的管理能力。
- 不读取或展示用户对话正文。
- 不记录用户的 API Key、Token 或登录凭据。

如无法安全清理某个版本的数据，
必须提供只读分析和打开目录功能。

### 9.2 其他 AI 工具

通过独立 Provider 模块逐步支持：

- Claude Code
- Cursor
- Windsurf
- GitHub Copilot
- Gemini CLI
- OpenCode
- Ollama
- LM Studio

对于本地大模型文件，仅展示占用空间，
默认禁止删除模型和用户配置。

---

## 10. 开发环境专项清理

自动检测已安装的开发环境。

优先通过开发工具官方提供的查询命令、
环境变量和配置文件获取真实目录。

禁止仅依赖硬编码路径。

### Go

- Build Cache
- Module Cache
- Test Cache
- 过期工具链占用分析
- GOPATH 占用分析

使用 go env 等官方方式获取实际位置。

### Rust

- Cargo Registry
- Cargo Git Cache
- Cargo 下载缓存
- 项目 target 目录
- Rustup 工具链占用分析

禁止直接删除整个 .cargo 或 .rustup。

### Node.js

- npm Cache
- pnpm Store
- yarn Cache
- npx Cache
- Corepack Cache
- node_modules
- Vite Cache
- Next.js Cache
- Nuxt Cache
- Electron Cache
- Electron Builder Cache
- Playwright Browser Cache
- Puppeteer Cache
- Cypress Cache

### PHP

- Composer Cache
- Laravel 缓存占用分析
- vendor 目录占用分析

### Python

- pip Cache
- uv Cache
- __pycache__
- Conda Cache
- Poetry Cache
- 虚拟环境占用分析

### Java

- Maven Cache
- Gradle Cache
- Android Studio Cache
- Android SDK 占用分析

### .NET

- NuGet Cache
- NuGet HTTP Cache
- bin
- obj
- Visual Studio Cache

### C/C++

- CMake Cache
- 构建中间产物
- Visual Studio 编译缓存

### Git

- Git 仓库空间分析
- Git LFS 缓存分析
- Git worktree 分析

禁止直接删除 .git 目录、
Git 对象、未提交代码和用户源码。

项目依赖目录及构建目录需要单独分组。

node_modules、vendor、target、bin、obj 等目录
必须结合项目类型、项目标识文件和上下文进行识别。

禁止仅凭目录名称执行删除。

项目依赖目录默认不勾选。

不得自动执行来自不可信项目的脚本。

---

## 11. 浏览器专项清理

支持：

- Google Chrome
- Microsoft Edge
- Mozilla Firefox
- Brave
- Chromium

支持多个用户配置目录。

可以扫描：

- Cache
- Code Cache
- GPUCache
- ShaderCache
- 崩溃日志

默认禁止删除：

- Cookie
- 保存的密码
- 登录状态
- 书签
- 浏览历史
- 自动填充数据
- 扩展配置
- Local Storage
- IndexedDB
- 用户配置文件

浏览器正在运行时跳过无法安全处理的缓存。

禁止强制关闭浏览器。

---

## 12. Docker 专项管理

自动检测 Docker Desktop 和 Docker Engine。

通过 Docker 官方 CLI 或 API 获取信息。

展示：

- Docker 总占用空间
- 镜像数量
- 容器数量
- 运行中容器
- 已停止容器
- 构建缓存
- BuildKit 缓存
- 数据卷
- 虚拟磁盘文件占用
- Docker 可回收空间

参考 docker system df -v 的真实统计。

支持单独管理：

- 无用构建缓存
- 悬空镜像
- 已停止容器
- 未使用镜像

安全要求：

- 禁止自动删除数据卷。
- 禁止删除运行中的容器。
- 禁止直接删除 Docker 数据目录。
- 禁止直接删除 Docker 虚拟磁盘。
- 禁止默认执行 docker system prune -a。
- 不得将所有未使用镜像视为垃圾。
- 清理前展示涉及的实际对象。
- 对可能删除容器可写层数据的操作进行明确警告。
- 必须由用户单独确认。

分别展示 Docker 内部可回收空间和
Windows 宿主机实际释放空间。

不得混淆两者。

---

## 13. WSL2 专项管理

自动识别：

- 已安装的 WSL 发行版
- 默认发行版
- 运行状态
- 虚拟磁盘位置
- VHDX 文件大小
- 虚拟磁盘实际占用空间
- Linux 内部磁盘使用情况

支持 Ubuntu、Debian 等常见发行版。

分析：

- APT 缓存
- Linux 临时文件
- Linux 日志
- Linux 开发缓存
- WSL 内部 Codex 数据
- WSL 内部 Docker 数据

支持在满足官方要求时提供虚拟磁盘压缩功能。

虚拟磁盘压缩属于高级维护操作。

必须：

- 检查系统版本和支持能力。
- 检查相关发行版运行状态。
- 明确提示影响。
- 检查磁盘状态。
- 要求用户单独确认。
- 使用微软官方支持的方式。
- 提供备份和恢复说明。

禁止自动关闭 WSL。
禁止自动注销发行版。
禁止删除 ext4.vhdx。
禁止直接操作正在使用的虚拟磁盘。
禁止将虚拟磁盘内部剩余空间直接计算为可释放空间。

---

## 14. 磁盘空间分析

参考 WizTree 和 TreeSize 的功能理念。

支持：

- 全磁盘扫描
- 指定目录扫描
- 目录树
- 文件列表
- 文件类型统计
- 文件扩展名统计
- 占用空间排行
- 文件数量排行
- 树状矩形图 Treemap
- 点击下钻
- 返回上级目录
- 打开文件所在目录
- 复制完整路径
- 按名称搜索
- 按时间筛选
- 按文件大小筛选
- 导出 CSV 和 JSON

扫描时区分：

- 文件逻辑大小
- 磁盘实际分配大小
- 预计可释放空间

正确处理：

- NTFS 硬链接
- 稀疏文件
- 压缩文件
- 符号链接
- Junction
- Reparse Point
- OneDrive 云端占位文件
- 无权限目录
- 正在使用的文件

避免重复统计硬链接。

默认不跟随符号链接和目录联接。

不得因为扫描触发云端占位文件下载。

第一阶段使用可靠的 Windows 文件枚举方式。

后续可增加独立的 NTFS 高性能扫描后端，
研究使用微软公开支持的文件系统接口，
并保留普通扫描作为兼容方案。

不允许为了性能牺牲扫描正确性。

---

## 15. 大文件管理

支持快速查找：

- 大于 100 MB
- 大于 500 MB
- 大于 1 GB
- 大于 5 GB
- 大于 10 GB
- 自定义大小

支持分类：

- 视频
- 图片
- 压缩包
- 安装包
- ISO 镜像
- 虚拟磁盘
- 数据库
- 日志
- 编译产物
- 其他文件

支持按占用空间、修改时间、文件类型排序。

默认仅分析，不自动选择任何用户文件。

支持打开目录、查看属性和移入回收站。

---

## 16. 重复文件分析

采用分阶段检测：

1. 按文件大小分组。
2. 排除同一文件的硬链接。
3. 对候选文件进行快速内容采样。
4. 对候选文件进行完整内容哈希。
5. 删除前进行逐字节校验。
6. 再次确认文件身份和修改状态。

可以使用 BLAKE3 进行文件内容哈希。

不得仅凭文件名或文件大小判断重复。

默认不自动选择需要删除的文件。

对于系统文件、开发依赖、数据库、
虚拟磁盘以及应用数据目录，
默认排除重复文件清理。

必须至少保留一份经过验证的文件。

---

## 17. 缓存迁移功能

这是项目的核心特色功能之一。

允许用户将开发缓存从 C 盘迁移到 D 盘或其他磁盘。

计划支持：

- Codex CODEX_HOME
- Go GOCACHE
- Go GOMODCACHE
- npm Cache
- pnpm Store
- yarn Cache
- Composer Cache
- Cargo Cache
- pip Cache
- NuGet Cache
- Playwright Browser Cache

示例目标目录：

D:\DevCache\Codex
D:\DevCache\Go\build
D:\DevCache\Go\mod
D:\DevCache\npm
D:\DevCache\pnpm
D:\DevCache\Composer
D:\DevCache\Cargo

迁移流程：

1. 检测当前缓存位置。
2. 检查目标目录。
3. 检查目标磁盘剩余空间。
4. 检查相关程序是否正在使用。
5. 备份原始配置。
6. 复制文件到目标位置。
7. 验证文件完整性、权限和数量。
8. 更新官方支持的配置或环境变量。
9. 验证新配置是否生效。
10. 保留原始数据等待用户确认。
11. 支持回滚。
12. 用户确认后才允许处理原始数据。

优先使用官方支持的配置方式。

禁止默认使用符号链接或 Junction 强行迁移。

如果某个程序或版本无法可靠确认迁移支持能力，
仅提供分析和迁移说明。

迁移包含凭据的数据时，必须保留安全访问权限。

迁移失败不得破坏原始环境。

迁移任务需要支持异常退出恢复。

---

## 18. 磁盘空间变化追踪

使用 SQLite 保存扫描快照。

支持：

- 今日空间变化
- 最近 7 天变化
- 最近 30 天变化
- 自定义日期对比
- 两次扫描结果对比
- 新增目录
- 新增文件
- 已删除文件
- 文件大小变化
- 空间增长最快的目录
- 空间增长最快的软件
- 缓存增长趋势

重点展示：

- Codex 数据增长
- Docker 数据增长
- WSL 虚拟磁盘增长
- Go 编译缓存增长
- npm 缓存增长
- Windows 临时文件增长

首次扫描作为基准快照。

没有足够历史数据时显示暂无数据。

不得使用模拟趋势数据。

默认仅在用户主动扫描时记录快照。

允许用户选择启用定时扫描。

默认不创建后台常驻服务。

提供历史数据保留策略和数据库空间管理，
避免本软件自身占用大量 C 盘空间。

---

## 19. 清理安全机制

安全性属于项目最高优先级。

定义四个风险等级：

Safe
- 已确认用途的过期临时文件。
- 已确认可以清理的过期日志。

Rebuildable
- 可重新生成的编译缓存。
- 可重新下载的依赖缓存。
- 清理后可能需要重新构建或下载。

Caution
- 历史会话。
- 项目依赖目录。
- Docker 镜像。
- 已停止容器。
- 用户选择的大文件。

Protected
- 用户源码。
- 登录凭据。
- 密钥。
- 配置文件。
- 数据库。
- Docker 数据卷。
- WSL 虚拟磁盘。
- 系统关键组件。

默认仅勾选 Safe。

所有删除操作必须经过统一安全引擎。

必须实现：

- 路径规范化。
- 允许目录范围检查。
- 受保护路径检查。
- 文件身份检查。
- 符号链接检查。
- Junction 检查。
- Reparse Point 检查。
- 硬链接检查。
- 文件占用检查。
- 最后修改时间检查。
- 删除前二次验证。
- 防止扫描与删除之间发生路径替换。
- 防止目录逃逸。
- 防止重复删除。
- 防止同一空间重复计算。
- 清理前生成不可随意修改的执行计划。
- 清理失败时提供明确原因。

禁止前端直接传入任意路径要求 Rust 后端删除。

前端仅传递由后端生成的扫描结果 ID、
清理计划 ID 和用户选择。

后端重新验证清理目标。

不得通过拼接 Shell 字符串执行用户输入。

不得通过获取所有权、修改系统 ACL、
强制结束进程等方式绕过文件保护。

对于无法可靠验证安全性的操作必须跳过。

禁止实现任意命令执行接口。

禁止实现不受限制的文件删除接口。

---

## 20. 清理记录与恢复

记录每次清理：

- 清理时间
- 清理分类
- 文件数量
- 成功数量
- 失败数量
- 跳过数量
- 清理前磁盘空间
- 清理后磁盘空间
- 预计释放空间
- 实际磁盘可用空间变化
- 错误原因

支持导出清理报告。

对于用户文件优先使用 Windows 回收站。

明确区分：

- 移入回收站
- 永久删除
- 官方工具清理
- 缓存迁移

不得将移入同一磁盘回收站的文件视为已释放空间。

不可恢复的操作必须明确提示。

不要向用户承诺所有操作均可恢复。

---

## 21. 扫描引擎性能要求

核心扫描逻辑必须由 Rust 实现。

禁止使用 JavaScript 遍历整个磁盘。

要求：

- 后台异步扫描。
- 有界并发。
- 可配置扫描线程数量。
- 支持取消。
- 支持暂停和恢复。
- 支持分批返回结果。
- 使用有界队列。
- 避免内存无限增长。
- 避免每个文件发送一次 IPC。
- 避免一次性向前端传递全部文件。
- 前端使用分页和虚拟滚动。
- 根据磁盘类型合理限制并发。
- 扫描过程中窗口保持响应。
- 扫描失败不影响其他模块。
- 无权限目录跳过并计数。

扫描进度建议每 100～250 毫秒批量更新。

如果无法准确预估总文件数，
显示已扫描文件数、已扫描大小、扫描速度、
当前目录和耗时，不得伪造进度百分比。

提供性能基准测试。

记录：

- 扫描耗时
- 峰值内存
- CPU 使用情况
- 文件处理速度
- IPC 消息数量

性能目标需要通过实际测试验证。

---

## 22. 清理规则系统

采用 Provider + 声明式规则架构。

每个软件或开发环境使用独立 Provider。

建议提供统一接口：

- detect
- scan
- estimate
- validate
- build_plan
- execute
- report

简单文件缓存通过 JSON 或 TOML 规则定义。

复杂逻辑由 Rust Provider 实现。

每条规则包含：

- 唯一 ID
- 名称
- 描述
- 分类
- 支持平台
- 检测条件
- 允许扫描的目录
- 文件匹配条件
- 排除条件
- 最小文件年龄
- 风险等级
- 默认勾选状态
- 清理方式
- 清理影响说明

规则文件不得支持任意 Shell 命令。

规则不得绕过统一安全引擎。

规则必须进行 Schema 校验。

第一阶段使用随程序发布的内置规则。

禁止未经验证的远程规则直接获得文件删除能力。

---

## 23. SQLite 数据库

使用 rusqlite 和 bundled SQLite。

至少设计以下数据表：

- app_settings
- scan_tasks
- scan_snapshots
- scan_entries
- cleanup_plans
- cleanup_history
- cleanup_history_items
- excluded_paths
- migration_tasks
- schema_version

要求：

- 支持数据库版本迁移。
- 使用事务。
- 使用参数化 SQL。
- 合理建立索引。
- 支持批量插入。
- 限制历史数据保留时间。
- 支持清除历史记录。
- 支持失败任务恢复。
- 避免长期保存无意义的逐文件数据。
- 不存储文件正文。
- 不存储凭据。
- 不存储 AI 对话正文。

---

## 24. 项目目录结构

采用清晰的模块化架构。

建议目录：

DevClean/
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
├── src/
│   ├── api/
│   ├── assets/
│   ├── components/
│   ├── composables/
│   ├── layouts/
│   ├── views/
│   ├── stores/
│   ├── router/
│   ├── types/
│   ├── utils/
│   ├── styles/
│   ├── App.vue
│   └── main.ts
├── src-tauri/
│   ├── capabilities/
│   ├── icons/
│   ├── src/
│   │   ├── commands/
│   │   ├── scanner/
│   │   ├── cleaner/
│   │   ├── analyzer/
│   │   ├── providers/
│   │   │   ├── ai/
│   │   │   ├── developer/
│   │   │   ├── browser/
│   │   │   ├── system/
│   │   │   ├── docker/
│   │   │   └── wsl/
│   │   ├── migration/
│   │   ├── snapshot/
│   │   ├── database/
│   │   ├── safety/
│   │   ├── platform/
│   │   │   └── windows/
│   │   ├── models/
│   │   ├── services/
│   │   ├── events/
│   │   ├── errors/
│   │   ├── lib.rs
│   │   └── main.rs
│   ├── tests/
│   ├── Cargo.toml
│   ├── Cargo.lock
│   └── tauri.conf.json
├── rules/
│   ├── ai/
│   ├── developer/
│   ├── browser/
│   └── system/
├── docs/
│   ├── ARCHITECTURE.md
│   ├── DEVELOPMENT.md
│   ├── SAFETY.md
│   ├── RULES.md
│   ├── ROADMAP.md
│   └── TESTING.md
├── AGENTS.md
├── README.md
├── CHANGELOG.md
├── package.json
├── pnpm-lock.yaml
└── .gitignore

允许根据实际工程需要调整目录结构，
但必须保持清晰的模块边界。

禁止将所有后端逻辑堆放在 main.rs 或 lib.rs。

禁止将所有页面逻辑堆放在 App.vue。

---

## 25. GitHub Actions 自动构建

必须使用 GitHub Actions 完成 Windows 自动构建。

不要求本地安装完整 Windows 构建环境。

创建两个 Workflow。

### .github/workflows/ci.yml

触发条件：

- push
- pull_request
- workflow_dispatch

运行环境：

- windows-2022 或经过验证的兼容 Windows Runner

执行：

1. Checkout 仓库。
2. 安装稳定版 Node.js LTS。
3. 安装项目指定的 pnpm。
4. 安装 Rust Stable MSVC 工具链。
5. 安装 rustfmt 和 Clippy。
6. 配置 pnpm 缓存。
7. 配置 Rust 编译缓存。
8. pnpm install --frozen-lockfile。
9. 前端 TypeScript 类型检查。
10. 前端 ESLint。
11. 前端单元测试。
12. 前端生产构建。
13. cargo fmt --check。
14. cargo clippy。
15. cargo test。
16. Tauri Windows Release 构建。
17. 上传可测试的构建产物。

CI 构建产物保留 7 天。

配置 concurrency，
自动取消同一分支已经过时的运行任务。

合理使用缓存减少 Actions 消耗。

避免重复编译和无意义的工作流触发。

### .github/workflows/release.yml

触发条件：

- 推送符合 vX.Y.Z 格式的 Git Tag
- 支持手动触发构建

执行正式 Release 构建。

生成：

DevClean-v1.0.0-windows-x64-portable.zip
DevClean-v1.0.0-windows-x64-setup.exe
SHA256SUMS.txt

版本号必须自动读取和验证，
避免 Cargo.toml、package.json、
tauri.conf.json 和 Git Tag 不一致。

自动创建 GitHub Release。
自动上传构建产物。
自动生成对应文件校验值。
支持根据 CHANGELOG 生成发布说明。

普通分支的手动构建默认只上传 Artifact，
不得意外发布正式版本。

使用最小化 GitHub Token 权限。

第三方 Actions 使用经过验证的版本，
优先固定到完整提交 SHA。

不得要求我提供额外服务器。

没有代码签名证书时允许生成未签名版本，
同时在文档中说明 Windows SmartScreen 提示。

不得伪造代码签名。

---

## 26. 程序隐私与安全

本项目默认完全离线运行。

禁止：

- 用户行为追踪。
- 遥测。
- 上传磁盘目录。
- 上传文件信息。
- 上传用户日志。
- 上传 AI 会话。
- 隐藏网络请求。
- 广告。
- 捆绑安装。
- 默认开机自启动。
- 强制后台常驻。
- 未经用户授权自动清理。

Tauri 使用最小权限配置。

配置合理的 CSP。

禁止向 WebView 暴露通用 Shell 执行权限。

禁止加载不可信远程网页。

日志必须脱敏，设置日志大小和自动轮转限制。

程序设置和数据默认存储在合理的用户数据目录。

支持便携模式。

如后续增加自动更新功能，
必须使用签名验证，并允许用户关闭。

---

## 27. 测试要求

必须编写真实自动化测试。

包括：

### Rust 单元测试

- 路径规范化
- 规则解析
- 风险等级判断
- 受保护目录判断
- 扫描统计
- 文件去重
- 磁盘空间计算
- 清理计划验证
- SQLite 数据迁移
- 缓存迁移回滚

### Windows 集成测试

- 中文路径
- 空格路径
- 超长路径
- 符号链接
- Junction
- 硬链接
- 只读文件
- 被占用文件
- 权限不足
- 扫描后路径发生变化
- 扫描中途取消
- 任务异常退出
- 清理后空间统计

### 前端测试

- 页面渲染
- 扫描状态处理
- 分类选择
- 风险提示
- 错误状态
- 空状态
- 清理确认
- 数据格式化

测试只能使用测试程序自行创建的隔离临时目录。

禁止测试代码清理真实用户目录、
真实 Codex 数据、真实 Docker 数据、
真实 Windows 系统缓存。

无法在当前开发环境执行的 Windows 测试，
通过 GitHub Actions 完成。

不得将未执行的测试描述为通过。

---

## 28. 文档要求

创建完整简体中文文档。

README.md 包含：

- 项目介绍
- 功能列表
- 软件截图
- 支持系统
- 下载方式
- 安装方式
- 便携版使用方式
- 本地开发教程
- GitHub Actions 构建教程
- 清理风险说明
- 常见问题

同时创建：

- AGENTS.md
- CHANGELOG.md
- docs/ARCHITECTURE.md
- docs/DEVELOPMENT.md
- docs/SAFETY.md
- docs/RULES.md
- docs/ROADMAP.md
- docs/TESTING.md

未完成的功能必须如实标记。

不得伪造软件截图或测试结果。

---

## 29. 开发阶段规划

请按照以下阶段逐步实施。

### 第一阶段 v0.1.0

- 初始化完整项目。
- 完成基础架构。
- 完成现代化 UI 框架。
- 完成首页。
- 完成真实磁盘信息获取。
- 完成通用扫描引擎。
- 完成只读 Codex 专项扫描。
- 完成只读开发环境缓存扫描。
- 完成扫描进度和取消功能。
- 完成 SQLite 基础设施。
- 完成设置页面。
- 完成 GitHub Actions。
- 完成 Windows 便携版和安装版构建配置。

第一阶段禁止启用真实删除功能。

### 第二阶段 v0.2.0

- 统一清理安全引擎。
- 执行计划。
- 清理前预览。
- 临时文件清理。
- 经过验证的日志清理。
- 开发环境缓存清理。
- 清理记录。
- 安全性测试。

### 第三阶段 v0.3.0

- Windows 系统专项清理。
- 浏览器专项清理。
- 更多 AI 工具支持。
- 更多开发环境支持。

### 第四阶段 v0.4.0

- 磁盘空间分析。
- 目录树。
- Treemap。
- 大文件管理。
- 重复文件分析。

### 第五阶段 v0.5.0

- Docker 专项管理。
- WSL2 专项管理。
- 虚拟磁盘分析。

### 第六阶段 v0.6.0

- 磁盘空间快照。
- 历史趋势。
- 空间增长追踪。
- 目录变化对比。

### 第七阶段 v0.7.0

- 缓存迁移。
- 迁移验证。
- 原始配置备份。
- 异常恢复。
- 回滚功能。

### 第八阶段 v1.0.0

- 完整安全审计。
- 性能优化。
- 内存优化。
- UI 细节优化。
- 完整测试。
- 正式发布。

---

## 30. Codex 工作要求

请将本提示词作为项目长期开发规范。

开始开发前：

1. 检查当前仓库结构。
2. 判断是否为空仓库。
3. 检查现有代码和配置。
4. 检查当前开发环境。
5. 核实技术依赖兼容性。
6. 将长期开发规范整理到 AGENTS.md。
7. 将完整功能规划整理到 ROADMAP.md。
8. 建立任务进度记录。
9. 创建必要的项目文档。
10. 开始实际编码。

执行要求：

- 不要只提供开发建议。
- 不要只生成开发计划。
- 不要只提供代码片段。
- 直接在当前仓库创建和修改文件。
- 不要擅自更换技术栈。
- 不要删除与当前任务无关的文件。
- 不要擅自重置 Git 工作区。
- 保留用户已有修改。
- 不要使用大量 TODO 代替实现。
- 不要为了通过测试删除测试。
- 不要通过关闭类型检查解决错误。
- 不要通过禁用安全机制解决问题。
- 不要伪造测试结果。
- 不要伪造 Windows 构建结果。
- 不要在没有授权的情况下推送到远程仓库。

每完成一个阶段：

1. 执行代码格式化。
2. 执行类型检查。
3. 执行可用的自动化测试。
4. 检查编译错误。
5. 修复发现的问题。
6. 更新开发进度文档。
7. 更新 CHANGELOG.md。
8. 汇总已经实现的功能。
9. 说明尚未完成的功能。
10. 说明需要 Windows 环境验证的内容。

如果当前环境缺少 Rust、Node.js 或 Windows SDK，
继续完成不依赖这些环境的开发工作，
并配置 GitHub Actions 进行真实构建验证。

不要因为本地缺少 Windows 构建环境就停止开发。

---

## 31. 本次立即执行的任务

现在开始执行第一阶段 v0.1.0。

请完整完成第一阶段的实际代码开发。

重点保证：

1. 项目具备真实可运行的桌面程序架构。
2. UI 具有正式发布软件的完成度。
3. Windows 磁盘信息来自真实系统接口。
4. Codex 专项扫描能够识别实际数据目录。
5. Go、Rust、Node.js、PHP 等开发缓存能够真实扫描。
6. 扫描过程不会阻塞 UI。
7. 可以取消扫描。
8. 扫描结果能够展示完整路径与占用空间。
9. GitHub Actions 可以自动构建 Windows x64 程序。
10. 可以通过 Actions 下载便携版和安装版。
11. 第一阶段不具备任何实际文件删除能力。
12. 为后续全部功能保留合理的扩展架构。

请自主完成第一阶段，不需要每创建一个文件就询问我。

遇到普通编译错误、依赖问题、类型错误时，
自行排查并修复。

只有遇到必须由我决定的重大架构变更、
授权问题或者不可逆操作时才询问我。

现在开始执行。
