//! 原生 Win32 界面：标准窗口、控件、定时器与系统托盘。

use std::ffi::c_void;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CLEARTYPE_QUALITY, COLOR_BTNFACE, CreateFontW, DEFAULT_CHARSET, DeleteObject, GetSysColorBrush,
    HFONT, SetBkMode, TRANSPARENT,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::SystemServices::{SS_CENTER, SS_CENTERIMAGE, SS_RIGHT};
use windows_sys::Win32::UI::Controls::{
    EM_SETSEL, ICC_PROGRESS_CLASS, INITCOMMONCONTROLSEX, InitCommonControlsEx, PBM_SETPOS,
    PBM_SETRANGE32, PBS_SMOOTH, PROGRESS_CLASSW, WC_BUTTONW, WC_EDITW, WC_STATICW,
};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::EnableWindow;
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_SETVERSION, NOTIFYICON_VERSION_4,
    NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, BS_DEFPUSHBUTTON, CW_USEDEFAULT, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyMenu, DestroyWindow, DispatchMessageW, ES_AUTOHSCROLL, ES_CENTER, ES_NUMBER,
    GWLP_USERDATA, GetCursorPos, GetMessageW, GetWindowLongPtrW, GetWindowTextLengthW,
    GetWindowTextW, HICON, HMENU, IDC_ARROW, IDI_APPLICATION, IsDialogMessageW, IsIconic,
    KillTimer, LoadCursorW, LoadIconW, MF_STRING, PostMessageW, PostQuitMessage, RegisterClassExW,
    RegisterWindowMessageW, SC_MINIMIZE, SIZE_MINIMIZED, SW_HIDE, SW_RESTORE, SW_SHOW,
    SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SendMessageW, SetForegroundWindow,
    SetTimer, SetWindowLongPtrW, SetWindowPos, SetWindowTextW, ShowWindow, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, TrackPopupMenu, TranslateMessage, WM_APP, WM_CLOSE, WM_COMMAND,
    WM_CONTEXTMENU, WM_CREATE, WM_CTLCOLORSTATIC, WM_DESTROY, WM_DPICHANGED, WM_LBUTTONDBLCLK,
    WM_NCCREATE, WM_NCDESTROY, WM_NULL, WM_RBUTTONUP, WM_SETFONT, WM_SIZE, WM_SYSCOMMAND, WM_TIMER,
    WM_WTSSESSION_CHANGE, WNDCLASSEXW, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_EX_CLIENTEDGE,
    WS_MINIMIZEBOX, WS_OVERLAPPED, WS_SYSMENU, WS_TABSTOP, WS_VISIBLE, WTS_SESSION_UNLOCK,
};

use crate::platform::{self, WM_APP_SHOW, WM_APP_UNLOCK};
use crate::timer::{DEFAULT_MINUTES, Timer, normalize_minutes};

const WINDOW_WIDTH: i32 = 360;
const WINDOW_HEIGHT: i32 = 224;
const TIMER_ID: usize = 1;
const TIMER_INTERVAL_MS: u32 = 200;

const IDC_MINUTES: usize = 1001;
const IDC_START_STOP: usize = 1002;
const IDC_COUNTDOWN: usize = 1003;
const IDC_PROGRESS: usize = 1004;
const IDC_PERCENT: usize = 1005;

const ID_TRAY_SHOW: usize = 2001;
const ID_TRAY_QUIT: usize = 2002;
const IDCANCEL: usize = 2;
const TRAY_ICON_ID: u32 = 1;
const WM_APP_TRAY: u32 = WM_APP + 3;

const STYLE: u32 = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;

