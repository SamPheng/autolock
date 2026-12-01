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

- **技术栈与版本**：Rust Edition 2024（需 1.85+，实测环境 1.94）。
  GUI `eframe` 0.33.3 / egui；系统托盘 `tray-icon` 0.22；
  Windows API `windows-sys` 0.61；图标 `image` 0.24（ico feature）；
  `raw-window-handle` 0.6.2；构建期资源嵌入 `winres` 0.1（build-dependencies）。
  **仅支持 Windows**，无跨平台目标。

- **目录与分层约定**（共 4 个源文件，职责严格分开）：
  - `src/main.rs` — 入口：窗口配置、视觉风格、托盘图标、字体加载
  - `src/app.rs` — GUI：倒计时显示、时间输入、操作按钮
  - `src/timer.rs` — 定时器：计时、回调、后台检查线程
  - `src/platform.rs` — 平台：锁屏触发、锁屏检测、会话监听、窗口恢复
  - **平台相关代码集中在 `platform.rs`**，不要在 `app.rs` 里直接调 Windows API。
  - `build.rs` 依赖 `src/icon.ico`，文件缺失会直接 panic，别删别改名。

- **项目特有的确认门（在通用清单之上追加）**：
  - 改动 `src/platform.rs` 的锁屏触发与窗口检测逻辑（`LockWorkStation`
    是动态解析的；`set_main_hwnd`、`hide_from_taskbar`、`minimize_to_tray`
    直接影响窗口可见性与托盘行为）
  - 改动 `build.rs` 的资源嵌入，或替换 `src/icon.ico`
  - 打 Release、推送 tag 到 Gitee

- **项目特有的合规/安全要求**：无。本地 Windows 桌面工具，代码中无网络请求，
  不收集或上传数据，不处理凭据与个人信息。

- **常用命令速查**（实测可用）：
  - 构建发布版：`cargo build --release` → 产物 `target/release/autolock.exe`
  - 开发运行：`cargo run`
  - 格式化：`cargo fmt`
  - 静态检查：`cargo clippy`
  - 测试：**当前无测试**（`src/` 内无 `#[test]` / `#[cfg(test)]`）【待确认：是否要补】

- **仓库与提交约定**：
  - 远程 `https://gitee.com/SamPheng/autolock`（Gitee，不是 GitHub），
    默认分支 **`master`**（不是 `main`）。
  - **提交信息沿用现有的自由中文描述风格**，不要引入约定式提交
    （Conventional Commits）。现有风格如"解决最小化之后双击打开慢的问题"、
    "修改窗口检测逻辑，不再依赖窗口标题来检测，修复最小化后无法显示窗口的错误"。
  - `.gitignore` 仅含 `/target`。

- **质量与构建现状（改代码前先知道）**：
  - **无 CI**（无 `.github/`、无 `.gitlab-ci.yml`）。
  - **无测试**、无 `rustfmt.toml` / `clippy.toml`，用默认规则。
  - release profile 开了 `lto` + `strip` + `opt-level = "z"` +
    `codegen-units = 1` + **`panic = "abort"`**——`panic = "abort"`
    意味着没有栈展开，**不要依赖 `catch_unwind` 做错误恢复**。
  - dev profile 为 `opt-level = 1`。
  - `.vscode/` 内有 lldb 调试配置与 `cargo build` 任务。

- **文档索引**：
  - `README.md` — 中文说明：功能特性、界面、技术栈、安装、项目结构
  - `README.en.md` — 英文版，与中文版逐节对应
  两份 README 已于 2026-10-08 一并修正技术栈表中过时的 "平台 API | winapi"
  （实际早已迁移到 `windows-sys` 0.61，见 commit 4b8ee1b）。改一份时记得同步另一份。
