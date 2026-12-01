use crate::config::{DockPositionMode, OverlayCorner, OverlayHotkey};
use crate::i18n::Language;
#[allow(unused_imports)]
use std::ffi::c_void;

#[cfg(windows)]
use windows::core::{w, PCWSTR, PWSTR};
#[cfg(windows)]
use windows::Win32::Foundation::{CloseHandle, BOOL, COLORREF, HWND, LPARAM, POINT, WPARAM};
#[cfg(windows)]
pub use windows::Win32::Foundation::RECT;
#[cfg(windows)]
use windows::Win32::Graphics::Dwm::{
    DwmEnableBlurBehindWindow, DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS,
    DWM_BB_BLURREGION, DWM_BB_ENABLE, DWM_BLURBEHIND,
};
#[cfg(windows)]
use windows::Win32::Graphics::Gdi::{
    CreateRectRgn, DeleteObject, EnumDisplayMonitors, GetMonitorInfoW, MonitorFromRect,
    MonitorFromWindow, HDC, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTONULL, MONITOR_DEFAULTTOPRIMARY,
};

#[cfg(windows)]
const MONITORINFOF_PRIMARY: u32 = 1;

#[cfg(windows)]
unsafe extern "system" fn monitor_enum_proc(
    hmonitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    lparam: LPARAM,
) -> BOOL {
    let monitors = &mut *(lparam.0 as *mut Vec<HMONITOR>);
    monitors.push(hmonitor);
    BOOL(1)
}
#[cfg(windows)]
use std::collections::HashMap;
#[cfg(windows)]
use std::sync::atomic::{AtomicBool, Ordering as AtomicOrdering};
#[cfg(windows)]
use std::sync::{Mutex, OnceLock};
#[cfg(windows)]
use std::time::{Duration, Instant};

#[cfg(windows)]
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
#[cfg(windows)]
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
#[cfg(windows)]
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_ButtonControlTypeId,
};
#[cfg(windows)]
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
#[cfg(windows)]
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VK_CONTROL, VK_LBUTTON, VK_MENU, VK_RBUTTON, VK_SHIFT,
};
#[cfg(windows)]
use windows::Win32::UI::Shell::{
    SHAppBarMessage, SHQueryUserNotificationState, ABM_GETTASKBARPOS, APPBARDATA,
    QUNS_RUNNING_D3D_FULL_SCREEN,
};
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, DestroyMenu, FindWindowExW, FindWindowW, GetClassNameW,
    GetCursorPos, GetDesktopWindow, GetForegroundWindow, GetLayeredWindowAttributes,
    GetShellWindow, GetSystemMetrics, GetTopWindow, GetWindow, GetWindowLongW, GetWindowRect,
    GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, PostMessageW,
    SetForegroundWindow, SetWindowLongW, SetWindowPos, ShowWindow, TrackPopupMenuEx, GWL_EXSTYLE,
    GW_HWNDNEXT, GW_HWNDPREV, GW_OWNER, HWND_TOPMOST, LWA_ALPHA, MF_GRAYED, MF_SEPARATOR,
    MF_STRING,
    SM_CXSCREEN, SM_CYSCREEN, SM_SWAPBUTTON, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SW_HIDE, SW_SHOWNOACTIVATE, TPM_NONOTIFY, TPM_RETURNCMD,
    TPM_RIGHTBUTTON, WM_NULL, WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT, GWLP_HWNDPARENT, SetWindowLongPtrW,
};

#[cfg(not(windows))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone)]
pub struct TaskbarGeometry {
    pub taskbar_rect: RECT,
    pub tray_rect: Option<RECT>,
    pub apps_right: Option<i32>,
    pub is_secondary: bool,
    #[allow(dead_code)]
    pub taskbar_hwnd: isize,
    #[allow(dead_code)]
    pub monitor_rect: RECT,
    pub dpi_scale: f32,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct MonitorTaskbarGeometry {
    pub monitor_id: usize,
    pub is_primary: bool,
    pub monitor_rect: RECT,
    pub work_rect: RECT,
    pub geometry: TaskbarGeometry,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CandidateWindowRect {
    pub rect: RECT,
    pub is_menu_or_tooltip: bool,
}

#[derive(Debug, Clone)]
pub struct MonitorVisibilityInput {
    pub monitor_rect: RECT,
    pub taskbar_rect: Option<RECT>,
    pub taskbar_visible: bool,
    pub taskbar_cloaked: bool,
    pub require_taskbar_window: bool,
    pub windows_above_taskbar: Vec<CandidateWindowRect>,
    pub quns_d3d_fullscreen: bool,
    pub dock_rect: RECT,
}

#[inline]
fn rect_intersection(a: RECT, b: RECT) -> Option<RECT> {
    let left = a.left.max(b.left);
    let top = a.top.max(b.top);
    let right = a.right.min(b.right);
    let bottom = a.bottom.min(b.bottom);
    if right > left && bottom > top {
        Some(RECT {
            left,
            top,
            right,
            bottom,
        })
    } else {
        None
    }
}

#[inline]
fn rect_covers_monitor(win: RECT, monitor: RECT) -> bool {
    const TOL: i32 = 2;
    win.left <= monitor.left + TOL
        && win.top <= monitor.top + TOL
        && win.right >= monitor.right - TOL
        && win.bottom >= monitor.bottom - TOL
}

/// Pure, testable visibility evaluator:
/// Returns `true` when BatteryDock should be VISIBLE (taskbar visible and unobstructed),
/// and `false` when it should be HIDDEN (taskbar hidden/auto-hid/obscured or fullscreen app active).
pub fn evaluate_dock_should_be_visible(input: &MonitorVisibilityInput) -> bool {
    if input.quns_d3d_fullscreen {
        return false;
    }

    if let Some(tb) = input.taskbar_rect {
        if !input.taskbar_visible || input.taskbar_cloaked {
            return false;
        }

        // Auto-hide taskbars stay "visible" in Win32 while sliding off-screen to a 1-2px edge sliver.
        let Some(tb_vis) = rect_intersection(tb, input.monitor_rect) else {
            return false;
        };
        let tb_vis_w = tb_vis.right - tb_vis.left;
        let tb_vis_h = tb_vis.bottom - tb_vis.top;
        if tb_vis_w < 16 || tb_vis_h < 16 {
            return false;
        }

        let dock_w = (input.dock_rect.right - input.dock_rect.left).max(0);
        let dock_h = (input.dock_rect.bottom - input.dock_rect.top).max(0);
        let dock_area = dock_w as i64 * dock_h as i64;

        for w in &input.windows_above_taskbar {
            if w.is_menu_or_tooltip {
                continue;
            }
            if rect_covers_monitor(w.rect, input.monitor_rect) {
                return false;
            }
            if let Some(occ) = rect_intersection(w.rect, tb_vis) {
                let occ_w = occ.right - occ.left;
                let occ_h = occ.bottom - occ.top;
                // Covers >=50% of taskbar width and essentially full taskbar height
                if occ_w * 2 >= tb_vis_w && occ_h >= (tb_vis_h - 4).max(12) {
                    return false;
                }
                // Covers >=75% of the dock pill while overlapping most of taskbar thickness
                if dock_area > 0 {
                    if let Some(dock_occ) = rect_intersection(w.rect, input.dock_rect) {
                        let dock_occ_area = (dock_occ.right - dock_occ.left) as i64
                            * (dock_occ.bottom - dock_occ.top) as i64;
                        if dock_occ_area * 4 >= dock_area * 3 && occ_h * 2 >= tb_vis_h {
                            return false;
                        }
                    }
                }
            }
        }

        true
    } else {
        if input.require_taskbar_window {
            return false;
        }

        // Custom mode on a monitor where Windows secondary taskbar is disabled:
        // hide only when a non-menu window covers that monitor fullscreen or covers the dock rect.
        let dock_w = (input.dock_rect.right - input.dock_rect.left).max(0);
        let dock_h = (input.dock_rect.bottom - input.dock_rect.top).max(0);
        let dock_area = dock_w as i64 * dock_h as i64;

        for w in &input.windows_above_taskbar {
            if w.is_menu_or_tooltip {
                continue;
            }
            if rect_covers_monitor(w.rect, input.monitor_rect) {
                return false;
            }
            if dock_area > 0 {
                if let Some(dock_occ) = rect_intersection(w.rect, input.dock_rect) {
                    let dock_occ_area = (dock_occ.right - dock_occ.left) as i64
                        * (dock_occ.bottom - dock_occ.top) as i64;
                    if dock_occ_area * 4 >= dock_area * 3 {
                        return false;
                    }
                }
            }
        }
        true
    }
}

#[cfg(windows)]
unsafe fn get_monitor_rect_and_scale(hmon: HMONITOR) -> (RECT, f32) {
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let rect = if GetMonitorInfoW(hmon, &mut mi).as_bool() {
        mi.rcMonitor
    } else {
        let w = GetSystemMetrics(SM_CXSCREEN).max(1920);
        let h = GetSystemMetrics(SM_CYSCREEN).max(1080);
        RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        }
    };

    let mut dpi_x = 96u32;
    let mut dpi_y = 96u32;
    let scale = if GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_ok()
        && dpi_x >= 72
    {
        (dpi_x as f32 / 96.0).clamp(0.75, 4.0)
    } else {
        1.0
    };
    (rect, scale)
}

#[cfg(windows)]
unsafe fn get_window_class_lower(hwnd: HWND) -> String {
    let mut buf = [0u16; 96];
    let len = GetClassNameW(hwnd, &mut buf);
    if len <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..len as usize]).to_ascii_lowercase()
    }
}

#[cfg(windows)]
unsafe fn get_process_exe_lower(pid: u32) -> Option<String> {
    let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else {
        return None;
    };
    let mut buf = [0u16; 512];
    let mut size = buf.len() as u32;
    let res = QueryFullProcessImageNameW(
        handle,
        PROCESS_NAME_WIN32,
        PWSTR(buf.as_mut_ptr()),
        &mut size,
    );
    let _ = CloseHandle(handle);
    if res.is_ok() && size > 0 {
        let full = String::from_utf16_lossy(&buf[..size as usize]);
        let exe = full.rsplit('\\').next().unwrap_or(&full);
        Some(exe.to_ascii_lowercase())
    } else {
        None
    }
}

#[cfg(windows)]
unsafe fn is_window_cloaked(hwnd: HWND) -> bool {
    let mut cloaked: u32 = 0;
    let hr = DwmGetWindowAttribute(
        hwnd,
        DWMWA_CLOAKED,
        &mut cloaked as *mut u32 as *mut c_void,
        std::mem::size_of::<u32>() as u32,
    );
    hr.is_ok() && cloaked != 0
}