struct App {
    hwnd: HWND,
    timer: Timer,
    dpi: u32,
    controls: Vec<HWND>,
    title: HWND,
    countdown: HWND,
    duration_label: HWND,
    unit_label: HWND,
    input: HWND,
    start_button: HWND,
    progress: HWND,
    percent: HWND,
    font_normal: HFONT,
    font_title: HFONT,
    font_countdown: HFONT,
    icon: HICON,
    last_time_text: String,
    last_button_text: String,
    last_percent_text: String,
    last_progress_pos: i32,
    last_running: Option<bool>,
    suppress_input_change: bool,
    tray_added: bool,
    session_registered: bool,
    taskbar_created_message: u32,
    last_tray_menu: Option<Instant>,
}

impl App {
    fn new(icon: HICON) -> Self {
        Self {
            hwnd: std::ptr::null_mut(),
            timer: Timer::new(DEFAULT_MINUTES),
            dpi: 96,
            controls: Vec::new(),
            title: std::ptr::null_mut(),
            countdown: std::ptr::null_mut(),
            duration_label: std::ptr::null_mut(),
            unit_label: std::ptr::null_mut(),
            input: std::ptr::null_mut(),
            start_button: std::ptr::null_mut(),
            progress: std::ptr::null_mut(),
            percent: std::ptr::null_mut(),
            font_normal: std::ptr::null_mut(),
            font_title: std::ptr::null_mut(),
            font_countdown: std::ptr::null_mut(),
            icon,
            last_time_text: String::new(),
            last_button_text: String::new(),
            last_percent_text: String::new(),
            last_progress_pos: -1,
            last_running: None,
            suppress_input_change: false,
            tray_added: false,
            session_registered: false,
            taskbar_created_message: 0,
            last_tray_menu: None,
        }
    }

    #[allow(unsafe_op_in_unsafe_fn)]
    unsafe fn on_create(&mut self, hwnd: HWND) {
        self.hwnd = hwnd;
        self.dpi = GetDpiForWindow(hwnd).max(96);
        self.taskbar_created_message = RegisterWindowMessageW(wide("TaskbarCreated").as_ptr());

        self.create_fonts();
        self.create_controls();
        self.resize_client();
        self.layout_controls();

        self.timer.start(DEFAULT_MINUTES);
        self.start_timer();
        self.sync_ui(true);

        self.add_tray_icon();
        self.session_registered = platform::register_session_notification(hwnd);
        if !self.session_registered {
            platform::start_unlock_polling(hwnd);
        }
        platform::listen_show_window(hwnd);
    }

    #[allow(unsafe_op_in_unsafe_fn)]
    unsafe fn create_controls(&mut self) {
        let hinstance = GetModuleHandleW(std::ptr::null());

        self.title = create_control(
            self.hwnd,
            WC_STATICW,
            "自动锁屏",
            SS_CENTER | SS_CENTERIMAGE,
            0,
            0,
            hinstance,
        );
        self.controls.push(self.title);
        send_font(self.title, self.font_title);

        self.countdown = create_control(
            self.hwnd,
            WC_STATICW,
            "25:00",
            SS_CENTER | SS_CENTERIMAGE,
            0,
            IDC_COUNTDOWN,
            hinstance,
        );
        self.controls.push(self.countdown);
        send_font(self.countdown, self.font_countdown);

        self.progress = create_control(
            self.hwnd,
            PROGRESS_CLASSW,
            "",
            PBS_SMOOTH,
            0,
            IDC_PROGRESS,
            hinstance,
        );
        self.controls.push(self.progress);
        unsafe {
            SendMessageW(self.progress, PBM_SETRANGE32, 0, 1000);
        }

        self.percent = create_control(
            self.hwnd,
            WC_STATICW,
            "0%",
            SS_CENTER | SS_CENTERIMAGE,
            0,
            IDC_PERCENT,
            hinstance,
        );
        self.controls.push(self.percent);

        self.duration_label = create_control(
            self.hwnd,
            WC_STATICW,
            "定时时长:",
            SS_RIGHT | SS_CENTERIMAGE,
            0,
            0,
            hinstance,
        );
        self.controls.push(self.duration_label);

        self.input = create_control(
            self.hwnd,
            WC_EDITW,
            "25",
            WS_TABSTOP | ES_NUMBER as u32 | ES_CENTER as u32 | ES_AUTOHSCROLL as u32,
            WS_EX_CLIENTEDGE,
            IDC_MINUTES,
            hinstance,
        );
        self.controls.push(self.input);

        self.unit_label = create_control(
            self.hwnd,
            WC_STATICW,
            "分钟",
            SS_CENTERIMAGE,
            0,
            0,
            hinstance,
        );
        self.controls.push(self.unit_label);

        self.start_button = create_control(
            self.hwnd,
            WC_BUTTONW,
            "停止",
            WS_TABSTOP | BS_DEFPUSHBUTTON as u32,
            0,
            IDC_START_STOP,
            hinstance,
        );
        self.controls.push(self.start_button);

        for control in &self.controls {
            if *control != self.countdown {
                send_font(*control, self.font_normal);
            }
        }
        send_font(self.title, self.font_title);
        send_font(self.countdown, self.font_countdown);
    }

