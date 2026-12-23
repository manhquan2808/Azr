use azr_core::marker::{Marker, Rect};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use windows::core::{w, BOOL};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Shell::{
    SHAppBarMessage, ABM_GETSTATE, ABM_GETTASKBARPOS, ABM_SETSTATE, APPBARDATA,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowW, GetClassNameW, GetWindowRect, GetWindowThreadProcessId,
    IsWindowVisible, SetWindowPos, ShowWindow, SystemParametersInfoW, EVENT_OBJECT_LOCATIONCHANGE,
    EVENT_OBJECT_SHOW, SPIF_SENDCHANGE, SPI_GETWORKAREA, SPI_SETWORKAREA, SWP_NOACTIVATE,
    SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_SHOW, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    WINEVENT_OUTOFCONTEXT,
};

const PRIMARY_CLASS: &str = "Shell_TrayWnd";
const SECONDARY_CLASS: &str = "Shell_SecondaryTrayWnd";
const PARK_X: i32 = -10000;
const ABS_AUTOHIDE: i32 = 1;
const ABS_ALWAYSONTOP: i32 = 2;

static HIDDEN: AtomicBool = AtomicBool::new(false);

struct Active {
    marker: Marker,
    path: PathBuf,
}
static ACTIVE: Mutex<Option<Active>> = Mutex::new(None);
static HOOKS: Mutex<Vec<isize>> = Mutex::new(Vec::new());

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn is_hidden() -> bool {
    HIDDEN.load(Ordering::Relaxed)
}

fn class_of(hwnd: HWND) -> String {
    let mut buf = [0u16; 64];
    let n = unsafe { GetClassNameW(hwnd, &mut buf) };
    String::from_utf16_lossy(&buf[..n.max(0) as usize])
}

fn primary() -> Option<HWND> {
    unsafe { FindWindowW(w!("Shell_TrayWnd"), None).ok() }
}

fn secondaries() -> Vec<HWND> {
    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let out = &mut *(lparam.0 as *mut Vec<HWND>);
        if class_of(hwnd) == SECONDARY_CLASS {
            out.push(hwnd);
        }
        BOOL(1)
    }
    let mut out: Vec<HWND> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(each), LPARAM(&mut out as *mut Vec<HWND> as isize));
    }
    out
}

fn rect_of(h: HWND) -> Option<Rect> {
    let mut r = RECT::default();
    unsafe { GetWindowRect(h, &mut r).ok()? };
    Some(Rect {
        left: r.left,
        top: r.top,
        right: r.right,
        bottom: r.bottom,
    })
}

fn bottom_overlap(screen: RECT, bar: Rect) -> i32 {
    let width = bar.right.min(screen.right) - bar.left.max(screen.left);
    if width <= (screen.right - screen.left) / 2
        || bar.bottom < screen.bottom
        || bar.top <= screen.top
    {
        return 0;
    }
    (screen.bottom - bar.top).max(0)
}

pub fn visible_bottom_inset(screen: RECT) -> i32 {
    let primary = primary();
    if is_hidden() || primary.is_some_and(|h| abm_get_state(h) & ABS_AUTOHIDE != 0) {
        return 0;
    }
    primary
        .into_iter()
        .chain(secondaries())
        .filter(|&h| unsafe { IsWindowVisible(h).as_bool() })
        .filter_map(rect_of)
        .map(|bar| bottom_overlap(screen, bar))
        .max()
        .unwrap_or(0)
}

