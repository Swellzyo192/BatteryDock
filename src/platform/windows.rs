use std::os::windows::ffi::OsStrExt;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyW, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY_CURRENT_USER, KEY_READ, REG_SZ,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, IsWindow, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
};

pub struct SingleInstanceGuard {
    handle: HANDLE,
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        if !self.handle.0.is_null() {
            unsafe {
                let _ = CloseHandle(self.handle);
            }
        }
    }
}

unsafe impl Send for SingleInstanceGuard {}
unsafe impl Sync for SingleInstanceGuard {}

pub fn acquire_single_instance(name: &str) -> (bool, Option<SingleInstanceGuard>) {
    let name_wide: Vec<u16> = std::ffi::OsStr::new(name)
        .encode_wide()
        .chain(Some(0))
        .collect();

    unsafe {
        let res = CreateMutexW(None, true, PCWSTR(name_wide.as_ptr()));
        let already_exists = GetLastError() == ERROR_ALREADY_EXISTS;

        match res {
            Ok(handle) => {
                if already_exists {
                    let _ = CloseHandle(handle);
                    (false, None)
                } else {
                    (true, Some(SingleInstanceGuard { handle }))
                }
            }
            Err(_) => (false, None),
        }
    }
}

pub fn set_autostart(enable: bool) -> Result<(), ()> {
    let subkey: Vec<u16> =
        std::ffi::OsStr::new("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
            .encode_wide()
            .chain(Some(0))
            .collect();
    let app_name: Vec<u16> = std::ffi::OsStr::new("BatteryDock")
        .encode_wide()
        .chain(Some(0))
        .collect();

    unsafe {
        let mut hkey = windows::Win32::System::Registry::HKEY::default();
        if RegCreateKeyW(HKEY_CURRENT_USER, PCWSTR(subkey.as_ptr()), &mut hkey).is_ok() {
            if enable {
                if let Ok(exe_path) = std::env::current_exe() {
                    let path_str = format!("\"{}\"", exe_path.to_string_lossy());
                    let path_wide: Vec<u16> = std::ffi::OsStr::new(&path_str)
                        .encode_wide()
                        .chain(Some(0))
                        .collect();
                    let _ = RegSetValueExW(
                        hkey,
                        PCWSTR(app_name.as_ptr()),
                        0,
                        REG_SZ,
                        Some(std::slice::from_raw_parts(
                            path_wide.as_ptr() as *const u8,
                            path_wide.len() * 2,
                        )),
                    );
                }
            } else {
                let _ = RegDeleteValueW(hkey, PCWSTR(app_name.as_ptr()));
            }
            let _ = RegCloseKey(hkey);
        }
    }
    Ok(())
}

pub fn is_autostart_enabled() -> bool {
    let subkey: Vec<u16> =
        std::ffi::OsStr::new("Software\\Microsoft\\Windows\\CurrentVersion\\Run")
            .encode_wide()
            .chain(Some(0))
            .collect();
    let app_name: Vec<u16> = std::ffi::OsStr::new("BatteryDock")
        .encode_wide()
        .chain(Some(0))
        .collect();

    unsafe {
        let mut hkey = windows::Win32::System::Registry::HKEY::default();
        if RegOpenKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            KEY_READ,
            &mut hkey,
        )
        .is_ok()
        {
            let mut val_type = REG_SZ;
            let mut data_len = 0u32;
            let query_res = RegQueryValueExW(
                hkey,
                PCWSTR(app_name.as_ptr()),
                None,
                Some(&mut val_type),
                None,
                Some(&mut data_len),
            );
            let _ = RegCloseKey(hkey);
            query_res.is_ok() && data_len > 0
        } else {
            false
        }
    }
}

pub fn open_settings_window() {
    open_settings_with_params("--settings");
}

pub fn open_settings_and_check_updates() {
    open_settings_with_params("--settings --check-updates");
}