    #[allow(unsafe_op_in_unsafe_fn)]
    unsafe fn create_fonts(&mut self) {
        let normal = make_font(self.dpi, 9, 400);
        let title = make_font(self.dpi, 12, 600);
        let countdown = make_font(self.dpi, 28, 400);

        for control in &self.controls {
            send_font(*control, normal);
        }
        if !self.title.is_null() {
            send_font(self.title, title);
        }
        if !self.countdown.is_null() {
            send_font(self.countdown, countdown);
        }

        delete_font(self.font_normal);
        delete_font(self.font_title);
        delete_font(self.font_countdown);

        self.font_normal = normal;
        self.font_title = title;
        self.font_countdown = countdown;
    }

    fn scale(&self, value: i32) -> i32 {
        value * self.dpi as i32 / 96
    }

    #[allow(unsafe_op_in_unsafe_fn)]
    unsafe fn resize_client(&self) {
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: self.scale(WINDOW_WIDTH),
            bottom: self.scale(WINDOW_HEIGHT),
        };

        unsafe {
            let _ = AdjustWindowRectExForDpi(&mut rect, STYLE, 0, 0, self.dpi);
            let _ = SetWindowPos(
                self.hwnd,
                std::ptr::null_mut(),
                0,
                0,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    fn layout_controls(&self) {
        let move_control = |hwnd, x, y, width, height| unsafe {
            let _ = windows_sys::Win32::UI::WindowsAndMessaging::MoveWindow(
                hwnd,
                self.scale(x),
                self.scale(y),
                self.scale(width),
                self.scale(height),
                1,
            );
        };

        move_control(self.title, 20, 12, 320, 26);
        move_control(self.countdown, 20, 42, 320, 48);
        move_control(self.progress, 70, 98, 220, 18);
        move_control(self.percent, 70, 119, 220, 18);
        move_control(self.duration_label, 68, 148, 82, 24);
        move_control(self.input, 154, 146, 54, 26);
        move_control(self.unit_label, 214, 148, 48, 24);
        move_control(self.start_button, 140, 181, 80, 30);
    }

    fn center_window(&self) {
        let mut window_rect = RECT::default();
        let mut work_area = RECT::default();

        unsafe {
            if windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect(
                self.hwnd,
                &mut window_rect,
            ) == 0
            {
                return;
            }
            if windows_sys::Win32::UI::WindowsAndMessaging::SystemParametersInfoW(
                windows_sys::Win32::UI::WindowsAndMessaging::SPI_GETWORKAREA,
                0,
                &mut work_area as *mut RECT as *mut c_void,
                0,
            ) == 0
            {
                return;
            }

            let width = window_rect.right - window_rect.left;
            let height = window_rect.bottom - window_rect.top;
            let x = work_area.left + (work_area.right - work_area.left - width) / 2;
            let y = work_area.top + (work_area.bottom - work_area.top - height) / 2;
            let _ = SetWindowPos(
                self.hwnd,
                std::ptr::null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    fn start_timer(&self) {
        unsafe {
            let _ = SetTimer(self.hwnd, TIMER_ID, TIMER_INTERVAL_MS, None);
        }
    }

    fn stop_timer(&self) {
        unsafe {
            let _ = KillTimer(self.hwnd, TIMER_ID);
        }
    }

    fn on_timer(&mut self) {
        if self.timer.poll_expired() {
            self.stop_timer();
            platform::trigger_lock();
        }
        self.sync_ui(false);
    }

    fn on_start_stop(&mut self) {
        if self.timer.is_running() {
            self.timer.stop();
            self.stop_timer();
        } else {
            let minutes = parse_minutes(&self.input_text());
            self.timer.start(minutes);
            set_window_text(self.input, &minutes.to_string());
            self.start_timer();
        }
        self.sync_ui(true);
    }

    fn on_input_changed(&mut self) {
        if self.suppress_input_change {
            return;
        }

        let text = self.input_text();
        let filtered = sanitize_digits(&text);
        if filtered == text {
            return;
        }

        self.suppress_input_change = true;
        set_window_text(self.input, &filtered);
        let caret = filtered.encode_utf16().count();
        unsafe {
            SendMessageW(self.input, EM_SETSEL, caret, caret as isize);
        }
        self.suppress_input_change = false;
    }

    fn input_text(&self) -> String {
        unsafe {
            let length = GetWindowTextLengthW(self.input);
            let mut buffer = vec![0u16; length as usize + 1];
            GetWindowTextW(self.input, buffer.as_mut_ptr(), buffer.len() as i32);
            String::from_utf16_lossy(&buffer[..length as usize])
        }
    }

    fn sync_ui(&mut self, force: bool) {
        let running = self.timer.is_running();
        if force || self.last_running != Some(running) {
            unsafe {
                let _ = EnableWindow(self.input, if running { 0 } else { 1 });
                let _ = ShowWindow(self.progress, if running { 1 } else { SW_HIDE });
                let _ = ShowWindow(self.percent, if running { 1 } else { SW_HIDE });
            }
            self.last_running = Some(running);
            self.last_progress_pos = -1;
        }

        let now = Instant::now();
        let time_text = if running {
            format_remaining(self.timer.remaining_at(now))
        } else {
            "已停止".to_string()
        };
        if force || time_text != self.last_time_text {
            set_window_text(self.countdown, &time_text);
            self.last_time_text = time_text;
        }

        let button_text = if running { "停止" } else { "开始" };
        if force || button_text != self.last_button_text {
            set_window_text(self.start_button, button_text);
            self.last_button_text = button_text.to_string();
        }

        if running {
            let progress = self.timer.progress_at(now);
            let position = (progress * 1000.0).round() as i32;
            if force || position != self.last_progress_pos {
                unsafe {
                    SendMessageW(self.progress, PBM_SETPOS, position as usize, 0);
                }
                self.last_progress_pos = position;
            }

            let percent = (progress * 100.0).floor() as i32;
            let percent_text = format!("{percent}%");
            if force || percent_text != self.last_percent_text {
                set_window_text(self.percent, &percent_text);
                self.last_percent_text = percent_text;
            }
        }
    }

    fn on_unlock(&mut self) {
        if self.timer.on_unlock() {
            self.start_timer();
        }
        self.sync_ui(true);
    }

    fn hide_to_tray(&self) {
        unsafe {
            let _ = ShowWindow(self.hwnd, SW_HIDE);
        }
    }

    fn show_from_tray(&self) {
        unsafe {
            if IsIconic(self.hwnd) != 0 {
                let _ = ShowWindow(self.hwnd, SW_RESTORE);
            } else {
                let _ = ShowWindow(self.hwnd, SW_SHOW);
            }
            let _ = SetForegroundWindow(self.hwnd);
        }
    }

    #[allow(unsafe_op_in_unsafe_fn)]
    unsafe fn on_dpi_changed(&mut self, dpi: u32) {
        self.dpi = dpi.max(96);
        self.create_fonts();
        self.resize_client();
        self.layout_controls();
    }

    fn tray_data(&self) -> NOTIFYICONDATAW {
        let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
        data.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = self.hwnd;
        data.uID = TRAY_ICON_ID;
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        data.uCallbackMessage = WM_APP_TRAY;
        data.hIcon = self.icon;

        let tooltip = wide("Auto Lock - 自动锁屏");
        let source_length = tooltip.len().min(data.szTip.len());
        unsafe {
            std::ptr::copy_nonoverlapping(tooltip.as_ptr(), data.szTip.as_mut_ptr(), source_length);
        }
        data
    }

    fn add_tray_icon(&mut self) {
        let mut data = self.tray_data();
        unsafe {
            if Shell_NotifyIconW(NIM_ADD, &data) != 0 {
                self.tray_added = true;
                data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
                let _ = Shell_NotifyIconW(NIM_SETVERSION, &data);
            }
        }
    }

    fn remove_tray_icon(&mut self) {
        if !self.tray_added {
            return;
        }

        let data = self.tray_data();
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &data);
        }
        self.tray_added = false;
    }

    fn on_tray_message(&mut self, lparam: LPARAM) {
        let event = (lparam as u32) & 0xffff;
        match event {
            WM_LBUTTONDBLCLK => self.show_from_tray(),
            WM_CONTEXTMENU | WM_RBUTTONUP => {
                let now = Instant::now();
                if self
                    .last_tray_menu
                    .is_some_and(|last| now.duration_since(last) < Duration::from_millis(400))
                {
                    return;
                }
                self.last_tray_menu = Some(now);
                self.show_tray_menu();
            }
            _ => {}
        }
    }

    fn show_tray_menu(&self) {
        unsafe {
            let mut cursor = POINT::default();
            if GetCursorPos(&mut cursor) == 0 {
                return;
            }

            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }

            let show_text = wide("显示窗口");
            let quit_text = wide("退出");
            let _ = AppendMenuW(menu, MF_STRING, ID_TRAY_SHOW, show_text.as_ptr());
            let _ = AppendMenuW(menu, MF_STRING, ID_TRAY_QUIT, quit_text.as_ptr());
            let _ = SetForegroundWindow(self.hwnd);

            let command = TrackPopupMenu(
                menu,
                TPM_RIGHTBUTTON | TPM_RETURNCMD,
                cursor.x,
                cursor.y,
                0,
                self.hwnd,
                std::ptr::null(),
            ) as usize;

            let _ = PostMessageW(self.hwnd, WM_NULL, 0, 0);
            let _ = DestroyMenu(menu);

            match command {
                ID_TRAY_SHOW => self.show_from_tray(),
                ID_TRAY_QUIT => {
                    let _ = DestroyWindow(self.hwnd);
                }
                _ => {}
            }
        }
    }

    fn prepare_exit(&mut self) {
        self.stop_timer();
        self.remove_tray_icon();
        if self.session_registered {
            platform::unregister_session_notification(self.hwnd);
            self.session_registered = false;
        }
    }
}

impl Drop for App {
    fn drop(&mut self) {
        delete_font(self.font_normal);
        delete_font(self.font_title);
        delete_font(self.font_countdown);
    }
}

pub fn run() {
    unsafe {
        let common_controls = INITCOMMONCONTROLSEX {
            dwSize: std::mem::size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_PROGRESS_CLASS,
        };
        let _ = InitCommonControlsEx(&common_controls);

        let hinstance = GetModuleHandleW(std::ptr::null());
        let class_name = wide("AutoLockNativeWindow");
        let cursor = LoadCursorW(std::ptr::null_mut(), IDC_ARROW);
        // winres 将图标资源 ID 设为 1；这是 MAKEINTRESOURCEW(1)。
        #[allow(clippy::manual_dangling_ptr)]
        let icon = LoadIconW(hinstance, 1 as *const u16);
        let icon = if icon.is_null() {
            LoadIconW(std::ptr::null_mut(), IDI_APPLICATION)
        } else {
            icon
        };

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(window_proc),
            hInstance: hinstance,
            hIcon: icon,
            hIconSm: icon,
            hCursor: cursor,
            hbrBackground: GetSysColorBrush(COLOR_BTNFACE),
            lpszClassName: class_name.as_ptr(),
            ..std::mem::zeroed()
        };

        if RegisterClassExW(&wc) == 0 {
            return;
        }

        let app = Box::into_raw(Box::new(App::new(icon)));
        let title = wide("自动锁屏");
        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            STYLE,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            hinstance,
            app as *const c_void,
        );

        if hwnd.is_null() {
            drop(Box::from_raw(app));
            return;
        }

        let app_ref = &mut *app;
        app_ref.center_window();
        let _ = ShowWindow(hwnd, SW_SHOW);

        let mut message = std::mem::zeroed();
        loop {
            let result = GetMessageW(&mut message, std::ptr::null_mut(), 0, 0);
            if result <= 0 {
                break;
            }

            if IsDialogMessageW(hwnd, &message) == 0 {
                let _ = TranslateMessage(&message);
                DispatchMessageW(&message);
            }
        }
    }
}

