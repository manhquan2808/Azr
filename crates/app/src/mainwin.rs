use crate::paths;
use azr_platform::shell::taskbar;
use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE,
    NIM_MODIFY, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::*;

pub const WM_TRAY: u32 = WM_APP + 1;
pub const ID_QUIT: usize = 2;

pub fn request_quit() {
    let handle = MAIN_WINDOW.load(Ordering::Relaxed);
    if handle != 0 {
        unsafe {
            let _ = PostMessageW(
                Some(HWND(handle as *mut _)),
                WM_COMMAND,
                WPARAM(ID_QUIT),
                LPARAM(0),
            );
        }
    }
}
const TIMER_EXIT: usize = 1;
const TIMER_FULLSCREEN: usize = 2;
const TIMER_WORKAREA: usize = 3;
const WORKAREA_CHECK_MS: u32 = 500;

static MAIN_WINDOW: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);

pub fn create() -> windows::core::Result<HWND> {
    unsafe {
        let hi = GetModuleHandleW(None)?.into();
        let class = w!("AzrMain");
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: hi,
            lpszClassName: class,
            ..Default::default()
        });
        TASKBAR_CREATED.store(
            RegisterWindowMessageW(w!("TaskbarCreated")),
            Ordering::Relaxed,
        );
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class,
            w!("Azr"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(hi),
            None,
        )?;
        MAIN_WINDOW.store(hwnd.0 as isize, Ordering::Relaxed);
        SetTimer(Some(hwnd), TIMER_FULLSCREEN, 120, None);
        SetTimer(Some(hwnd), TIMER_WORKAREA, WORKAREA_CHECK_MS, None);
        Ok(hwnd)
    }
}

pub fn set_exit_timer(hwnd: HWND, seconds: u32) {
    unsafe {
        SetTimer(Some(hwnd), TIMER_EXIT, seconds * 1000, None);
    }
}

fn tray_icon() -> HICON {
    unsafe {
        let hi = GetModuleHandleW(None).map(|h| HINSTANCE(h.0)).ok();
        let (cx, cy) = (GetSystemMetrics(SM_CXSMICON), GetSystemMetrics(SM_CYSMICON));
        match LoadImageW(hi, PCWSTR(1 as *const u16), IMAGE_ICON, cx, cy, LR_SHARED) {
            Ok(h) if !h.is_invalid() => HICON(h.0),
            _ => LoadIconW(None, IDI_APPLICATION).unwrap_or_default(),
        }
    }
}

fn tray_data(hwnd: HWND) -> NOTIFYICONDATAW {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAY,
        hIcon: tray_icon(),
        ..Default::default()
    };
    for (i, c) in "Azr".encode_utf16().enumerate() {
        nid.szTip[i] = c;
    }
    nid
}

pub fn add_tray(hwnd: HWND) {
    let nid = tray_data(hwnd);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

pub fn notify_update(version: &str) -> bool {
    let handle = MAIN_WINDOW.load(Ordering::Relaxed);
    if handle == 0 {
        return false;
    }
    let mut nid = tray_data(HWND(handle as *mut _));
    nid.uFlags = NIF_INFO;
    nid.dwInfoFlags = NIIF_INFO;
    for (slot, c) in nid.szInfoTitle.iter_mut().zip("Azr".encode_utf16()) {
        *slot = c;
    }
    let message = format!("{} ({version})", crate::prefs::tr("An update is available"));
    for (slot, c) in nid.szInfo.iter_mut().zip(message.encode_utf16()) {
        *slot = c;
    }
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid).as_bool() }
}

fn remove_tray(hwnd: HWND) {
    let nid = tray_data(hwnd);
    unsafe {
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

pub static TAKEOVER_ALLOWED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

pub fn apply_autostart() {
    use azr_platform::startup;
    let want = crate::prefs::get().autostart;
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let cur = startup::current();
    let ok = match (want, &cur) {
        (true, Some(c)) if *c == startup::command_for(&exe) => return,
        (false, None) => return,
        _ => startup::set(want, &exe),
    };
    azr_platform::log::line("startup", &format!("autostart={want} hasil={ok:?}"));
}

pub fn set_taskbar_hidden(on: bool) {
    if on {
        if let Err(e) = taskbar::hide(&paths::marker(), &paths::guard_exe()) {
            azr_platform::log::line("taskbar", &format!("hide failed: {e}"));
            let message = windows::core::HSTRING::from(format!(
                "{}\n\n{e}",
                crate::prefs::tr("Azr could not hide the Windows taskbar.")
            ));
            unsafe {
                let _ = MessageBoxW(None, &message, w!("Azr"), MB_OK | MB_ICONWARNING);
            }
        }
    } else {
        taskbar::restore();
    }
    crate::dock::request_appbar_resync();
}

fn show_menu(hwnd: HWND) {
    unsafe {
        let Ok(menu) = CreatePopupMenu() else { return };
        let _ = AppendMenuW(menu, MF_STRING, ID_QUIT, w!("Quit Azr"));
        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let _ = TrackPopupMenu(
            menu,
            TPM_RIGHTBUTTON | TPM_BOTTOMALIGN,
            pt.x,
            pt.y,
            Some(0),
            hwnd,
            None,
        );
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
    }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let tc = TASKBAR_CREATED.load(Ordering::Relaxed);
    if tc != 0 && msg == tc {
        add_tray(hwnd);
        taskbar::reassert();
        crate::dock::request_appbar_resync();
        azr_platform::log::line("shell", "TaskbarCreated");
        return LRESULT(0);
    }
    match msg {
        crate::prefs::WM_PREFS => {
            apply_autostart();
            if TAKEOVER_ALLOWED.load(Ordering::Relaxed) {
                let p = crate::prefs::get();
                let want = p.takeover && p.dock_enabled;
                if want != taskbar::is_hidden() {
                    azr_platform::log::line("taskbar", &format!("pengaturan mode penuh → {want}"));
                    set_taskbar_hidden(want);
                }
            }
            LRESULT(0)
        }
        WM_TRAY => {
            if (lp.0 as u32 & 0xFFFF) == WM_RBUTTONUP || (lp.0 as u32 & 0xFFFF) == WM_CONTEXTMENU {
                show_menu(hwnd);
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            match wp.0 & 0xFFFF {
                ID_QUIT => {
                    let _ = DestroyWindow(hwnd);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_TIMER if wp.0 == TIMER_FULLSCREEN => {
            crate::fullscreen::poll();
            LRESULT(0)
        }
        WM_TIMER if wp.0 == TIMER_WORKAREA => {
            taskbar::reclaim_work_area();
            LRESULT(0)
        }
        WM_TIMER if wp.0 == TIMER_EXIT => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_ENDSESSION => {
            if wp.0 != 0 {
                taskbar::restore();
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            MAIN_WINDOW.store(0, Ordering::Relaxed);
            crate::release_all("main-window exit");
            remove_tray(hwnd);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
