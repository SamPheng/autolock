# AutoLock

基于 Rust 和原生 Win32 的 Windows 自动锁屏工具，界面简洁，常驻系统托盘，无额外运行时依赖。

## 功能特性

- **定时锁屏** — 自定义 1～999 分钟，到时自动锁定屏幕
- **系统托盘** — 关闭或最小化窗口后隐藏到托盘，双击托盘图标恢复
- **实时倒计时** — 显示剩余时间、进度条和百分比
- **解锁后重新计时** — 未手动停止时，解锁后按设定时长重新开始；手动停止后保持停止
- **启动即计时** — 程序启动后自动开始 25 分钟倒计时，无需手动操作

## 界面

使用 Windows 标准窗口、按钮、输入框和进度条，跟随系统字体与 DPI 设置，不使用独立 GUI 框架或自定义深色主题。

## 技术栈

| 项目 | 技术 |
|------|------|
| 语言 | Rust (Edition 2024) |
| GUI | 原生 Win32 窗口、控件与消息循环 |
| 系统托盘 | `Shell_NotifyIconW` |
| 平台 API | windows-sys 0.61 |
| 构建期资源 | winres 0.1（图标、版本信息、Common Controls v6 manifest） |

## 系统要求

- Windows 10/11
- Rust 稳定版（Edition 2024，不承诺最低支持版本）

## 安装

### 编译安装

```bash
git clone https://gitee.com/SamPheng/autolock.git
cd autolock
cargo build --release
```

生成的可执行文件位于 `target/release/autolock.exe`。

### 预编译版本

从 [Gitee Releases](https://gitee.com/SamPheng/autolock/releases) 下载。

## 使用方法

1. 启动程序，自动开始 25 分钟倒计时
2. 停止后可修改定时时长（1～999 分钟），点击「开始」按完整时长重新计时
3. 运行中可点击「停止」结束当前倒计时；再次开始不会从剩余时间继续
4. 关闭或最小化窗口后，程序隐藏到系统托盘并继续运行
5. 双击托盘图标，或右键选择「显示窗口」恢复界面
6. 右键托盘图标并选择「退出」关闭程序

程序本身不注册开机自启；如需登录后自动运行，请自行将其快捷方式加入 Windows 启动文件夹。

## 项目结构

```
autolock/
├── src/
│   ├── main.rs        # 入口与单实例生命周期
│   ├── app.rs         # 原生窗口、控件、消息循环、定时器 UI、系统托盘
│   ├── timer.rs       # 纯倒计时状态机与解锁重置规则
│   ├── platform.rs    # 锁屏触发、单实例、命名事件、会话通知与降级检测
│   └── icon.ico       # 应用图标
├── build.rs           # Windows 资源与应用 manifest 嵌入
└── Cargo.toml
```

## 开发与验证

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
cargo build --release
```

单元测试覆盖计时状态机、解锁规则和分钟输入解析。窗口显隐、托盘、真实锁屏/解锁和 DPI 仍需人工回归。

## 注意事项

- 仅支持 Windows 平台
- 不收集或上传数据，不包含网络请求

## 许可证

MIT License