#[allow(unsafe_op_in_unsafe_fn)]
unsafe extern "system" fn window_proc(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_NCCREATE {
        let create =
            &*(lparam as *const windows_sys::Win32::UI::WindowsAndMessaging::CREATESTRUCTW);
        if !create.lpCreateParams.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, create.lpCreateParams as isize);
        }
        return DefWindowProcW(hwnd, message, wparam, lparam);
    }

    if message == WM_NCDESTROY {
        let result = DefWindowProcW(hwnd, message, wparam, lparam);
        let app_ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
        if !app_ptr.is_null() {
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            drop(Box::from_raw(app_ptr));
        }
        return result;
    }

    let Some(app) = app_mut(hwnd) else {
        return DefWindowProcW(hwnd, message, wparam, lparam);
    };

    if message == app.taskbar_created_message && message != 0 {
        app.tray_added = false;
        app.add_tray_icon();
        return 0;
    }

    match message {
        WM_CREATE => {
            app.on_create(hwnd);
            0
        }
        WM_COMMAND => {
            let control_id = wparam & 0xffff;
            let notification = ((wparam >> 16) & 0xffff) as u32;
            if control_id == IDC_START_STOP {
                app.on_start_stop();
            } else if control_id == IDC_MINUTES && notification == 0x0300 {
                app.on_input_changed();
            } else if control_id == ID_TRAY_SHOW {
                app.show_from_tray();
            } else if control_id == IDCANCEL {
                app.hide_to_tray();
            } else if control_id == ID_TRAY_QUIT {
                let _ = DestroyWindow(hwnd);
            }
            0
        }
        WM_TIMER => {
            if wparam == TIMER_ID {
                app.on_timer();
            }
            0
        }
        WM_CLOSE => {
            app.hide_to_tray();
            0
        }
        WM_SYSCOMMAND => {
            if (wparam as u32 & 0xfff0) == SC_MINIMIZE {
                app.hide_to_tray();
                0
            } else {
                DefWindowProcW(hwnd, message, wparam, lparam)
            }
        }
        WM_SIZE => {
            if wparam as u32 == SIZE_MINIMIZED {
                app.hide_to_tray();
            }
            DefWindowProcW(hwnd, message, wparam, lparam)
        }
        WM_APP_SHOW => {
            app.show_from_tray();
            0
        }
        WM_APP_UNLOCK => {
            app.on_unlock();
            0
        }
        WM_WTSSESSION_CHANGE => {
            if wparam as u32 == WTS_SESSION_UNLOCK {
                app.on_unlock();
            }
            0
        }
        WM_APP_TRAY => {
            app.on_tray_message(lparam);
            0
        }
        WM_DPICHANGED => {
            app.on_dpi_changed((wparam & 0xffff) as u32);
            0
        }
        WM_CTLCOLORSTATIC => {
            SetBkMode(wparam as *mut c_void, TRANSPARENT as i32);
            GetSysColorBrush(COLOR_BTNFACE) as LRESULT
        }
        WM_DESTROY => {
            app.prepare_exit();
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, message, wparam, lparam),
    }
}