#[cfg(windows)]
unsafe fn get_effective_window_rect(hwnd: HWND) -> Option<RECT> {
    let mut ext = RECT::default();
    if DwmGetWindowAttribute(
        hwnd,
        DWMWA_EXTENDED_FRAME_BOUNDS,
        &mut ext as *mut RECT as *mut c_void,
        std::mem::size_of::<RECT>() as u32,
    )
    .is_ok()
        && ext.right > ext.left
        && ext.bottom > ext.top
    {
        return Some(ext);
    }

    let mut wr = RECT::default();
    if GetWindowRect(hwnd, &mut wr).is_ok() && wr.right > wr.left && wr.bottom > wr.top {
        Some(wr)
    } else {
        None
    }
}

#[allow(dead_code)]
unsafe fn is_shell_desktop_or_overlay_class(class_lower: &str) -> bool {
    matches!(
        class_lower,
        "progman"
            | "workerw"
            | "#32769"
            | "shell_traywnd"
            | "shell_secondarytraywnd"
            | "sysshadow"
            | "tooltips_class32"
            | "notifyiconoverflowwindow"
            | "toplevelwindowforoverflowxamlisland"
            | "xamlexplorerhostislandwindow"
            | "xamlexplorerhostislandwindow_wasdk"
            | "taskswitcherwnd"
            | "multitaskingviewframe"
            | "controlcenterwindow"
            | "shell_inputswitchtoplevelwindow"
            | "wnd_startfeed"
            | "traynotifywnd"
            | "tasklistthumbnailwnd"
            | "foregroundstaging"
            | "thumbnaildevicehelperwnd"
            | "systemtray_main"
            | "windows.ui.core.corewindow"
            | "applicationmanager_desktopshellwindow"
            | "edgeuiinputtopwndclass"
            | "dummydwmlistenerwindow"
            | "winit thread event target"
            | "tray_icon_app"
            | "cef-osc-widget"
    )
}

pub fn is_shell_flyout_exe_and_class(exe_lower: Option<&str>, class_lower: &str) -> bool {
    let Some(exe) = exe_lower else {
        return false;
    };
    if matches!(
        exe,
        "startmenuexperiencehost.exe"
            | "searchhost.exe"
            | "searchapp.exe"
            | "shellexperiencehost.exe"
            | "shellhost.exe"
            | "searchui.exe"
            | "textinputhost.exe"
            | "widgets.exe"
            | "widgetservice.exe"
            | "microsoftstartfeedprovider.exe"
    ) {
        return true;
    }
    if exe == "explorer.exe" {
        return matches!(
            class_lower,
            "windows.ui.core.corewindow"
                | "xamlexplorerhostislandwindow"
                | "xamlexplorerhostislandwindow_wasdk"
                | "taskswitcherwnd"
                | "multitaskingviewframe"
                | "controlcenterwindow"
                | "shell_inputswitchtoplevelwindow"
        );
    }
    false
}

#[cfg(windows)]
unsafe fn is_shell_flyout_window(pid: u32, class_lower: &str) -> bool {
    let exe = get_process_exe_lower(pid);
    is_shell_flyout_exe_and_class(exe.as_deref(), class_lower)
}

#[cfg(windows)]
unsafe fn is_window_zero_alpha(hwnd: HWND, ex_style: u32) -> bool {
    if (ex_style & WS_EX_LAYERED.0) == 0 {
        return false;
    }
    let mut cr = COLORREF(0);
    let mut alpha = 255u8;
    let mut flags = Default::default();
    GetLayeredWindowAttributes(hwnd, Some(&mut cr), Some(&mut alpha), Some(&mut flags)).is_ok()
        && (flags.0 & LWA_ALPHA.0 != 0)
        && alpha == 0
}

#[cfg(windows)]
struct SecondaryTaskbarSearch {
    target_monitor: HMONITOR,
    found_hwnd: HWND,
}

#[cfg(windows)]
unsafe extern "system" fn enum_secondary_taskbar_proc(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let state = &mut *(lparam.0 as *mut SecondaryTaskbarSearch);
    let class = get_window_class_lower(hwnd);
    if class == "shell_secondarytraywnd" {
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if hmon == state.target_monitor {
            state.found_hwnd = hwnd;
            return BOOL(0);
        }
    }
    BOOL(1)
}

#[cfg(windows)]
unsafe fn find_secondary_taskbar_for_monitor(target_monitor: HMONITOR) -> HWND {
    use windows::Win32::UI::WindowsAndMessaging::EnumWindows;

    let mut search = SecondaryTaskbarSearch {
        target_monitor,
        found_hwnd: HWND(std::ptr::null_mut()),
    };
    let _ = EnumWindows(
        Some(enum_secondary_taskbar_proc),
        LPARAM(&mut search as *mut SecondaryTaskbarSearch as isize),
    );
    search.found_hwnd
}

#[cfg(windows)]
#[derive(Debug, Clone, Copy)]
struct CachedTaskbarUiaBounds {
    tray_left: Option<i32>,
    apps_right: Option<i32>,
    updated_at: Instant,
}

#[cfg(windows)]
static TASKBAR_UIA_CACHE: OnceLock<Mutex<HashMap<isize, CachedTaskbarUiaBounds>>> = OnceLock::new();
#[cfg(windows)]
static TASKBAR_UIA_IN_FLIGHT: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
fn is_tray_or_clock_uia_element(id_lower: &str, cls_lower: &str) -> bool {
    const TRAY_TOKENS: &[&str] = &[
        "clock",
        "systemtray",
        "notification",
        "trayclock",
        "traynotify",
        "overflow",
        "chevron",
        "showdesktop",
    ];
    TRAY_TOKENS
        .iter()
        .any(|tok| id_lower.contains(tok) || cls_lower.contains(tok))
}

#[cfg(windows)]
fn is_taskbar_app_or_start_uia_element(id_lower: &str, cls_lower: &str) -> bool {
    const APP_TOKENS: &[&str] = &[
        "start",
        "search",
        "taskview",
        "widgets",
        "copilot",
        "chat",
        "tasklist",
        "appid:",
        "experiencetogglebutton",
    ];
    APP_TOKENS
        .iter()
        .any(|tok| id_lower.contains(tok) || cls_lower.contains(tok))
}

#[cfg(windows)]
unsafe fn probe_taskbar_uia_bounds_sync(
    hwnd_val: isize,
    tb: RECT,
    scale: f32,
    detect_tray: bool,
    is_secondary: bool,
) -> (Option<i32>, Option<i32>) {
    if hwnd_val == 0 || tb.right <= tb.left {
        return (None, None);
    }

    let com_hr = CoInitializeEx(None, COINIT_MULTITHREADED);
    let com_initialized = com_hr.is_ok();

    let result = (|| -> Option<(Option<i32>, Option<i32>)> {
        let uia: IUIAutomation =
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()?;
        let root = uia
            .ElementFromHandle(HWND(hwnd_val as *mut c_void))
            .ok()?;
        let cond = uia.CreateTrueCondition().ok()?;
        let elements = root.FindAll(TreeScope_Descendants, &cond).ok()?;
        let count = elements.Length().ok()?;

        let tb_w = (tb.right - tb.left) as f32;
        let max_elem_w = (tb_w * 0.65).max(200.0 * scale);
        let min_tray_left = tb.left + (tb_w * 0.45) as i32;
        let fallback_tray_left =
            tb.right - (if is_secondary { 108.0 } else { 290.0 } * scale) as i32;

        let mut tray_left: Option<i32> = None;
        let mut candidates: Vec<(i32, i32, bool, bool)> = Vec::new();

        for i in 0..count {
            let Ok(el) = elements.GetElement(i) else {
                continue;
            };
            let Ok(br) = el.CurrentBoundingRectangle() else {
                continue;
            };
            let el_left = br.left;
            let el_right = br.right;
            let el_top = br.top;
            let el_bottom = br.bottom;
            let el_w = (el_right - el_left) as f32;

            if el_right <= el_left
                || el_bottom <= el_top
                || el_w <= 1.0
                || el_w > max_elem_w
                || el_right < tb.left
                || el_left > tb.right
            {
                continue;
            }

            let id_lower = el
                .CurrentAutomationId()
                .map(|s| s.to_string().to_lowercase())
                .unwrap_or_default();
            let cls_lower = el
                .CurrentClassName()
                .map(|s| s.to_string().to_lowercase())
                .unwrap_or_default();
            let is_button = el
                .CurrentControlType()
                .map(|ct| ct == UIA_ButtonControlTypeId)
                .unwrap_or(false);

            let is_tray = is_tray_or_clock_uia_element(&id_lower, &cls_lower);
            if detect_tray
                && is_tray
                && el_left > min_tray_left
                && el_left < tb.right
                && el_w < 350.0 * scale
            {
                tray_left = Some(tray_left.map_or(el_left, |cur| cur.min(el_left)));
            }

            if !is_tray {
                let is_app = is_taskbar_app_or_start_uia_element(&id_lower, &cls_lower)
                    || (is_button && el_w <= 180.0 * scale);
                if is_app && el_left >= tb.left - 4 {
                    candidates.push((el_left, el_right, true, is_button));
                }
            }
        }

        let tray_bound = tray_left.unwrap_or(fallback_tray_left);
        let apps_right = candidates
            .into_iter()
            .filter(|&(_l, r, _app, _btn)| r <= tray_bound - (4.0 * scale) as i32)
            .map(|(_l, r, _app, _btn)| r)
            .max();

        Some((tray_left, apps_right))
    })();

    if com_initialized {
        CoUninitialize();
    }

    result.unwrap_or((None, None))
}

#[cfg(windows)]
fn get_cached_taskbar_uia_bounds(
    hwnd_val: isize,
    tb: RECT,
    scale: f32,
    detect_tray: bool,
    is_secondary: bool,
) -> (Option<i32>, Option<i32>) {
    if hwnd_val == 0 {
        return (None, None);
    }

    let cache = TASKBAR_UIA_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut needs_refresh = true;
    let mut cached = (None, None);

    if let Ok(guard) = cache.try_lock() {
        if let Some(entry) = guard.get(&hwnd_val) {
            cached = (entry.tray_left, entry.apps_right);
            if entry.updated_at.elapsed() < Duration::from_millis(1500) {
                needs_refresh = false;
            }
        }
    }

    if needs_refresh
        && TASKBAR_UIA_IN_FLIGHT
            .compare_exchange(false, true, AtomicOrdering::AcqRel, AtomicOrdering::Acquire)
            .is_ok()
    {
        std::thread::spawn(move || {
            let (tray_left, apps_right) = unsafe {
                probe_taskbar_uia_bounds_sync(hwnd_val, tb, scale, detect_tray, is_secondary)
            };
            let cache = TASKBAR_UIA_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
            if let Ok(mut guard) = cache.lock() {
                guard.insert(
                    hwnd_val,
                    CachedTaskbarUiaBounds {
                        tray_left,
                        apps_right,
                        updated_at: Instant::now(),
                    },
                );
            }
            TASKBAR_UIA_IN_FLIGHT.store(false, AtomicOrdering::Release);
        });
    }

    cached
}