fn open_settings_with_params(params: &str) {
    unsafe {
        if let Ok(existing) = FindWindowW(None, w!("BatteryDock Settings")) {
            if !existing.0.is_null() && IsWindow(existing).as_bool() {
                let _ = ShowWindow(existing, SW_RESTORE);
                let _ = SetForegroundWindow(existing);
                return;
            }
        }

        if let Ok(exe) = std::env::current_exe() {
            let exe_str = exe.to_string_lossy().to_string();
            let exe_hstring = windows::core::HSTRING::from(exe_str);
            let open_hstring = windows::core::HSTRING::from("open");
            let param_hstring = windows::core::HSTRING::from(params);
            let _ = windows::Win32::UI::Shell::ShellExecuteW(
                HWND(std::ptr::null_mut()),
                PCWSTR(open_hstring.as_ptr()),
                PCWSTR(exe_hstring.as_ptr()),
                PCWSTR(param_hstring.as_ptr()),
                PCWSTR(std::ptr::null()),
                SW_SHOW,
            );
        }
    }
}

pub fn restart_app() {
    if let Ok(exe) = std::env::current_exe() {
        let exe_str = exe.to_string_lossy().to_string();
        let exe_hstring = windows::core::HSTRING::from(exe_str);
        let open_hstring = windows::core::HSTRING::from("open");
        unsafe {
            let _ = windows::Win32::UI::Shell::ShellExecuteW(
                HWND(std::ptr::null_mut()),
                PCWSTR(open_hstring.as_ptr()),
                PCWSTR(exe_hstring.as_ptr()),
                PCWSTR(std::ptr::null()),
                PCWSTR(std::ptr::null()),
                SW_SHOW,
            );
        }
    }
    std::process::exit(0);
}

/// Extracts the 64x64 RGBA pixels of the embedded application icon (`assets/icon.ico`,
/// resource ID 1 via `winres`) so `eframe` windows display the BatteryDock logo instead of
/// the default `eframe` "e" icon.
pub fn load_embedded_icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    use windows::Win32::Graphics::Gdi::{
        DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        DestroyIcon, GetIconInfo, LoadImageW, HICON, ICONINFO, IMAGE_ICON, LR_DEFAULTCOLOR,
    };

    unsafe {
        let hmod = GetModuleHandleW(None).ok()?;
        let hinst: windows::Win32::Foundation::HINSTANCE = hmod.into();
        let handle = LoadImageW(
            Some(&hinst),
            PCWSTR(1usize as *const u16),
            IMAGE_ICON,
            64,
            64,
            LR_DEFAULTCOLOR,
        )
        .ok()?;
        if handle.0.is_null() {
            return None;
        }
        let hicon = HICON(handle.0);

        let mut icon_info = ICONINFO::default();
        if GetIconInfo(hicon, &mut icon_info).is_err() {
            let _ = DestroyIcon(hicon);
            return None;
        }

        let res = (|| -> Option<(Vec<u8>, u32, u32)> {
            if icon_info.hbmColor.0.is_null() {
                return None;
            }
            let mut bmp = BITMAP::default();
            let got = GetObjectW(
                icon_info.hbmColor,
                std::mem::size_of::<BITMAP>() as i32,
                Some(&mut bmp as *mut _ as *mut std::ffi::c_void),
            );
            if got == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
                return None;
            }
            let w = bmp.bmWidth as u32;
            let h = bmp.bmHeight as u32;

            let mut bi = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                    biWidth: w as i32,
                    biHeight: -(h as i32), // top-down
                    biPlanes: 1,
                    biBitCount: 32,
                    biCompression: BI_RGB.0,
                    ..Default::default()
                },
                ..Default::default()
            };

            let mut rgba = vec![0u8; (w * h * 4) as usize];
            let hdc = GetDC(None);
            let lines = GetDIBits(
                hdc,
                icon_info.hbmColor,
                0,
                h,
                Some(rgba.as_mut_ptr() as *mut std::ffi::c_void),
                &mut bi,
                DIB_RGB_COLORS,
            );
            ReleaseDC(None, hdc);
            if lines == 0 {
                return None;
            }

            // Convert BGRA -> RGBA
            for px in rgba.chunks_exact_mut(4) {
                px.swap(0, 2);
            }
            Some((rgba, w, h))
        })();

        if !icon_info.hbmColor.0.is_null() {
            let _ = DeleteObject(icon_info.hbmColor);
        }
        if !icon_info.hbmMask.0.is_null() {
            let _ = DeleteObject(icon_info.hbmMask);
        }
        let _ = DestroyIcon(hicon);
        res
    }
}