#[allow(unsafe_op_in_unsafe_fn)]
unsafe fn app_mut<'a>(hwnd: HWND) -> Option<&'a mut App> {
    let pointer = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut App;
    if pointer.is_null() {
        None
    } else {
        Some(&mut *pointer)
    }
}

#[allow(unsafe_op_in_unsafe_fn)]
unsafe fn create_control(
    parent: HWND,
    class: windows_sys::core::PCWSTR,
    text: &str,
    style: u32,
    ex_style: u32,
    id: usize,
    hinstance: *mut c_void,
) -> HWND {
    let text = wide(text);
    CreateWindowExW(
        ex_style,
        class,
        text.as_ptr(),
        WS_CHILD | WS_VISIBLE | style,
        0,
        0,
        0,
        0,
        parent,
        id as HMENU,
        hinstance,
        std::ptr::null(),
    )
}

fn make_font(dpi: u32, point_size: i32, weight: i32) -> HFONT {
    let height = -(point_size * dpi as i32 + 36) / 72;
    let face = wide("Microsoft YaHei UI");
    unsafe {
        CreateFontW(
            height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            0,
            0,
            CLEARTYPE_QUALITY as u32,
            0,
            face.as_ptr(),
        )
    }
}

fn send_font(control: HWND, font: HFONT) {
    if control.is_null() || font.is_null() {
        return;
    }
    unsafe {
        SendMessageW(control, WM_SETFONT, font as usize, 1);
    }
}