impl TaskbarGeometry {
    #[cfg(windows)]
    pub fn detect() -> Option<Self> {
        unsafe {
            // 1. Prefer live Shell_TrayWnd window geometry in physical pixels (accurate under PerMonitorV2)
            if let Ok(taskbar_hwnd) = FindWindowW(w!("Shell_TrayWnd"), None) {
                if !taskbar_hwnd.0.is_null() && IsWindow(taskbar_hwnd).as_bool() {
                    let mut taskbar_rect = RECT::default();
                    if GetWindowRect(taskbar_hwnd, &mut taskbar_rect).is_ok()
                        && taskbar_rect.right > taskbar_rect.left
                        && taskbar_rect.bottom > taskbar_rect.top
                    {
                        let tray_hwnd = FindWindowExW(
                            taskbar_hwnd,
                            HWND(std::ptr::null_mut()),
                            w!("TrayNotifyWnd"),
                            None,
                        )
                        .ok();
                        let mut tray_rect = None;
                        if let Some(tray) = tray_hwnd {
                            if !tray.0.is_null() {
                                let mut r = RECT::default();
                                if GetWindowRect(tray, &mut r).is_ok() && r.right > r.left {
                                    tray_rect = Some(r);
                                }
                            }
                        }
                        let hmon = MonitorFromWindow(taskbar_hwnd, MONITOR_DEFAULTTOPRIMARY);
                        let (monitor_rect, dpi_scale) = get_monitor_rect_and_scale(hmon);
                        let (uia_tray_left, apps_right) = get_cached_taskbar_uia_bounds(
                            taskbar_hwnd.0 as isize,
                            taskbar_rect,
                            dpi_scale,
                            tray_rect.is_none(),
                            false,
                        );
                        if tray_rect.is_none() {
                            if let Some(tl) = uia_tray_left {
                                tray_rect = Some(RECT {
                                    left: tl,
                                    top: taskbar_rect.top,
                                    right: taskbar_rect.right,
                                    bottom: taskbar_rect.bottom,
                                });
                            }
                        }
                        return Some(Self {
                            taskbar_rect,
                            tray_rect,
                            apps_right,
                            is_secondary: false,
                            taskbar_hwnd: taskbar_hwnd.0 as isize,
                            monitor_rect,
                            dpi_scale,
                        });
                    }
                }
            }

            // 2. Fallback to official Windows Shell AppBar API
            let mut abd = APPBARDATA {
                cbSize: std::mem::size_of::<APPBARDATA>() as u32,
                ..Default::default()
            };
            let res = SHAppBarMessage(ABM_GETTASKBARPOS, &mut abd);
            if res != 0 && abd.rc.right > abd.rc.left && abd.rc.bottom > abd.rc.top {
                let hmon = MonitorFromRect(&abd.rc, MONITOR_DEFAULTTOPRIMARY);
                let (monitor_rect, dpi_scale) = get_monitor_rect_and_scale(hmon);
                return Some(Self {
                    taskbar_rect: abd.rc,
                    tray_rect: None,
                    apps_right: None,
                    is_secondary: false,
                    taskbar_hwnd: 0,
                    monitor_rect,
                    dpi_scale,
                });
            }

            // 3. Headless / fallback to primary screen bottom 48px
            let screen_w = GetSystemMetrics(SM_CXSCREEN);
            let screen_h = GetSystemMetrics(SM_CYSCREEN);
            if screen_w > 0 && screen_h > 0 {
                return Some(Self {
                    taskbar_rect: RECT {
                        left: 0,
                        top: screen_h - 48,
                        right: screen_w,
                        bottom: screen_h,
                    },
                    tray_rect: None,
                    apps_right: None,
                    is_secondary: false,
                    taskbar_hwnd: 0,
                    monitor_rect: RECT {
                        left: 0,
                        top: 0,
                        right: screen_w,
                        bottom: screen_h,
                    },
                    dpi_scale: 1.0,
                });
            }

            None
        }
    }

    #[cfg(target_os = "macos")]
    pub fn detect() -> Option<Self> {
        super::macos_taskbar::detect()
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn detect() -> Option<Self> {
        Some(Self {
            taskbar_rect: RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 28,
            },
            tray_rect: Some(RECT {
                left: 1720,
                top: 0,
                right: 1920,
                bottom: 28,
            }),
            apps_right: None,
            is_secondary: false,
            taskbar_hwnd: 0,
            monitor_rect: RECT {
                left: 0,
                top: 0,
                right: 1920,
                bottom: 1080,
            },
            dpi_scale: 1.0,
        })
    }

    /// Detects taskbars on ALL active connected monitors (primary and all secondaries).
    #[cfg(windows)]
    pub fn detect_all() -> Vec<MonitorTaskbarGeometry> {
        let mut results = Vec::new();
        unsafe {
            let mut monitors: Vec<HMONITOR> = Vec::new();
            let _ = EnumDisplayMonitors(
                HDC(std::ptr::null_mut()),
                None,
                Some(monitor_enum_proc),
                LPARAM(&mut monitors as *mut _ as isize),
            );

            if monitors.is_empty() {
                if let Some(primary) = Self::detect() {
                    results.push(MonitorTaskbarGeometry {
                        monitor_id: 0,
                        is_primary: true,
                        monitor_rect: primary.monitor_rect,
                        work_rect: primary.monitor_rect,
                        geometry: primary,
                    });
                }
                return results;
            }

            for (idx, &hmon) in monitors.iter().enumerate() {
                let mut mi = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                if !GetMonitorInfoW(hmon, &mut mi).as_bool() {
                    continue;
                }

                let is_primary = (mi.dwFlags & MONITORINFOF_PRIMARY) != 0;
                let dpi_scale = get_monitor_rect_and_scale(hmon).1;

                if is_primary {
                    let geom = Self::detect().unwrap_or_else(|| Self {
                        taskbar_rect: RECT {
                            left: mi.rcMonitor.left,
                            top: mi.rcMonitor.bottom - (48.0 * dpi_scale) as i32,
                            right: mi.rcMonitor.right,
                            bottom: mi.rcMonitor.bottom,
                        },
                        tray_rect: None,
                        apps_right: None,
                        is_secondary: false,
                        taskbar_hwnd: 0,
                        monitor_rect: mi.rcMonitor,
                        dpi_scale,
                    });
                    results.push(MonitorTaskbarGeometry {
                        monitor_id: idx,
                        is_primary: true,
                        monitor_rect: mi.rcMonitor,
                        work_rect: mi.rcWork,
                        geometry: geom,
                    });
                } else {
                    let secondary_tb = find_secondary_taskbar_for_monitor(hmon);
                    let (taskbar_rect, taskbar_hwnd, tray_rect, apps_right) = if !secondary_tb.0.is_null() && IsWindow(secondary_tb).as_bool() {
                        let mut r = RECT::default();
                        if GetWindowRect(secondary_tb, &mut r).is_ok() && r.right > r.left {
                            let mut tray_r = None;
                            let max_tray_w = (((r.right - r.left) as f32) * 0.55) as i32;
                            let mut child = FindWindowExW(secondary_tb, HWND(std::ptr::null_mut()), None, None).ok();
                            while let Some(ch) = child {
                                if !ch.0.is_null() {
                                    let mut cr = RECT::default();
                                    if GetWindowRect(ch, &mut cr).is_ok()
                                        && cr.right > cr.left
                                        && (cr.right - cr.left) < max_tray_w
                                        && cr.right >= r.right - (25.0 * dpi_scale) as i32
                                        && cr.left > r.left + (50.0 * dpi_scale) as i32
                                    {
                                        tray_r = Some(cr);
                                        break;
                                    }
                                }
                                child = FindWindowExW(secondary_tb, ch, None, None).ok();
                            }
                            let (uia_tray_left, apps_r) = get_cached_taskbar_uia_bounds(
                                secondary_tb.0 as isize,
                                r,
                                dpi_scale,
                                tray_r.is_none(),
                                true,
                            );
                            if tray_r.is_none() {
                                if let Some(tl) = uia_tray_left {
                                    tray_r = Some(RECT {
                                        left: tl,
                                        top: r.top,
                                        right: r.right,
                                        bottom: r.bottom,
                                    });
                                }
                            }
                            (r, secondary_tb.0 as isize, tray_r, apps_r)
                        } else {
                            (
                                Self::fallback_taskbar_rect_for_monitor(mi.rcMonitor, mi.rcWork, dpi_scale),
                                0,
                                None,
                                None,
                            )
                        }
                    } else {
                        (
                            Self::fallback_taskbar_rect_for_monitor(mi.rcMonitor, mi.rcWork, dpi_scale),
                            0,
                            None,
                            None,
                        )
                    };

                    results.push(MonitorTaskbarGeometry {
                        monitor_id: idx,
                        is_primary: false,
                        monitor_rect: mi.rcMonitor,
                        work_rect: mi.rcWork,
                        geometry: TaskbarGeometry {
                            taskbar_rect,
                            tray_rect,
                            apps_right,
                            is_secondary: true,
                            taskbar_hwnd,
                            monitor_rect: mi.rcMonitor,
                            dpi_scale,
                        },
                    });
                }
            }
        }

        results
    }

