# AutoLock

A Windows auto-screen-lock tool built with Rust and native Win32. It has a small standard interface, stays in the system tray, and requires no additional runtime.

## Features

- **Timed Lock** — Choose 1–999 minutes and lock the screen when the countdown expires
- **System Tray** — Close or minimize the window to the tray; double-click the tray icon to restore
- **Live Countdown** — Shows remaining time, a progress bar, and percentage
- **Restart on Unlock** — Restarts the full configured duration after unlock unless the timer was manually stopped; a manually stopped timer stays stopped
- **Starts Timing on Launch** — Automatically starts a 25-minute countdown when the application launches

## UI

The application uses standard Windows windows, buttons, input fields, and progress bars. It follows system fonts and DPI settings and does not use a separate GUI framework or custom dark theme.

## Tech Stack

| Item | Tech |
|------|------|
| Language | Rust (Edition 2024) |
| GUI | Native Win32 windows, controls, and message loop |
| System Tray | `Shell_NotifyIconW` |
| Platform API | windows-sys 0.61 |
| Build Resources | winres 0.1 (icon, version info, Common Controls v6 manifest) |

## Requirements

- Windows 10/11
- Stable Rust (Edition 2024; no minimum supported version is promised)

## Installation

### Build from Source

```bash
git clone https://gitee.com/SamPheng/autolock.git
cd autolock
cargo build --release
```

The executable is at `target/release/autolock.exe`.

### Prebuilt Binary

Download from [Gitee Releases](https://gitee.com/SamPheng/autolock/releases).

## Usage

1. Launch the app; a 25-minute countdown starts automatically
2. After stopping, change the duration (1–999 minutes) and click "Start" to begin a full countdown
3. Click "Stop" during a countdown to end it; starting again does not resume the remaining time
4. Closing or minimizing the window hides it in the system tray while the app keeps running
5. Double-click the tray icon or right-click → "Show Window" to restore the interface
6. Right-click the tray icon and choose "Quit" to exit

The app does not register itself for automatic startup. To launch it at sign-in, add its shortcut to the Windows Startup folder yourself.

## Project Structure

```
autolock/
├── src/
│   ├── main.rs        # Entry point and single-instance lifetime
│   ├── app.rs         # Native windows, controls, message loop, timer UI, tray
│   ├── timer.rs       # Pure countdown state machine and unlock reset rules
│   ├── platform.rs    # Lock trigger, single instance, named events, sessions, fallback detection
│   └── icon.ico       # Application icon
├── build.rs           # Windows resources and application manifest
└── Cargo.toml
```

## Development and Verification

```bash
cargo fmt --check
cargo clippy --all-targets
cargo test
cargo build --release
```

Unit tests cover the countdown state machine, unlock rules, and minute input parsing. Window visibility, tray behavior, real lock/unlock, and DPI still require manual regression testing.

## Notes

- Windows only
- No data collection, uploads, or network requests

## License

MIT License