fn delete_font(font: HFONT) {
    if !font.is_null() {
        unsafe {
            let _ = DeleteObject(font);
        }
    }
}

fn set_window_text(hwnd: HWND, text: &str) {
    let text = wide(text);
    unsafe {
        let _ = SetWindowTextW(hwnd, text.as_ptr());
    }
}

fn wide(value: &str) -> Vec<u16> {
    value.encode_utf16().chain(std::iter::once(0)).collect()
}

fn format_remaining(remaining: Duration) -> String {
    let total_seconds = remaining.as_secs();
    format!("{}:{:02}", total_seconds / 60, total_seconds % 60)
}

fn parse_minutes(input: &str) -> u64 {
    input
        .parse::<u64>()
        .map(normalize_minutes)
        .unwrap_or(DEFAULT_MINUTES)
}

fn sanitize_digits(input: &str) -> String {
    input.chars().filter(|c| c.is_ascii_digit()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_minutes_uses_existing_defaults_and_limits() {
        assert_eq!(parse_minutes("25"), 25);
        assert_eq!(parse_minutes(""), DEFAULT_MINUTES);
        assert_eq!(parse_minutes("abc"), DEFAULT_MINUTES);
        assert_eq!(parse_minutes("12a"), DEFAULT_MINUTES);
        assert_eq!(parse_minutes("0"), 1);
        assert_eq!(parse_minutes("999"), 999);
        assert_eq!(parse_minutes("1000"), crate::timer::MAX_MINUTES);
        assert_eq!(parse_minutes("999999999999999999999999"), 25);
    }

    #[test]
    fn input_sanitizer_only_keeps_ascii_digits() {
        assert_eq!(sanitize_digits("12a-3"), "123");
        assert_eq!(sanitize_digits("１２"), "");
    }

    #[test]
    fn remaining_text_does_not_pad_hours() {
        assert_eq!(format_remaining(Duration::from_secs(25 * 60)), "25:00");
        assert_eq!(format_remaining(Duration::from_secs(65)), "1:05");
        assert_eq!(format_remaining(Duration::ZERO), "0:00");
    }
}