    #[cfg(target_os = "macos")]
    pub fn detect_all() -> Vec<MonitorTaskbarGeometry> {
        super::macos_taskbar::detect_all()
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn detect_all() -> Vec<MonitorTaskbarGeometry> {
        if let Some(geom) = Self::detect() {
            vec![MonitorTaskbarGeometry {
                monitor_id: 0,
                is_primary: true,
                monitor_rect: geom.monitor_rect,
                work_rect: RECT {
                    left: 0,
                    top: 28,
                    right: 1920,
                    bottom: 1080,
                },
                geometry: geom,
            }]
        } else {
            Vec::new()
        }
    }

    pub fn fallback_taskbar_rect_for_monitor(rc_mon: RECT, rc_work: RECT, dpi_scale: f32) -> RECT {
        if rc_work.bottom < rc_mon.bottom {
            RECT {
                left: rc_mon.left,
                top: rc_work.bottom,
                right: rc_mon.right,
                bottom: rc_mon.bottom,
            }
        } else if rc_work.top > rc_mon.top {
            RECT {
                left: rc_mon.left,
                top: rc_mon.top,
                right: rc_mon.right,
                bottom: rc_work.top,
            }
        } else if rc_work.left > rc_mon.left {
            RECT {
                left: rc_mon.left,
                top: rc_mon.top,
                right: rc_work.left,
                bottom: rc_mon.bottom,
            }
        } else if rc_work.right < rc_mon.right {
            RECT {
                left: rc_work.right,
                top: rc_mon.top,
                right: rc_mon.right,
                bottom: rc_mon.bottom,
            }
        } else {
            let tb_h = (48.0 * dpi_scale).round() as i32;
            RECT {
                left: rc_mon.left,
                top: rc_mon.bottom - tb_h,
                right: rc_mon.right,
                bottom: rc_mon.bottom,
            }
        }
    }

    #[cfg(windows)]
    pub fn is_custom_rect_on_any_monitor(x: f32, y: f32, w: f32, h: f32) -> bool {
        if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() {
            return false;
        }
        if x == 0.0 && y == 0.0 {
            return false;
        }
        let rc = RECT {
            left: x.round() as i32,
            top: y.round() as i32,
            right: (x + w.max(40.0)).round() as i32,
            bottom: (y + h.max(20.0)).round() as i32,
        };
        unsafe { !MonitorFromRect(&rc, MONITOR_DEFAULTTONULL).is_invalid() }
    }

    #[cfg(target_os = "macos")]
    pub fn is_custom_rect_on_any_monitor(x: f32, y: f32, w: f32, h: f32) -> bool {
        super::macos_taskbar::is_custom_rect_on_any_monitor(x, y, w, h)
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn is_custom_rect_on_any_monitor(x: f32, y: f32, _w: f32, _h: f32) -> bool {
        x >= 0.0 && y >= 0.0
    }

    #[cfg(windows)]
    pub fn dpi_scale_for_rect(rect: RECT) -> f32 {
        unsafe {
            let hmon = MonitorFromRect(&rect, MONITOR_DEFAULTTONEAREST);
            get_monitor_rect_and_scale(hmon).1
        }
    }

    #[cfg(target_os = "macos")]
    pub fn dpi_scale_for_rect(rect: RECT) -> f32 {
        super::macos_taskbar::dpi_scale_for_rect(rect)
    }

    #[cfg(not(any(windows, target_os = "macos")))]
    pub fn dpi_scale_for_rect(_rect: RECT) -> f32 {
        1.0
    }

    /// Computes physical pixel `(x, y)` for the dock given logical width/height.
    pub fn calculate_dock_position(
        &self,
        mode: DockPositionMode,
        logical_dock_width: f32,
        logical_dock_height: f32,
        custom_x: f32,
        custom_y: f32,
    ) -> (f32, f32) {
        self.calculate_dock_position_scaled(
            mode,
            (logical_dock_width, logical_dock_height),
            (custom_x, custom_y),
            self.dpi_scale,
            Self::is_custom_rect_on_any_monitor,
        )
    }

    pub fn calculate_dock_position_scaled<F>(
        &self,
        mode: DockPositionMode,
        logical_size: (f32, f32),
        custom_pos: (f32, f32),
        scale: f32,
        is_custom_valid: F,
    ) -> (f32, f32)
    where
        F: Fn(f32, f32, f32, f32) -> bool,
    {
        let (logical_dock_width, logical_dock_height) = logical_size;
        let (custom_x, custom_y) = custom_pos;
        let scale = scale.clamp(0.75, 4.0);
        let phys_w = logical_dock_width * scale;
        let phys_h = logical_dock_height * scale;

        let tb = &self.taskbar_rect;
        let tb_h = (tb.bottom - tb.top) as f32;
        let clamped_h = phys_h.min((tb_h - 4.0).max(16.0));
        let center_y = tb.top as f32 + (tb_h - clamped_h) / 2.0;

        let fallback_tray_reserve = if self.is_secondary {
            108.0 * scale
        } else {
            290.0 * scale
        };
        let min_tray_left = tb.left + (if self.is_secondary { 60.0 } else { 120.0 } * scale) as i32;

        match mode {
            DockPositionMode::TaskbarLeftOfTray => {
                let tray_left = if let Some(tray) = &self.tray_rect {
                    if tray.right > tray.left && tray.left > min_tray_left && tray.left < tb.right {
                        tray.left as f32
                    } else {
                        tb.right as f32 - fallback_tray_reserve
                    }
                } else {
                    tb.right as f32 - fallback_tray_reserve
                };
                let target_x = (tray_left - phys_w - (12.0 * scale))
                    .max(tb.left as f32 + (8.0 * scale));
                (target_x, center_y)
            }
            DockPositionMode::TaskbarRight => {
                let target_x =
                    (tb.right as f32 - phys_w - (12.0 * scale)).max(tb.left as f32 + (8.0 * scale));
                (target_x, center_y)
            }
            DockPositionMode::TaskbarLeft => {
                let target_x = tb.left as f32 + (65.0 * scale);
                (target_x, center_y)
            }
            DockPositionMode::Custom => {
                if is_custom_valid(custom_x, custom_y, phys_w, phys_h) {
                    (custom_x, custom_y)
                } else {
                    self.calculate_dock_position_scaled(
                        DockPositionMode::TaskbarLeftOfTray,
                        (logical_dock_width, logical_dock_height),
                        (0.0, 0.0),
                        scale,
                        is_custom_valid,
                    )
                }
            }
        }
    }

    /// Returns the maximum logical width available for the pill between the taskbar's
    /// app icons (`apps_right`) and the system tray/clock (`tray_rect`), if known.
    pub fn available_logical_width(&self, mode: DockPositionMode, scale: f32) -> Option<f32> {
        if mode != DockPositionMode::TaskbarLeftOfTray {
            return None;
        }
        let scale = scale.clamp(0.75, 4.0);
        let tb = &self.taskbar_rect;
        let fallback_tray_reserve = if self.is_secondary {
            108.0 * scale
        } else {
            290.0 * scale
        };
        let min_tray_left = tb.left + (if self.is_secondary { 60.0 } else { 120.0 } * scale) as i32;
        let tray_left = if let Some(tray) = &self.tray_rect {
            if tray.right > tray.left && tray.left > min_tray_left && tray.left < tb.right {
                tray.left as f32
            } else {
                tb.right as f32 - fallback_tray_reserve
            }
        } else {
            tb.right as f32 - fallback_tray_reserve
        };

        let apps_right = self.apps_right?;
        if apps_right <= tb.left || apps_right >= tb.right {
            return None;
        }
        let margin_left = 10.0 * scale;
        let margin_right = 12.0 * scale;
        let avail_phys = (tray_left - margin_right) - (apps_right as f32 + margin_left);
        Some((avail_phys / scale).max(36.0))
    }

    /// Checks whether the taskbar on the dock's target monitor is actually visible and unobstructed.
    #[cfg(windows)]
    pub fn should_dock_be_visible(
        mode: DockPositionMode,
        dock_phys_rect: RECT,
        our_pid: u32,
    ) -> bool {
        unsafe {
            let (target_monitor, tb_hwnd, require_taskbar_window) = match mode {
                DockPositionMode::Custom => {
                    let hmon = MonitorFromRect(&dock_phys_rect, MONITOR_DEFAULTTONEAREST);
                    let mut tb = HWND(std::ptr::null_mut());
                    if let Ok(primary_tb) = FindWindowW(w!("Shell_TrayWnd"), None) {
                        if !primary_tb.0.is_null()
                            && MonitorFromWindow(primary_tb, MONITOR_DEFAULTTOPRIMARY) == hmon
                        {
                            tb = primary_tb;
                        }
                    }
                    if tb.0.is_null() {
                        tb = find_secondary_taskbar_for_monitor(hmon);
                    }
                    (hmon, tb, false)
                }
                _ => {
                    let Ok(primary_tb) = FindWindowW(w!("Shell_TrayWnd"), None) else {
                        return false;
                    };
                    if primary_tb.0.is_null() || !IsWindow(primary_tb).as_bool() {
                        return false;
                    }
                    let hmon = MonitorFromWindow(primary_tb, MONITOR_DEFAULTTOPRIMARY);
                    (hmon, primary_tb, true)
                }
            };
            Self::should_dock_be_visible_for_target(
                target_monitor,
                tb_hwnd,
                require_taskbar_window,
                true,
                dock_phys_rect,
                our_pid,
            )
        }
    }

    /// Checks whether a secondary monitor's taskbar and dock pill are visible and unobstructed.
    /// Unlike `should_dock_be_visible`, this checks the monitor containing `dock_phys_rect`
    /// rather than the primary monitor's `Shell_TrayWnd` or global D3D fullscreen state.
    #[cfg(windows)]
    pub fn should_secondary_dock_be_visible(dock_phys_rect: RECT, our_pid: u32) -> bool {
        unsafe {
            let hmon = MonitorFromRect(&dock_phys_rect, MONITOR_DEFAULTTONEAREST);
            let tb = find_secondary_taskbar_for_monitor(hmon);
            Self::should_dock_be_visible_for_target(
                hmon,
                tb,
                true,
                false,
                dock_phys_rect,
                our_pid,
            )
        }
    }

    #[cfg(windows)]
    unsafe fn should_dock_be_visible_for_target(
        target_monitor: HMONITOR,
        tb_hwnd: HWND,
        require_taskbar_window: bool,
        check_global_d3d_fullscreen: bool,
        dock_phys_rect: RECT,
        our_pid: u32,
    ) -> bool {

            let (monitor_rect, _) = get_monitor_rect_and_scale(target_monitor);

            let (taskbar_rect, taskbar_visible, taskbar_cloaked) =
                if !tb_hwnd.0.is_null() && IsWindow(tb_hwnd).as_bool() {
                    let mut r = RECT::default();
                    let rect_opt = if GetWindowRect(tb_hwnd, &mut r).is_ok() {
                        Some(r)
                    } else {
                        None
                    };
                    let tb_ex = GetWindowLongW(tb_hwnd, GWL_EXSTYLE) as u32;
                    let tb_vis =
                        IsWindowVisible(tb_hwnd).as_bool() && !is_window_zero_alpha(tb_hwnd, tb_ex);
                    (rect_opt, tb_vis, is_window_cloaked(tb_hwnd))
                } else {
                    (None, false, false)
                };

            // Quick bailout if taskbar itself is absent/hidden/auto-hid
            if require_taskbar_window {
                let Some(tb_r) = taskbar_rect else {
                    return false;
                };
                if !taskbar_visible || taskbar_cloaked {
                    return false;
                }
                if let Some(vis) = rect_intersection(tb_r, monitor_rect) {
                    if (vis.right - vis.left) < 16 || (vis.bottom - vis.top) < 16 {
                        return false;
                    }
                } else {
                    return false;
                }
            }

            // Check if an active fullscreen app (YouTube/video player, web browser, borderless game, or F11 window)
            // is active on target_monitor. Web browsers and video players do NOT trigger QUNS_RUNNING_D3D_FULL_SCREEN.
            let mut is_fullscreen_app_active = false;
            let mut fg_is_desktop_or_taskbar = false;

            let fg = GetForegroundWindow();
            if !fg.0.is_null() {
                let fg_class = get_window_class_lower(fg);
                fg_is_desktop_or_taskbar = matches!(
                    fg_class.as_str(),
                    "progman" | "workerw" | "shell_traywnd" | "shell_secondarytraywnd"
                );
                if fg != GetDesktopWindow()
                    && fg != GetShellWindow()
                    && MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST) == target_monitor
                {
                    let mut fg_pid = 0u32;
                    GetWindowThreadProcessId(fg, Some(&mut fg_pid));
                    if fg_pid != 0 && fg_pid != our_pid {
                        if !is_shell_desktop_or_overlay_class(&fg_class)
                            && !is_shell_flyout_window(fg_pid, &fg_class)
                            && !is_window_cloaked(fg)
                        {
                            if let Some(fg_rect) = get_effective_window_rect(fg) {
                                if rect_covers_monitor(fg_rect, monitor_rect) {
                                    is_fullscreen_app_active = true;
                                }
                            }
                        }
                    }
                }
            }

            if check_global_d3d_fullscreen
                && !is_fullscreen_app_active
                && !fg_is_desktop_or_taskbar
            {
                if let Ok(state) = SHQueryUserNotificationState() {
                    if state == QUNS_RUNNING_D3D_FULL_SCREEN {
                        is_fullscreen_app_active = true;
                    }
                }
            }

            // Also check top-level windows for multi-monitor or background fullscreen videos/apps on target_monitor
            if !is_fullscreen_app_active {
                let mut cur = GetTopWindow(None).unwrap_or(HWND(std::ptr::null_mut()));
                let mut steps = 0usize;
                while !cur.0.is_null() && steps < 64 {
                    steps += 1;
                    // Windows below this monitor's taskbar in Z-order (e.g. after Win+D) cannot cover it
                    if !tb_hwnd.0.is_null() && cur == tb_hwnd {
                        break;
                    }
                    let next = GetWindow(cur, GW_HWNDNEXT).unwrap_or(HWND(std::ptr::null_mut()));
                    if IsWindowVisible(cur).as_bool() && !IsIconic(cur).as_bool() {
                        let mut pid = 0u32;
                        GetWindowThreadProcessId(cur, Some(&mut pid));
                        if pid != 0 && pid != our_pid {
                            let ex_style = GetWindowLongW(cur, GWL_EXSTYLE) as u32;
                            let is_clickthrough = (ex_style & WS_EX_LAYERED.0 != 0)
                                && (ex_style & WS_EX_TRANSPARENT.0 != 0);
                            if !is_clickthrough && !is_window_zero_alpha(cur, ex_style) {
                                let class = get_window_class_lower(cur);
                                if !is_shell_desktop_or_overlay_class(&class)
                                    && !is_shell_flyout_window(pid, &class)
                                    && !is_window_cloaked(cur)
                                    && MonitorFromWindow(cur, MONITOR_DEFAULTTONEAREST)
                                        == target_monitor
                                {
                                    if let Some(rect) = get_effective_window_rect(cur) {
                                        if rect_covers_monitor(rect, monitor_rect) {
                                            is_fullscreen_app_active = true;
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    cur = next;
                }
            }

            if is_fullscreen_app_active {
                return false;
            }

            // Collect windows above the taskbar in Z-order
            let mut windows_above = Vec::new();
            if !tb_hwnd.0.is_null() && IsWindow(tb_hwnd).as_bool() {
                // When we have a live taskbar window, walk strictly UPWARDS from tb_hwnd using GW_HWNDPREV.
                // Every window in tb_hwnd's PREV chain is physically above the taskbar, avoiding leaks
                // into non-topmost background apps (like overlays, browsers, or games).
                let mut cur = GetWindow(tb_hwnd, GW_HWNDPREV).unwrap_or(HWND(std::ptr::null_mut()));
                let mut steps = 0usize;
                while !cur.0.is_null() && steps < 256 {
                    steps += 1;
                    let next = GetWindow(cur, GW_HWNDPREV).unwrap_or(HWND(std::ptr::null_mut()));

                    if IsWindowVisible(cur).as_bool() && !IsIconic(cur).as_bool() {
                        let mut pid = 0u32;
                        GetWindowThreadProcessId(cur, Some(&mut pid));
                        if pid != 0 && pid != our_pid {
                            let ex_style = GetWindowLongW(cur, GWL_EXSTYLE) as u32;
                            let is_clickthrough = (ex_style & WS_EX_LAYERED.0 != 0)
                                && (ex_style & WS_EX_TRANSPARENT.0 != 0);
                            let is_zero_alpha = !is_clickthrough && is_window_zero_alpha(cur, ex_style);

                            if !is_clickthrough && !is_zero_alpha {
                                let class = get_window_class_lower(cur);
                                if !is_shell_desktop_or_overlay_class(&class) && !is_window_cloaked(cur)
                                {
                                    if let Some(rect) = get_effective_window_rect(cur) {
                                        if rect_intersection(rect, monitor_rect).is_some()
                                            && (rect.right - rect.left) >= 16
                                            && (rect.bottom - rect.top) >= 16
                                        {
                                            let might_occlude = rect_covers_monitor(rect, monitor_rect)
                                                || taskbar_rect
                                                    .and_then(|tb_r| rect_intersection(rect, tb_r))
                                                    .is_some();
                                            let skip_flyout =
                                                might_occlude && is_shell_flyout_window(pid, &class);
                                            if !skip_flyout {
                                                windows_above.push(CandidateWindowRect {
                                                    rect,
                                                    is_menu_or_tooltip: class == "#32768",
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    cur = next;
                }
            } else {
                // Secondary monitor without taskbar: walk downwards from top window within TOPMOST band only
                let mut cur = GetTopWindow(None).unwrap_or(HWND(std::ptr::null_mut()));
                let mut steps = 0usize;
                while !cur.0.is_null() && steps < 256 {
                    steps += 1;
                    let next = GetWindow(cur, GW_HWNDNEXT).unwrap_or(HWND(std::ptr::null_mut()));
                    let ex_style = GetWindowLongW(cur, GWL_EXSTYLE) as u32;
                    if (ex_style & WS_EX_TOPMOST.0) == 0 {
                        // Cease scan when leaving the topmost band
                        break;
                    }

                    if IsWindowVisible(cur).as_bool() && !IsIconic(cur).as_bool() {
                        let mut pid = 0u32;
                        GetWindowThreadProcessId(cur, Some(&mut pid));
                        if pid != 0 && pid != our_pid {
                            let is_clickthrough = (ex_style & WS_EX_LAYERED.0 != 0)
                                && (ex_style & WS_EX_TRANSPARENT.0 != 0);
                            let is_zero_alpha = !is_clickthrough && is_window_zero_alpha(cur, ex_style);

                            if !is_clickthrough && !is_zero_alpha {
                                let class = get_window_class_lower(cur);
                                if !is_shell_desktop_or_overlay_class(&class) && !is_window_cloaked(cur)
                                {
                                    if let Some(rect) = get_effective_window_rect(cur) {
                                        if rect_intersection(rect, monitor_rect).is_some()
                                            && (rect.right - rect.left) >= 16
                                            && (rect.bottom - rect.top) >= 16
                                        {
                                            let might_occlude = rect_covers_monitor(rect, monitor_rect)
                                                || rect_intersection(rect, dock_phys_rect).is_some();
                                            let skip_flyout =
                                                might_occlude && is_shell_flyout_window(pid, &class);
                                            if !skip_flyout {
                                                windows_above.push(CandidateWindowRect {
                                                    rect,
                                                    is_menu_or_tooltip: class == "#32768",
                                                });
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    cur = next;
                }
            }

            let input = MonitorVisibilityInput {
                monitor_rect,
                taskbar_rect,
                taskbar_visible,
                taskbar_cloaked,
                require_taskbar_window,
                windows_above_taskbar: windows_above,
                quns_d3d_fullscreen: is_fullscreen_app_active,
                dock_rect: dock_phys_rect,
            };

            evaluate_dock_should_be_visible(&input)
    }

    #[cfg(not(windows))]
    pub fn should_dock_be_visible(
        _mode: DockPositionMode,
        _dock_phys_rect: RECT,
        _our_pid: u32,
    ) -> bool {
        true
    }

    #[cfg(not(windows))]
    pub fn should_secondary_dock_be_visible(_dock_phys_rect: RECT, _our_pid: u32) -> bool {
        true
    }

    /// Legacy convenience wrapper kept accurate via the new occlusion engine.
    #[allow(dead_code)]
    pub fn is_fullscreen_app_active() -> bool {
        let tb = Self::detect();
        let rect = tb.as_ref().map(|g| g.taskbar_rect).unwrap_or(RECT {
            left: 0,
            top: 1392,
            right: 120,
            bottom: 1424,
        });
        !Self::should_dock_be_visible(
            DockPositionMode::TaskbarLeftOfTray,
            rect,
            std::process::id(),
        )
    }
}

/// Ensures the overlay window has `WS_EX_TOOLWINDOW | WS_EX_TOPMOST` and NOT `WS_EX_APPWINDOW`.
#[cfg(windows)]
pub fn apply_overlay_ex_style(hwnd_val: isize) {
    if hwnd_val == 0 {
        return;
    }
    unsafe {
        let hwnd = HWND(hwnd_val as *mut c_void);
        if !IsWindow(hwnd).as_bool() {
            return;
        }
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE);
        let desired =
            (ex | WS_EX_TOOLWINDOW.0 as i32 | WS_EX_TOPMOST.0 as i32) & !(WS_EX_APPWINDOW.0 as i32);
        if desired != ex {
            SetWindowLongW(hwnd, GWL_EXSTYLE, desired);
            let _ = SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
}

#[cfg(windows)]
pub fn make_window_transparent(hwnd_val: isize) {
    if hwnd_val == 0 {
        return;
    }
    unsafe {
        let hwnd = HWND(hwnd_val as *mut c_void);
        if !IsWindow(hwnd).as_bool() {
            return;
        }
        let hrgn = CreateRectRgn(0, 0, -1, -1);
        let bb = DWM_BLURBEHIND {
            dwFlags: DWM_BB_ENABLE | DWM_BB_BLURREGION,
            fEnable: BOOL(1),
            hRgnBlur: hrgn,
            fTransitionOnMaximized: BOOL(0),
        };
        let _ = DwmEnableBlurBehindWindow(hwnd, &bb);
        let _ = DeleteObject(hrgn);
    }
}

#[cfg(windows)]
unsafe fn is_dock_above_taskbar(our_hwnd: HWND, tb_hwnd: HWND) -> bool {
    let mut cur = GetWindow(tb_hwnd, GW_HWNDPREV).unwrap_or(HWND(std::ptr::null_mut()));
    let mut steps = 0usize;
    while !cur.0.is_null() && steps < 64 {
        if cur == our_hwnd {
            return true;
        }
        cur = GetWindow(cur, GW_HWNDPREV).unwrap_or(HWND(std::ptr::null_mut()));
        steps += 1;
    }
    false
}

/// Ensures `our_hwnd` maintains `HWND_TOPMOST` and sits physically ABOVE `tb_hwnd` in Z-order.
#[cfg(windows)]
pub fn ensure_window_above_taskbar(our_hwnd_val: isize, tb_hwnd_val: isize) {
    if our_hwnd_val == 0 {
        return;
    }
    unsafe {
        let our_hwnd = HWND(our_hwnd_val as *mut c_void);
        if !IsWindow(our_hwnd).as_bool() {
            return;
        }

        let tb_hwnd = HWND(tb_hwnd_val as *mut c_void);
        if !tb_hwnd.0.is_null() && IsWindow(tb_hwnd).as_bool() {
            // Setting Shell_TrayWnd as the OWNER of our dock window permanently guarantees
            // in the Windows DWM window manager that BatteryDock stays above the taskbar,
            // even when Windows Search, Start Menu, or flyouts gain foreground focus!
            let current_owner = GetWindow(our_hwnd, GW_OWNER);
            if current_owner != Ok(tb_hwnd) {
                let _ = SetWindowLongPtrW(our_hwnd, GWLP_HWNDPARENT, tb_hwnd.0 as isize);
            }
        }

        let our_ex = GetWindowLongW(our_hwnd, GWL_EXSTYLE);
        let has_topmost = (our_ex & WS_EX_TOPMOST.0 as i32) != 0;

        let is_above = if !tb_hwnd.0.is_null() && IsWindow(tb_hwnd).as_bool() {
            is_dock_above_taskbar(our_hwnd, tb_hwnd)
        } else {
            has_topmost
        };

        if !has_topmost || !is_above {
            let _ = SetWindowPos(
                our_hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(windows)]
pub fn ensure_window_above_monitor_taskbar(our_hwnd_val: isize, target_rect: RECT) {
    if our_hwnd_val == 0 {
        return;
    }
    unsafe {
        let hmon = MonitorFromRect(&target_rect, MONITOR_DEFAULTTONEAREST);
        let mut tb = HWND(std::ptr::null_mut());
        if let Ok(primary_tb) = FindWindowW(w!("Shell_TrayWnd"), None) {
            if !primary_tb.0.is_null()
                && MonitorFromWindow(primary_tb, MONITOR_DEFAULTTOPRIMARY) == hmon
            {
                tb = primary_tb;
            }
        }
        if tb.0.is_null() {
            tb = find_secondary_taskbar_for_monitor(hmon);
        }
        if !tb.0.is_null() {
            ensure_window_above_taskbar(our_hwnd_val, tb.0 as isize);
        } else {
            // Ensure TOPMOST even on a monitor with no taskbar
            let our_hwnd = HWND(our_hwnd_val as *mut c_void);
            if IsWindow(our_hwnd).as_bool() {
                let our_ex = GetWindowLongW(our_hwnd, GWL_EXSTYLE);
                if (our_ex & WS_EX_TOPMOST.0 as i32) == 0 {
                    let _ = SetWindowPos(
                        our_hwnd,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    );
                }
            }
        }
    }
}

/// Promotes the window into standalone TOPMOST HUD mode, detaching any `Shell_TrayWnd` owner
/// so the overlay floats cleanly above fullscreen/borderless games instead of staying tied
/// to the hidden taskbar.
#[cfg(windows)]
pub fn ensure_window_topmost_standalone(our_hwnd_val: isize) {
    if our_hwnd_val == 0 {
        return;
    }
    unsafe {
        let our_hwnd = HWND(our_hwnd_val as *mut c_void);
        if !IsWindow(our_hwnd).as_bool() {
            return;
        }
        if let Ok(owner) = GetWindow(our_hwnd, GW_OWNER) {
            if !owner.0.is_null() {
                let _ = SetWindowLongPtrW(our_hwnd, GWLP_HWNDPARENT, 0);
            }
        }
        let _ = SetWindowPos(
            our_hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// Returns the monitor rect and DPI scale of the currently active foreground window,
/// falling back to the primary monitor if unavailable.
#[cfg(windows)]
pub fn get_active_foreground_monitor_info(fallback_rect: RECT, fallback_dpi: f32) -> (RECT, f32) {
    unsafe {
        let fg = GetForegroundWindow();
        if !fg.0.is_null() && IsWindow(fg).as_bool() {
            let hmon = MonitorFromWindow(fg, MONITOR_DEFAULTTONEAREST);
            if !hmon.is_invalid() {
                let (rect, scale) = get_monitor_rect_and_scale(hmon);
                if rect.right > rect.left && rect.bottom > rect.top {
                    return (rect, scale);
                }
            }
        }
    }
    (fallback_rect, fallback_dpi)
}

/// Pure, DPI-aware physical rect calculator for the Gaming / Fullscreen HUD Overlay.
#[allow(clippy::too_many_arguments)]
pub fn calculate_overlay_physical_rect(
    monitor_rect: RECT,
    dpi_scale: f32,
    logical_w: f32,
    logical_h: f32,
    corner: OverlayCorner,
    margin_logical: f32,
    custom_x_pct: f32,
    custom_y_pct: f32,
) -> (RECT, i32, i32) {
    let scale = dpi_scale.clamp(0.75, 4.0);
    let phys_w = (logical_w * scale).round().max(32.0) as i32;
    let phys_h = (logical_h * scale).round().max(16.0) as i32;
    let margin = (margin_logical.clamp(0.0, 200.0) * scale).round() as i32;

    let min_x = monitor_rect.left;
    let min_y = monitor_rect.top;
    let max_x = (monitor_rect.right - phys_w).max(min_x);
    let max_y = (monitor_rect.bottom - phys_h).max(min_y);

    let (raw_x, raw_y) = match corner {
        OverlayCorner::TopLeft => (min_x + margin, min_y + margin),
        OverlayCorner::TopRight => (max_x - margin, min_y + margin),
        OverlayCorner::BottomLeft => (min_x + margin, max_y - margin),
        OverlayCorner::BottomRight => (max_x - margin, max_y - margin),
        OverlayCorner::Custom => {
            let avail_w = (max_x - min_x) as f32;
            let avail_h = (max_y - min_y) as f32;
            let x = min_x + (avail_w * (custom_x_pct.clamp(0.0, 100.0) / 100.0)).round() as i32;
            let y = min_y + (avail_h * (custom_y_pct.clamp(0.0, 100.0) / 100.0)).round() as i32;
            (x, y)
        }
    };

    let x = raw_x.clamp(min_x, max_x);
    let y = raw_y.clamp(min_y, max_y);

    let rect = RECT {
        left: x,
        top: y,
        right: x + phys_w,
        bottom: y + phys_h,
    };
    (rect, phys_w, phys_h)
}

/// Checks whether the configured global `OverlayHotkey` is currently pressed via Win32 `GetAsyncKeyState`,
/// requiring exact Ctrl/Alt/Shift modifier match and ignoring keypresses while the BatteryDock Settings
/// window has focus (so recording a new shortcut never misfires).
#[cfg(windows)]
pub fn is_hotkey_currently_pressed(hotkey: &OverlayHotkey) -> bool {
    if hotkey.vk_code == 0 {
        return false;
    }
    unsafe {
        let fg = GetForegroundWindow();
        if !fg.0.is_null() {
            let mut title_buf = [0u16; 64];
            let len = GetWindowTextW(fg, &mut title_buf);
            if len > 0 {
                let title = String::from_utf16_lossy(&title_buf[..len as usize]);
                if title == "BatteryDock Settings" {
                    return false;
                }
            }
        }

        let key_down = (GetAsyncKeyState(hotkey.vk_code as i32) as u16 & 0x8000) != 0;
        if !key_down {
            return false;
        }

        let ctrl_down = (GetAsyncKeyState(VK_CONTROL.0 as i32) as u16 & 0x8000) != 0;
        let alt_down = (GetAsyncKeyState(VK_MENU.0 as i32) as u16 & 0x8000) != 0;
        let shift_down = (GetAsyncKeyState(VK_SHIFT.0 as i32) as u16 & 0x8000) != 0;

        ctrl_down == hotkey.ctrl && alt_down == hotkey.alt && shift_down == hotkey.shift
    }
}

#[cfg(windows)]
pub fn get_window_physical_rect(hwnd_val: isize) -> Option<RECT> {
    if hwnd_val == 0 {
        return None;
    }
    unsafe {
        let hwnd = HWND(hwnd_val as *mut c_void);
        if !IsWindow(hwnd).as_bool() {
            return None;
        }
        let mut r = RECT::default();
        if GetWindowRect(hwnd, &mut r).is_ok() {
            Some(r)
        } else {
            None
        }
    }
}

#[cfg(windows)]
pub fn set_window_physical_rect(hwnd_val: isize, x: i32, y: i32, w: i32, h: i32) {
    if hwnd_val == 0 {
        return;
    }
    unsafe {
        let hwnd = HWND(hwnd_val as *mut c_void);
        if !IsWindow(hwnd).as_bool() {
            return;
        }
        let mut cur = RECT::default();
        if GetWindowRect(hwnd, &mut cur).is_ok() {
            let dw = cur.right - cur.left;
            let dh = cur.bottom - cur.top;
            if (cur.left - x).abs() <= 1
                && (cur.top - y).abs() <= 1
                && (dw - w).abs() <= 1
                && (dh - h).abs() <= 1
            {
                return;
            }
        }
        let _ = SetWindowPos(
            hwnd,
            HWND(std::ptr::null_mut()),
            x,
            y,
            w.max(40),
            h.max(20),
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

#[cfg(windows)]
pub fn get_cursor_physical_pos() -> Option<(i32, i32)> {
    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_ok() {
            Some((pt.x, pt.y))
        } else {
            None
        }
    }
}

#[cfg(windows)]
pub fn set_window_physical_pos(hwnd_val: isize, x: i32, y: i32) {
    if hwnd_val == 0 {
        return;
    }
    unsafe {
        let hwnd = HWND(hwnd_val as *mut c_void);
        if !IsWindow(hwnd).as_bool() {
            return;
        }
        let _ = SetWindowPos(
            hwnd,
            HWND(std::ptr::null_mut()),
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

#[cfg(windows)]
pub fn is_window_visible_win32(hwnd_val: isize) -> bool {
    if hwnd_val == 0 {
        return false;
    }
    unsafe {
        let hwnd = HWND(hwnd_val as *mut c_void);
        IsWindow(hwnd).as_bool() && IsWindowVisible(hwnd).as_bool()
    }
}

/// Shows or hides the window purely via Win32 (`SW_HIDE` / `SW_SHOWNOACTIVATE`),
/// avoiding `winit` style rewrites. Returns `true` if visibility actually changed.
#[cfg(windows)]
pub fn set_window_visible_noactivate(hwnd_val: isize, visible: bool) -> bool {
    if hwnd_val == 0 {
        return false;
    }
    unsafe {
        let hwnd = HWND(hwnd_val as *mut c_void);
        if !IsWindow(hwnd).as_bool() {
            return false;
        }
        let cur_vis = IsWindowVisible(hwnd).as_bool();
        if cur_vis == visible {
            return false;
        }
        let _ = ShowWindow(hwnd, if visible { SW_SHOWNOACTIVATE } else { SW_HIDE });
        true
    }
}

/// Checks live Win32 mouse button state (immune to uncaptured cursor exits outside the 32px pill).
#[cfg(windows)]
pub fn is_primary_mouse_button_down() -> bool {
    unsafe {
        let swapped = GetSystemMetrics(SM_SWAPBUTTON) != 0;
        let vk = if swapped {
            VK_RBUTTON.0 as i32
        } else {
            VK_LBUTTON.0 as i32
        };
        (GetAsyncKeyState(vk) as u16 & 0x8000) != 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockContextMenuAction {
    Settings,
    Refresh,
    CheckUpdates,
    ResetPosition,
    Restart,
    Exit,
}

/// Shows a crisp native Win32 popup menu above/beside the dock pill (never clipped by the 32px viewport).
#[cfg(windows)]
pub fn show_dock_context_menu(hwnd_val: isize, lang: Language) -> Option<DockContextMenuAction> {
    if hwnd_val == 0 {
        return None;
    }
    unsafe {
        let hwnd = HWND(hwnd_val as *mut c_void);
        if !IsWindow(hwnd).as_bool() {
            return None;
        }
        let Ok(menu) = CreatePopupMenu() else {
            return None;
        };

        const CMD_SETTINGS: usize = 1001;
        const CMD_REFRESH: usize = 1002;
        const CMD_RESET: usize = 1003;
        const CMD_RESTART: usize = 1004;
        const CMD_EXIT: usize = 1005;
        const CMD_CHECK_UPDATES: usize = 1006;

        let append_item = |id: usize, text: &str| {
            let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
            let _ = AppendMenuW(menu, MF_STRING, id, PCWSTR(wide.as_ptr()));
        };

        let version_label = format!("BatteryDock v{}", env!("CARGO_PKG_VERSION"));
        let version_wide: Vec<u16> = version_label
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let _ = AppendMenuW(menu, MF_STRING | MF_GRAYED, 0, PCWSTR(version_wide.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);

        append_item(CMD_SETTINGS, lang.context_menu_settings());
        append_item(CMD_REFRESH, lang.context_menu_refresh());
        append_item(CMD_CHECK_UPDATES, lang.check_updates_now_button());
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        append_item(CMD_RESET, lang.context_menu_reset());
        append_item(CMD_RESTART, lang.context_menu_restart());
        append_item(CMD_EXIT, lang.context_menu_exit());

        let mut pt = POINT::default();
        let _ = GetCursorPos(&mut pt);
        let _ = SetForegroundWindow(hwnd);
        let cmd = TrackPopupMenuEx(
            menu,
            (TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON).0,
            pt.x,
            pt.y,
            hwnd,
            None,
        );
        let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);

        match cmd.0 as usize {
            CMD_SETTINGS => Some(DockContextMenuAction::Settings),
            CMD_REFRESH => Some(DockContextMenuAction::Refresh),
            CMD_CHECK_UPDATES => Some(DockContextMenuAction::CheckUpdates),
            CMD_RESET => Some(DockContextMenuAction::ResetPosition),
            CMD_RESTART => Some(DockContextMenuAction::Restart),
            CMD_EXIT => Some(DockContextMenuAction::Exit),
            _ => None,
        }
    }
}

#[cfg(target_os = "macos")]
pub use super::macos_taskbar::{
    apply_overlay_ex_style, ensure_window_above_monitor_taskbar, ensure_window_above_taskbar,
    ensure_window_topmost_standalone, get_active_foreground_monitor_info, get_cursor_physical_pos,
    get_window_physical_rect, is_hotkey_currently_pressed, is_primary_mouse_button_down,
    is_window_visible_win32, make_window_transparent, set_window_physical_pos,
    set_window_physical_rect, set_window_visible_noactivate, show_dock_context_menu,
};

#[cfg(not(any(windows, target_os = "macos")))]
pub fn apply_overlay_ex_style(_hwnd_val: isize) {}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn make_window_transparent(_hwnd_val: isize) {}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn ensure_window_above_taskbar(_our_hwnd_val: isize, _tb_hwnd_val: isize) {}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn ensure_window_above_monitor_taskbar(_our_hwnd_val: isize, _target_rect: RECT) {}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn ensure_window_topmost_standalone(_our_hwnd_val: isize) {}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn get_active_foreground_monitor_info(fallback_rect: RECT, fallback_dpi: f32) -> (RECT, f32) {
    (fallback_rect, fallback_dpi)
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn is_hotkey_currently_pressed(_hotkey: &OverlayHotkey) -> bool {
    false
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn get_window_physical_rect(_hwnd_val: isize) -> Option<RECT> {
    None
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn set_window_physical_rect(_hwnd_val: isize, _x: i32, _y: i32, _w: i32, _h: i32) {}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn get_cursor_physical_pos() -> Option<(i32, i32)> {
    None
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn set_window_physical_pos(_hwnd_val: isize, _x: i32, _y: i32) {}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn is_window_visible_win32(_hwnd_val: isize) -> bool {
    true
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn set_window_visible_noactivate(_hwnd_val: isize, _visible: bool) -> bool {
    true
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn is_primary_mouse_button_down() -> bool {
    false
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn show_dock_context_menu(_hwnd_val: isize, _lang: Language) -> Option<DockContextMenuAction> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(l: i32, t: i32, r: i32, b: i32) -> RECT {
        RECT {
            left: l,
            top: t,
            right: r,
            bottom: b,
        }
    }

    fn base_primary_input() -> MonitorVisibilityInput {
        MonitorVisibilityInput {
            monitor_rect: rect(0, 0, 2560, 1440),
            taskbar_rect: Some(rect(0, 1392, 2560, 1440)),
            taskbar_visible: true,
            taskbar_cloaked: false,
            require_taskbar_window: true,
            windows_above_taskbar: vec![],
            quns_d3d_fullscreen: false,
            dock_rect: rect(2100, 1400, 2240, 1432),
        }
    }

    #[test]
    fn test_visibility_normal_desktop_and_maximized_window() {
        let mut input = base_primary_input();
        assert!(evaluate_dock_should_be_visible(&input));

        // Maximized window stops at work area top (1392), zero overlap with taskbar
        input.windows_above_taskbar.push(CandidateWindowRect {
            rect: rect(0, 0, 2560, 1392),
            is_menu_or_tooltip: false,
        });
        assert!(evaluate_dock_should_be_visible(&input));
    }

    #[test]
    fn test_visibility_hidden_on_fullscreen_video_or_game() {
        let mut input = base_primary_input();
        // Fullscreen YouTube / borderless game covers all 4 edges of monitor
        input.windows_above_taskbar.push(CandidateWindowRect {
            rect: rect(0, 0, 2560, 1440),
            is_menu_or_tooltip: false,
        });
        assert!(!evaluate_dock_should_be_visible(&input));

        // D3D exclusive fullscreen flag
        let mut input2 = base_primary_input();
        input2.quns_d3d_fullscreen = true;
        assert!(!evaluate_dock_should_be_visible(&input2));
    }

    #[test]
    fn test_rect_covers_monitor_fullscreen_vs_maximized() {
        let mon = rect(0, 0, 2560, 1440);
        // Fullscreen exact
        assert!(rect_covers_monitor(rect(0, 0, 2560, 1440), mon));
        // Fullscreen slightly extended (-1, -1, 2561, 1441)
        assert!(rect_covers_monitor(rect(-1, -1, 2561, 1441), mon));
        // Fullscreen 1px margin inside
        assert!(rect_covers_monitor(rect(1, 1, 2559, 1439), mon));

        // Maximized with bottom taskbar (48px)
        assert!(!rect_covers_monitor(rect(0, 0, 2560, 1392), mon));
        // Maximized with left taskbar
        assert!(!rect_covers_monitor(rect(60, 0, 2560, 1440), mon));
        // Centered flyout / Search dialog
        assert!(!rect_covers_monitor(rect(736, 120, 1824, 1392), mon));
    }

    #[test]
    fn test_overlay_and_shell_classification_includes_nvidia() {
        unsafe {
            assert!(is_shell_desktop_or_overlay_class("cef-osc-widget"));
            assert!(is_shell_desktop_or_overlay_class("shell_traywnd"));
            assert!(is_shell_desktop_or_overlay_class("progman"));
            assert!(!is_shell_desktop_or_overlay_class("chrome_widgetwin_1"));
            assert!(!is_shell_desktop_or_overlay_class("mozillawindowclass"));
        }
    }

    #[test]
    fn test_visibility_persists_with_shell_flyouts() {
        let mut input = base_primary_input();
        // Start menu or Search flyout sits above taskbar or touches it, but does not cover monitor
        input.windows_above_taskbar.push(CandidateWindowRect {
            rect: rect(800, 400, 1760, 1392),
            is_menu_or_tooltip: false,
        });
        assert!(evaluate_dock_should_be_visible(&input));
    }

    #[test]
    fn test_visibility_hidden_when_taskbar_autohid_or_cloaked() {
        // Auto-hide slid off bottom leaving 2px sliver
        let mut input = base_primary_input();
        input.taskbar_rect = Some(rect(0, 1438, 2560, 1440));
        assert!(!evaluate_dock_should_be_visible(&input));

        // Auto-hide revealed again
        input.taskbar_rect = Some(rect(0, 1392, 2560, 1440));
        assert!(evaluate_dock_should_be_visible(&input));

        // Hidden via IsWindowVisible == false or DWM cloaked
        input.taskbar_visible = false;
        assert!(!evaluate_dock_should_be_visible(&input));
        input.taskbar_visible = true;
        input.taskbar_cloaked = true;
        assert!(!evaluate_dock_should_be_visible(&input));
    }

    #[test]
    fn test_visibility_ignores_context_menus_but_hides_if_taskbar_covered() {
        let mut input = base_primary_input();
        // Right-click menu overlapping dock rect does not cause flicker/hide
        input.windows_above_taskbar.push(CandidateWindowRect {
            rect: rect(2080, 1300, 2260, 1440),
            is_menu_or_tooltip: true,
        });
        assert!(evaluate_dock_should_be_visible(&input));

        // Non-menu app covering >=50% of taskbar width & full taskbar height hides dock
        input.windows_above_taskbar.push(CandidateWindowRect {
            rect: rect(0, 1390, 2560, 1440),
            is_menu_or_tooltip: false,
        });
        assert!(!evaluate_dock_should_be_visible(&input));
    }

    #[test]
    fn test_visibility_custom_mode_secondary_monitor_without_taskbar() {
        let input = MonitorVisibilityInput {
            monitor_rect: rect(-1080, -592, 0, 1328),
            taskbar_rect: None,
            taskbar_visible: false,
            taskbar_cloaked: false,
            require_taskbar_window: false,
            windows_above_taskbar: vec![],
            quns_d3d_fullscreen: false,
            dock_rect: rect(-500, 1280, -360, 1312),
        };
        assert!(evaluate_dock_should_be_visible(&input));

        let mut fullscreen_on_left = input;
        fullscreen_on_left
            .windows_above_taskbar
            .push(CandidateWindowRect {
                rect: rect(-1080, -592, 0, 1328),
                is_menu_or_tooltip: false,
            });
        assert!(!evaluate_dock_should_be_visible(&fullscreen_on_left));
    }

    #[test]
    fn test_position_math_100_and_150_dpi_and_negative_custom_coords() {
        let geo = TaskbarGeometry {
            taskbar_rect: rect(0, 1392, 2560, 1440),
            tray_rect: Some(rect(2250, 1392, 2560, 1440)),
            apps_right: None,
            is_secondary: false,
            taskbar_hwnd: 0,
            monitor_rect: rect(0, 0, 2560, 1440),
            dpi_scale: 1.0,
        };

        // 100% DPI: centered inside 48px taskbar -> y = 1392 + (48 - 32)/2 = 1400
        let (x, y) = geo.calculate_dock_position_scaled(
            DockPositionMode::TaskbarLeftOfTray,
            (150.0, 32.0),
            (0.0, 0.0),
            1.0,
            |_, _, _, _| true,
        );
        assert_eq!(x, 2250.0 - 150.0 - 12.0);
        assert_eq!(y, 1400.0);

        // 150% DPI: 72px taskbar, 48px pill -> y = 1392 + (72 - 48)/2 = 1404
        let geo_150 = TaskbarGeometry {
            taskbar_rect: rect(0, 1368, 2560, 1440),
            tray_rect: Some(rect(2100, 1368, 2560, 1440)),
            apps_right: None,
            is_secondary: false,
            taskbar_hwnd: 0,
            monitor_rect: rect(0, 0, 2560, 1440),
            dpi_scale: 1.5,
        };
        let (x150, y150) = geo_150.calculate_dock_position_scaled(
            DockPositionMode::TaskbarLeftOfTray,
            (150.0, 32.0),
            (0.0, 0.0),
            1.5,
            |_, _, _, _| true,
        );
        assert_eq!(x150, 2100.0 - (150.0 * 1.5) - (12.0 * 1.5));
        assert_eq!(y150, 1368.0 + (72.0 - 48.0) / 2.0);

        // Negative left-monitor custom coordinates must be preserved when valid
        let (cx, cy) = geo.calculate_dock_position_scaled(
            DockPositionMode::Custom,
            (150.0, 32.0),
            (-800.0, 1285.0),
            1.0,
            |x, y, _, _| x == -800.0 && y == 1285.0,
        );
        assert_eq!((cx, cy), (-800.0, 1285.0));

        // Stale minimized-style coordinates fallback cleanly to taskbar
        let (fx, fy) = geo.calculate_dock_position_scaled(
            DockPositionMode::Custom,
            (150.0, 32.0),
            (-32000.0, -32000.0),
            1.0,
            |x, y, _, _| x > -2000.0 && y > -2000.0,
        );
        assert_eq!(fx, 2250.0 - 150.0 - 12.0);
        assert_eq!(fy, 1400.0);
    }

    #[test]
    fn test_shell_flyout_classification() {
        assert!(is_shell_flyout_exe_and_class(
            Some("startmenuexperiencehost.exe"),
            "windows.ui.core.corewindow"
        ));
        assert!(is_shell_flyout_exe_and_class(
            Some("shellhost.exe"),
            "windows.ui.core.corewindow"
        ));
        assert!(is_shell_flyout_exe_and_class(
            Some("searchhost.exe"),
            "windows.ui.core.corewindow"
        ));
        assert!(is_shell_flyout_exe_and_class(
            Some("searchapp.exe"),
            "windows.ui.core.corewindow"
        ));
        assert!(is_shell_flyout_exe_and_class(
            Some("searchui.exe"),
            "windows.ui.core.corewindow"
        ));
        assert!(is_shell_flyout_exe_and_class(
            Some("widgetservice.exe"),
            "widgets"
        ));
        assert!(is_shell_flyout_exe_and_class(
            Some("explorer.exe"),
            "xamlexplorerhostislandwindow_wasdk"
        ));
        assert!(is_shell_flyout_exe_and_class(
            Some("explorer.exe"),
            "windows.ui.core.corewindow"
        ));
        // Normal File Explorer window or regular fullscreen UWP/browser must NOT be skipped
        assert!(!is_shell_flyout_exe_and_class(
            Some("explorer.exe"),
            "cabinetwclass"
        ));
        assert!(!is_shell_flyout_exe_and_class(
            Some("brave.exe"),
            "chrome_widgetwin_1"
        ));
        assert!(!is_shell_flyout_exe_and_class(
            Some("applicationframehost.exe"),
            "applicationframewindow"
        ));
        assert!(!is_shell_flyout_exe_and_class(
            None,
            "windows.ui.core.corewindow"
        ));
    }

    #[test]
    fn test_taskbar_detect_and_live_checks_do_not_panic() {
        let tb = TaskbarGeometry::detect().expect("Fallback taskbar geometry expected");
        assert!(tb.taskbar_rect.right > tb.taskbar_rect.left);
        assert!(tb.taskbar_rect.bottom > tb.taskbar_rect.top);
        let _ = TaskbarGeometry::is_fullscreen_app_active();
    }

    #[test]
    fn test_calculate_overlay_physical_rect_all_corners_and_custom_dpi() {
        let mon = RECT {
            left: 0,
            top: 0,
            right: 2560,
            bottom: 1440,
        };

        // TopRight at 100% DPI with 16px margin
        let (tr, w, h) = calculate_overlay_physical_rect(
            mon,
            1.0,
            100.0,
            32.0,
            OverlayCorner::TopRight,
            16.0,
            0.0,
            0.0,
        );
        assert_eq!((w, h), (100, 32));
        assert_eq!((tr.left, tr.top), (2560 - 100 - 16, 16));

        // TopLeft at 150% DPI with 20px logical margin (30px physical)
        let (tl, w150, h150) = calculate_overlay_physical_rect(
            mon,
            1.5,
            100.0,
            32.0,
            OverlayCorner::TopLeft,
            20.0,
            0.0,
            0.0,
        );
        assert_eq!((w150, h150), (150, 48));
        assert_eq!((tl.left, tl.top), (30, 30));

        // BottomLeft
        let (bl, _, _) = calculate_overlay_physical_rect(
            mon,
            1.0,
            100.0,
            32.0,
            OverlayCorner::BottomLeft,
            16.0,
            0.0,
            0.0,
        );
        assert_eq!((bl.left, bl.top), (16, 1440 - 32 - 16));

        // BottomRight
        let (br, _, _) = calculate_overlay_physical_rect(
            mon,
            1.0,
            100.0,
            32.0,
            OverlayCorner::BottomRight,
            16.0,
            0.0,
            0.0,
        );
        assert_eq!((br.left, br.top), (2560 - 100 - 16, 1440 - 32 - 16));

        // Custom centered (50%, 50%) on negative-coordinate secondary monitor
        let mon_left = RECT {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1080,
        };
        let (cust, cw, ch) = calculate_overlay_physical_rect(
            mon_left,
            1.0,
            120.0,
            32.0,
            OverlayCorner::Custom,
            16.0,
            50.0,
            50.0,
        );
        assert_eq!((cw, ch), (120, 32));
        assert_eq!(cust.left, -1920 + (1920 - 120) / 2);
        assert_eq!(cust.top, (1080 - 32) / 2);
    }

    #[test]
    fn test_fallback_taskbar_rect_for_monitor() {
        let rc_mon = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1080,
        };

        // Bottom taskbar
        let rc_work_bottom = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1032,
        };
        let fb_b = TaskbarGeometry::fallback_taskbar_rect_for_monitor(rc_mon, rc_work_bottom, 1.0);
        assert_eq!(fb_b.left, 0);
        assert_eq!(fb_b.top, 1032);
        assert_eq!(fb_b.right, 1920);
        assert_eq!(fb_b.bottom, 1080);

        // Top taskbar
        let rc_work_top = RECT {
            left: 0,
            top: 48,
            right: 1920,
            bottom: 1080,
        };
        let fb_t = TaskbarGeometry::fallback_taskbar_rect_for_monitor(rc_mon, rc_work_top, 1.0);
        assert_eq!(fb_t.left, 0);
        assert_eq!(fb_t.top, 0);
        assert_eq!(fb_t.right, 1920);
        assert_eq!(fb_t.bottom, 48);

        // Left taskbar
        let rc_work_left = RECT {
            left: 60,
            top: 0,
            right: 1920,
            bottom: 1080,
        };
        let fb_l = TaskbarGeometry::fallback_taskbar_rect_for_monitor(rc_mon, rc_work_left, 1.0);
        assert_eq!(fb_l.left, 0);
        assert_eq!(fb_l.top, 0);
        assert_eq!(fb_l.right, 60);
        assert_eq!(fb_l.bottom, 1080);

        // Right taskbar
        let rc_work_right = RECT {
            left: 0,
            top: 0,
            right: 1860,
            bottom: 1080,
        };
        let fb_r = TaskbarGeometry::fallback_taskbar_rect_for_monitor(rc_mon, rc_work_right, 1.0);
        assert_eq!(fb_r.left, 1860);
        assert_eq!(fb_r.top, 0);
        assert_eq!(fb_r.right, 1920);
        assert_eq!(fb_r.bottom, 1080);

        // Auto-hidden or identical work area
        let fb_hidden = TaskbarGeometry::fallback_taskbar_rect_for_monitor(rc_mon, rc_mon, 1.5);
        assert_eq!(fb_hidden.left, 0);
        assert_eq!(fb_hidden.top, 1080 - 72);
        assert_eq!(fb_hidden.right, 1920);
        assert_eq!(fb_hidden.bottom, 1080);
    }

    #[test]
    fn test_detect_all_monitors() {
        let monitors = TaskbarGeometry::detect_all();
        assert!(!monitors.is_empty(), "detect_all should return at least one monitor");
        let primary_count = monitors.iter().filter(|m| m.is_primary).count();
        assert_eq!(primary_count, 1, "Exactly one primary monitor must be detected");
    }

    #[test]
    fn test_secondary_monitor_fallback_and_available_width() {
        // Secondary vertical monitor (1080x1920) without tray_rect: must reserve ~108px (clock+bell),
        // not 290px (primary full tray).
        let sec_geo = TaskbarGeometry {
            taskbar_rect: rect(1920, 1872, 3000, 1920),
            tray_rect: None,
            apps_right: Some(2600),
            is_secondary: true,
            taskbar_hwnd: 0,
            monitor_rect: rect(1920, 0, 3000, 1920),
            dpi_scale: 1.0,
        };

        let (x, _) = sec_geo.calculate_dock_position_scaled(
            DockPositionMode::TaskbarLeftOfTray,
            (180.0, 32.0),
            (0.0, 0.0),
            1.0,
            |_, _, _, _| true,
        );
        assert_eq!(x, 3000.0 - 108.0 - 180.0 - 12.0);

        // Available width between apps_right (2600 + 10) and tray_left (3000 - 108 - 12 = 2880) is 270px
        let avail = sec_geo
            .available_logical_width(DockPositionMode::TaskbarLeftOfTray, 1.0)
            .expect("available width expected when apps_right is known");
        assert_eq!(avail, 270.0);

        // When taskbar icons extend further right (e.g. apps_right = 2800), available width shrinks to 70px
        let crowded_sec = TaskbarGeometry {
            apps_right: Some(2800),
            ..sec_geo
        };
        let avail_crowded = crowded_sec
            .available_logical_width(DockPositionMode::TaskbarLeftOfTray, 1.0)
            .unwrap();
        assert_eq!(avail_crowded, 70.0);
    }
}
