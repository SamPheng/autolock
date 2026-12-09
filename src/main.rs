//! 自动锁屏应用入口。
//!
//! 负责单实例检测并启动原生 Win32 界面。

#![windows_subsystem = "windows"]

mod app;
mod platform;
mod timer;

use platform::{acquire_single_instance, notify_existing_instance};

fn main() {
    // mutex 句柄必须保留到进程结束，否则会释放单实例锁。
    let _single_instance = match acquire_single_instance() {
        Ok(handle) => handle,
        Err(()) => {
            notify_existing_instance();
            return;
        }
    };

    app::run();
}
