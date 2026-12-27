# 架构与数据流

DevClean 是单进程 Tauri 2 应用，使用系统 WebView2。Vue Router 使用哈希路由。App.vue 负责导航、主题和全局任务栏，HomeView、ScanView、SettingsView 分别承载概览、扫描和偏好。Pinia store 管理唯一的运行中任务，离开页面不会中断。图表只在首页按需加载 ECharts 饼图和 SVG 渲染器。中文范围名称集中在 format.ts，完整多语言词典留待后续。

## 本地命令边界

- overview 在后台枚举可访问的本地盘符，返回用户可用容量、偏好和最近汇总。磁盘使用率基于当前用户配额，网络盘与无介质设备不计。扫描前记录系统盘可用字节数作为比较基线。变化可能来自其他程序。
- scan 接收 all、codex、dev 或 folder。仅 folder 接受路径。providers.rs 执行检测，platform.rs 验证路径、读取 Windows 属性和文件身份。只处理本地绝对目录。
- Tokio 阻塞线程执行枚举，显式深度优先栈上限 512，文件批次上限 256。Rayon 使用 1 到 8 个线程，单写入者用事务批量提交到 SQLite 临时表。没有无限制消息队列。进度快照约每 150 ms 刷新，前端每 200 ms 读取，暂停和取消在目录项间检查，无法抢占阻塞的系统调用。
- page 每次最多返回 100 行，按逻辑大小降序。前端虚拟滚动。reveal 只接受当前任务与行 ID，后端重新检查路径，通过 Windows Shell 的选择接口定位，不执行文件。
- save_settings 校验枚举和线程数。clear_history 仅清空本应用扫描记录。没有文件写入或删除命令供页面调用。

## 存储

database.rs 以 user_version 管理事务迁移，拒绝未知版本。scan_tasks 在启动时将未结束任务标记为 interrupted，保留 90 天内最后 100 次任务。scan_snapshots 保存汇总、根路径与分类，scan_entries 保存分类字节数。明细存放在独立连接的 TEMP 表，采用文件临时存储和有限页面缓存。上次成功任务在新任务成功替换或程序退出后失效。数据库空闲页由 SQLite 重用。清理、排除、迁移表仅预留结构。

后续增加 Provider 不应扩展 IPC 到任意命令。实际删除必须单独实现并审计安全引擎，不能把当前只读明细当作删除凭据。
