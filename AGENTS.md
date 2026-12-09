# 项目 AGENTS.md — autolock

<!-- 契约层来源（保留本行，便于以后核对同步）：
     通用契约源文件：E:/codes/VibeTemplate/01_通用元指令.md
     跨项目层：E:/codes/AGENTS.md（同源副本，本文件不重复其内容）
     同步日期：2026-12-01
     本文件只写 autolock 项目专属规则；通用契约由祖先层提供。 -->

> 确认门、不许假绿、数字与人名纪律、输出与汇报格式等通用契约，
> 由祖先层 `E:\codes\AGENTS.md` 提供，本文件不重复。
> 任务模板已打包为 vibe-templates 个人插件，安装后用 `/vt-*` 命令按名称调用，不依赖模板仓库的本机路径。

## 项目专属规则

- **技术栈与版本**：Rust Edition 2024（需 1.85+，实测环境 1.99.1）。
  GUI 为原生 Win32 窗口、控件和消息循环；系统托盘使用 `Shell_NotifyIconW`；
  Windows API `windows-sys` 0.61；构建期资源嵌入 `winres` 0.1（build-dependencies）。
  已移除 eframe/egui、tray-icon、image 和 raw-window-handle。
  **仅支持 Windows**，无跨平台目标。

- **目录与分层约定**（共 4 个源文件，职责严格分开）：
  - `src/main.rs` — 入口：单实例 mutex 生命周期、启动 `app::run()`
  - `src/app.rs` — 原生 GUI：窗口/控件、消息循环、倒计时显示、托盘与 DPI
  - `src/timer.rs` — 纯计时状态机：deadline、开始/停止/到期、解锁规则与单元测试
  - `src/platform.rs` — 非 GUI 系统集成：锁屏触发、单实例、命名事件、会话通知及降级检测
  - **窗口、控件和托盘等 GUI Win32 调用集中在 `app.rs`**；锁屏、单实例和会话等系统服务放在 `platform.rs`。
  - `build.rs` 依赖 `src/icon.ico`，文件缺失会直接 panic，别删别改名；manifest 也由 `build.rs` 内嵌。

- **项目特有的确认门（在通用清单之上追加）**：
  - 改动 `src/platform.rs` 的锁屏触发、单实例/命名事件与会话检测逻辑
    （`LockWorkStation` 是动态解析的）
  - 改动 `src/app.rs` 的 `hide_to_tray`、`show_from_tray`、`show_tray_menu`、
    `add_tray_icon` / `remove_tray_icon` 等直接影响窗口可见性与托盘行为的逻辑
  - 改动 `build.rs` 的资源/manifest 嵌入，或替换 `src/icon.ico`
  - 打 Release、推送 tag 到 Gitee

- **项目特有的合规/安全要求**：无。本地 Windows 桌面工具，代码中无网络请求，
  不收集或上传数据，不处理凭据与个人信息。

- **常用命令速查**（实测可用）：
  - 构建发布版：`cargo build --release` → 产物 `target/release/autolock.exe`
  - 开发运行：`cargo run`
  - 格式化：`cargo fmt`
  - 静态检查：`cargo clippy --all-targets`
  - 测试：`cargo test`（计时状态机、解锁规则和输入解析单元测试；无 UI 自动化集成测试）

- **仓库与提交约定**：
  - 远程 `https://gitee.com/SamPheng/autolock`（Gitee，不是 GitHub），
    默认分支 **`master`**（不是 `main`）。
  - **提交信息沿用现有的自由中文描述风格**，不要引入约定式提交
    （Conventional Commits）。现有风格如"解决最小化之后双击打开慢的问题"、
    "修改窗口检测逻辑，不再依赖窗口标题来检测，修复最小化后无法显示窗口的错误"。
  - `.gitignore` 仅含 `/target`。

- **质量与构建现状（改代码前先知道）**：
  - **无 CI**（无 `.github/`、无 `.gitlab-ci.yml`）。
  - 已有计时/输入单元测试，但无窗口、托盘、真实锁屏的自动化集成测试；
    无 `rustfmt.toml` / `clippy.toml`，用默认规则。
  - release profile 开了 `lto` + `strip` + `opt-level = "z"` +
    `codegen-units = 1` + **`panic = "abort"`**——`panic = "abort"`
    意味着没有栈展开，**不要依赖 `catch_unwind` 做错误恢复**。
  - dev profile 为 `opt-level = 1`。
  - `.vscode/` 内有 lldb 调试配置与 `cargo build` 任务。

- **文档索引**：
  - `README.md` — 中文说明：功能特性、界面、技术栈、安装、项目结构
  - `README.en.md` — 英文版，与中文版逐节对应
  两份 README 的技术栈、界面、项目结构和解锁规则已于 2026-12-09 随原生 Win32
  重制同步更新。改一份时记得同步另一份。
