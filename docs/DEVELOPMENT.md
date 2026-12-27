# 开发与构建

使用 Windows x64、Visual Studio Build Tools 的 C++ 桌面工作负载、Windows SDK、WebView2、Rust Stable MSVC、Node.js 24 和 package.json 指定的 pnpm。仅运行成品不需要 Rust 或 Node。

```powershell
rustup default stable-x86_64-pc-windows-msvc
rustup component add rustfmt clippy
npm install -g pnpm@11.25.0
pnpm install --frozen-lockfile
pnpm tauri dev
```

单独运行 Vite 只有页面环境，没有原生 IPC。首次 Cargo 构建和 NSIS 工具下载需联网。构建前执行 TESTING.md 的检查。

```powershell
pnpm typecheck
pnpm tauri build --bundles nsis -- --locked
./scripts/package.ps1
./scripts/verify-package.ps1
```

发布前同步 package.json、src-tauri/Cargo.toml、tauri.conf.json 和锁文件，CHANGELOG.md 第一条二级标题以 vX.Y.Z 加空格开头。Tauri 打包前自动运行 Vite 生产构建。打包脚本检查三处版本和触发标签，验证脚本核对 SHA-256、ZIP 文件清单、便携标记和两个 EXE 与原始构建产物的一致性。两个工作流都在 windows-2022 上校验并打包。仅匹配版本标签推送的 publish 作业有 contents:write 权限，手动运行不会创建 Release。

## 兼容性依据

- [Tauri Windows 前置条件](https://v2.tauri.app/start/prerequisites/) 与 [NSIS 和 WebView2](https://v2.tauri.app/distribute/windows-installer/)
- [Node 与 Vite](https://vite.dev/guide/)、[pnpm](https://pnpm.io/installation)、[Vue](https://vuejs.org/guide/quick-start)、[Router](https://router.vuejs.org/installation.html)、[Pinia](https://pinia.vuejs.org/getting-started.html)、[Naive UI](https://www.naiveui.com/)、[Tailwind Vite](https://tailwindcss.com/docs/installation/using-vite)、[Lucide Vue Next](https://lucide.dev/guide/packages/lucide-vue-next)、[ECharts 模块](https://echarts.apache.org/handbook/en/basics/import/)
- [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/)、[windows](https://docs.rs/windows/latest/windows/)、[Tokio](https://docs.rs/tokio/latest/tokio/)、[Rayon](https://docs.rs/rayon/latest/rayon/)、[Serde](https://serde.rs/)、[tracing](https://docs.rs/tracing/latest/tracing/)、[thiserror](https://docs.rs/thiserror/latest/thiserror/)
- [文件属性](https://learn.microsoft.com/en-us/windows/win32/fileio/file-attribute-constants) 和 [分配大小](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_standard_info)

按需求保留 lucide-vue-next，该包已标记弃用。升级时需复核图标包与 TypeScript 工具的兼容性，避免直接更新锁文件。