// Explorer keeps reserving the hidden taskbar's strip while auto-hide is off
// (auto-hide is global, so turning it on would also collapse secondary
// taskbars). Returns the work area with that strip handed back, or None when
// the strip is not currently reserved.
fn reclaimed(work: RECT, bar: Rect) -> Option<RECT> {
    let (w, h) = (bar.right - bar.left, bar.bottom - bar.top);
    if w <= 0 || h <= 0 {
        return None;
    }
    let mut next = work;
    if w >= h {
        if bar.right <= work.left || bar.left >= work.right {
            return None;
        }
        if bar.top + bar.bottom > work.top + work.bottom {
            if work.bottom > bar.top {
                return None;
            }
            next.bottom += h;
        } else {
            if work.top < bar.bottom {
                return None;
            }
            next.top -= h;
        }
    } else {
        if bar.bottom <= work.top || bar.top >= work.bottom {
            return None;
        }
        if bar.left + bar.right > work.left + work.right {
            if work.right > bar.left {
                return None;
            }
            next.right += w;
        } else {
            if work.left < bar.right {
                return None;
            }
            next.left -= w;
        }
    }
    Some(next)
}

fn get_work_area() -> Option<RECT> {
    let mut work = RECT::default();
    unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut work as *mut RECT as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .ok()?;
    }
    Some(work)
}

fn set_work_area(mut work: RECT, flags: SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS) {
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_SETWORKAREA,
            0,
            Some(&mut work as *mut RECT as *mut _),
            flags,
        );
    }
}

/// Re-applies the reclaimed primary work area after Explorer recomputes it.
/// The change is applied without broadcasting: a broadcast makes Explorer
/// recompute the area and reserve the hidden strip again.
pub fn reclaim_work_area() {
    if !is_hidden() {
        return;
    }
    let live = primary().and_then(rect_of).filter(|r| r.is_placed());
    let saved = lock(&ACTIVE).as_ref().and_then(|a| a.marker.primary);
    let (Some(bar), Some(work)) = (live.or(saved), get_work_area()) else {
        return;
    };
    if let Some(next) = reclaimed(work, bar) {
        set_work_area(next, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0));
        crate::log::line(
            "taskbar",
            &format!("work area reclaimed {work:?} → {next:?}"),
        );
    }
}

// Broadcasting a work-area change makes Explorer recompute it from the real
// taskbar and app bars, undoing any reclaimed strip.
fn recompute_work_area() {
    if let Some(work) = get_work_area() {
        set_work_area(work, SPIF_SENDCHANGE);
    }
}

#[cfg(test)]
mod reclaim_tests {
    use super::*;

    fn rc(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn hands_back_a_reserved_bottom_strip() {
        let bar = Rect {
            left: 0,
            top: 1032,
            right: 1920,
            bottom: 1080,
        };
        assert_eq!(
            reclaimed(rc(0, 0, 1920, 1032), bar),
            Some(rc(0, 0, 1920, 1080))
        );
        assert_eq!(
            reclaimed(rc(0, 30, 1920, 960), bar),
            Some(rc(0, 30, 1920, 1008))
        );
    }

    #[test]
    fn leaves_an_already_reclaimed_area_alone() {
        let bar = Rect {
            left: 0,
            top: 1032,
            right: 1920,
            bottom: 1080,
        };
        assert_eq!(reclaimed(rc(0, 0, 1920, 1080), bar), None);
    }

    #[test]
    fn handles_top_and_side_taskbars() {
        let top = Rect {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 48,
        };
        assert_eq!(
            reclaimed(rc(0, 48, 1920, 1080), top),
            Some(rc(0, 0, 1920, 1080))
        );
        let left = Rect {
            left: 0,
            top: 0,
            right: 60,
            bottom: 1080,
        };
        assert_eq!(
            reclaimed(rc(60, 0, 1920, 1080), left),
            Some(rc(0, 0, 1920, 1080))
        );
        let right = Rect {
            left: 1860,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        assert_eq!(
            reclaimed(rc(0, 0, 1860, 1080), right),
            Some(rc(0, 0, 1920, 1080))
        );
    }

    #[test]
    fn ignores_a_bar_off_the_work_area() {
        let bar = Rect {
            left: -1920,
            top: 1032,
            right: 0,
            bottom: 1080,
        };
        assert_eq!(reclaimed(rc(0, 0, 1920, 1032), bar), None);
    }
}

#[cfg(test)]
mod bottom_inset_tests {
    use super::*;

    #[test]
    fn reserves_only_the_bottom_taskbar_on_the_selected_display() {
        let screen = RECT {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1080,
        };
        let mut bar = Rect {
            left: -1920,
            top: 1032,
            right: 0,
            bottom: 1080,
        };
        assert_eq!(bottom_overlap(screen, bar), 48);
        bar.left = 0;
        bar.right = 1920;
        assert_eq!(bottom_overlap(screen, bar), 0);
        bar.left = -48;
        bar.right = 0;
        bar.top = 0;
        assert_eq!(bottom_overlap(screen, bar), 0);
    }
}

fn abm_data(h: HWND) -> APPBARDATA {
    APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: h,
        ..Default::default()
    }
}

fn abm_get_state(h: HWND) -> i32 {
    let mut d = abm_data(h);
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut d) as i32 }
}

