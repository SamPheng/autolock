//! Windows 系统集成：锁屏、单实例、命名事件与会话通知。

use std::thread;
use std::time::Duration;

use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, HANDLE, HWND, INVALID_HANDLE_VALUE, TRUE, WAIT_OBJECT_0,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32, Process32First, Process32Next, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleA, GetProcAddress};
use windows_sys::Win32::System::RemoteDesktop::{
    NOTIFY_FOR_THIS_SESSION, WTSRegisterSessionNotification, WTSUnRegisterSessionNotification,
};
use windows_sys::Win32::System::Threading::{
    CreateEventW, CreateMutexW, INFINITE, SetEvent, WaitForSingleObject,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

/// 第二实例请求显示主窗口。
pub const WM_APP_SHOW: u32 = WM_APP + 1;
/// 降级轮询检测到解锁。
pub const WM_APP_UNLOCK: u32 = WM_APP + 2;

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

/// 动态解析并调用 `LockWorkStation`，保持与旧版相同的兼容策略。
pub fn trigger_lock() {
    unsafe {
        let user32 = GetModuleHandleA(c"user32.dll".as_ptr().cast());
        if !user32.is_null()
            && let Some(lock_work_station) =
                GetProcAddress(user32, c"LockWorkStation".as_ptr().cast())
        {
            let _ = lock_work_station();
        }
    }
}

/// 获取单实例 mutex；成功时必须保持返回句柄直到进程退出。
pub fn acquire_single_instance() -> Result<HANDLE, ()> {
    let name = wide("AutoLock_SingleInstance");
    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if handle.is_null() {
            return Err(());
        }

        if GetLastError() == windows_sys::Win32::Foundation::ERROR_ALREADY_EXISTS {
            let _ = CloseHandle(handle);
            return Err(());
        }

        Ok(handle)
    }
}

/// 通知已经运行的实例显示窗口。
pub fn notify_existing_instance() {
    let name = wide("AutoLock_ShowWindow");
    unsafe {
        // 自动复位事件：等待线程被唤醒后由系统复位，避免丢失后续请求。
        let event = CreateEventW(std::ptr::null(), 0, 0, name.as_ptr());
        if !event.is_null() {
            let _ = SetEvent(event);
            let _ = CloseHandle(event);
        }
    }
}

/// 阻塞等待第二实例事件，然后把显示请求投递到 UI 线程。
pub fn listen_show_window(hwnd: HWND) {
    let name = wide("AutoLock_ShowWindow");
    unsafe {
        let event = CreateEventW(std::ptr::null(), 0, 0, name.as_ptr());
        if event.is_null() {
            return;
        }

        let hwnd_value = hwnd as usize;
        let event_value = event as usize;
        thread::spawn(move || {
            loop {
                let event = event_value as HANDLE;
                let wait_result = WaitForSingleObject(event, INFINITE);
                if wait_result != WAIT_OBJECT_0 {
                    break;
                }

                let hwnd = hwnd_value as HWND;
                if PostMessageW(hwnd, WM_APP_SHOW, 0, 0) == 0 {
                    break;
                }
            }
        });
    }
}

pub fn register_session_notification(hwnd: HWND) -> bool {
    unsafe { WTSRegisterSessionNotification(hwnd, NOTIFY_FOR_THIS_SESSION) != 0 }
}

pub fn unregister_session_notification(hwnd: HWND) {
    unsafe {
        let _ = WTSUnRegisterSessionNotification(hwnd);
    }
}

/// 会话通知不可用时的降级方案：每秒枚举进程，检测 LogonUI 消失边沿。
pub fn start_unlock_polling(hwnd: HWND) {
    let hwnd_value = hwnd as usize;
    thread::spawn(move || {
        let mut was_locked = false;
        loop {
            thread::sleep(Duration::from_secs(1));
            let is_locked = is_screen_locked();
            if was_locked && !is_locked {
                unsafe {
                    let _ = PostMessageW(hwnd_value as HWND, WM_APP_UNLOCK, 0, 0);
                }
            }
            was_locked = is_locked;
        }
    });
}

fn is_screen_locked() -> bool {
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return false;
        }

        let mut process_entry: PROCESSENTRY32 = std::mem::zeroed();
        process_entry.dwSize = std::mem::size_of::<PROCESSENTRY32>() as u32;

        if Process32First(snapshot, &mut process_entry) != TRUE {
            let _ = CloseHandle(snapshot);
            return false;
        }

        let mut found = false;
        loop {
            let process_name =
                std::ffi::CStr::from_ptr(process_entry.szExeFile.as_ptr()).to_string_lossy();
            if process_name == "LogonUI.exe" {
                found = true;
                break;
            }

            if Process32Next(snapshot, &mut process_entry) != TRUE {
                break;
            }
        }

        let _ = CloseHandle(snapshot);
        found
    }
}