fn abm_set_state(h: HWND, state: i32) {
    let mut d = abm_data(h);
    d.lParam = LPARAM(state as isize);
    unsafe {
        SHAppBarMessage(ABM_SETSTATE, &mut d);
    }
}

fn abm_taskbar_pos(h: HWND) -> Option<Rect> {
    let mut d = abm_data(h);
    if unsafe { SHAppBarMessage(ABM_GETTASKBARPOS, &mut d) } == 0 {
        return None;
    }
    Some(Rect {
        left: d.rc.left,
        top: d.rc.top,
        right: d.rc.right,
        bottom: d.rc.bottom,
    })
}

fn is_parked(h: HWND) -> bool {
    unsafe { !IsWindowVisible(h).as_bool() }
}

fn park(h: HWND) {
    unsafe {
        let _ = ShowWindow(h, SW_HIDE);
        let _ = SetWindowPos(
            h,
            None,
            PARK_X,
            PARK_X,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

fn restore_window(h: HWND, rect: Option<Rect>, visible: bool) -> bool {
    unsafe {
        if let Some(r) = rect {
            let _ = SetWindowPos(
                h,
                None,
                r.left,
                r.top,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
        let _ = ShowWindow(h, if visible { SW_SHOW } else { SW_HIDE });
        IsWindowVisible(h).as_bool() == visible
            && (!visible || rect_of(h).is_some_and(|r| r.is_placed()))
    }
}

pub fn read_marker(path: &Path) -> Option<Marker> {
    Marker::parse(&std::fs::read_to_string(path).ok()?)
}

fn write_marker(path: &Path, m: &Marker) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(m.serialize().as_bytes())?;
    f.sync_all()?;
    drop(f);
    std::fs::rename(&tmp, path)
}

pub fn marker_exists(path: &Path) -> bool {
    path.exists()
}

pub fn restore_marker(m: &Marker) -> bool {
    let Some(p) = primary() else { return false };
    HIDDEN.store(false, Ordering::Relaxed);
    abm_set_state(
        p,
        if m.abstate >= 0 {
            m.abstate
        } else {
            ABS_ALWAYSONTOP
        },
    );
    let mut ok = restore_window(p, m.primary, m.primary_visible);
    for s in secondaries() {
        let id = s.0 as isize;
        ok &= restore_window(s, m.secondary_rect(id), !m.hidden_secondaries.contains(&id));
    }
    recompute_work_area();
    ok
}

pub fn recover_leftover(path: &Path) -> bool {
    if !path.exists() {
        return true;
    }
    let m = read_marker(path).unwrap_or_else(|| Marker::new(-1, 0));
    if m.pid != 0 && m.pid != std::process::id() && crate::process::is_alive(m.pid) {
        crate::log::line(
            "taskbar",
            "marker dimiliki proses Azr lain yang masih hidup; tidak disentuh",
        );
        return false;
    }
    let ok = restore_marker(&m);
    if ok {
        let _ = std::fs::remove_file(path);
    }
    crate::log::line("taskbar", &format!("recover_leftover ok={ok}"));
    ok
}

pub fn hide(marker_path: &Path, guard_exe: &Path) -> Result<(), String> {
    if is_hidden() {
        reassert();
        return Ok(());
    }
    if marker_path.exists() && !recover_leftover(marker_path) {
        return Err("sisa sesi sebelumnya belum bisa dipulihkan".into());
    }
    let p = primary().ok_or("taskbar tidak ditemukan")?;
    let pid = std::process::id();

    let mut m = Marker::new(abm_get_state(p), pid);
    m.primary_visible = unsafe { IsWindowVisible(p).as_bool() };
    m.primary = rect_of(p)
        .filter(|r| r.is_placed())
        .or_else(|| abm_taskbar_pos(p).filter(|r| r.is_placed()));
    for s in secondaries() {
        let id = s.0 as isize;
        if unsafe { !IsWindowVisible(s).as_bool() } {
            m.hidden_secondaries.push(id);
        }
        if let Some(r) = rect_of(s).filter(|r| r.is_placed()) {
            m.secondaries.push((id, r));
        }
    }

    write_marker(marker_path, &m).map_err(|e| format!("marker: {e}"))?;
    if let Err(e) = super::guard_spawn::spawn_once(guard_exe, pid, marker_path) {
        let _ = std::fs::remove_file(marker_path);
        return Err(format!(
            "guard tidak bisa dijalankan ({}): {e}",
            guard_exe.display()
        ));
    }

    *lock(&ACTIVE) = Some(Active {
        marker: m,
        path: marker_path.to_path_buf(),
    });
    // Auto-hide is shared by every taskbar, so keep it off and reclaim the
    // primary strip instead; secondary taskbars then stay fully visible.
    abm_set_state(p, ABS_ALWAYSONTOP);
    park(p);
    HIDDEN.store(true, Ordering::Relaxed);
    install_enforcer();
    reclaim_work_area();
    crate::log::line("taskbar", "hidden");
    Ok(())
}

pub fn restore() -> bool {
    let active = lock(&ACTIVE).take();
    remove_enforcer();
    let Some(a) = active else {
        HIDDEN.store(false, Ordering::Relaxed);
        return true;
    };
    let ok = restore_marker(&a.marker);
    if ok {
        let _ = std::fs::remove_file(&a.path);
    } else {
        *lock(&ACTIVE) = Some(a);
    }
    crate::log::line("taskbar", &format!("restore ok={ok}"));
    ok
}

pub fn reassert() {
    if !is_hidden() {
        return;
    }
    if let Some(p) = primary() {
        abm_set_state(p, ABS_ALWAYSONTOP);
        park(p);
    }
    install_enforcer();
    reclaim_work_area();
}

unsafe extern "system" fn enforcer(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    id_object: i32,
    _id_child: i32,
    _thread: u32,
    _time: u32,
) {
    if !is_hidden() || id_object != 0 || hwnd.0.is_null() {
        return;
    }
    let c = class_of(hwnd);
    if c == PRIMARY_CLASS && !is_parked(hwnd) {
        park(hwnd);
    }
}

fn install_enforcer() {
    remove_enforcer();
    let Some(p) = primary() else { return };
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(p, Some(&mut pid)) };
    if pid == 0 {
        return;
    }
    let mut hooks = lock(&HOOKS);
    for ev in [EVENT_OBJECT_SHOW, EVENT_OBJECT_LOCATIONCHANGE] {
        let h =
            unsafe { SetWinEventHook(ev, ev, None, Some(enforcer), pid, 0, WINEVENT_OUTOFCONTEXT) };
        if !h.is_invalid() {
            hooks.push(h.0 as isize);
        }
    }
}

fn remove_enforcer() {
    for h in lock(&HOOKS).drain(..) {
        unsafe {
            let _ = UnhookWinEvent(HWINEVENTHOOK(h as *mut _));
        }
    }
}
