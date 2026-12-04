use crate::battery::{DeviceBattery, DeviceType};
use crate::i18n::Language;
use tray_icon::menu::{Menu, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub struct SystemTray {
    _tray_icon: TrayIcon,
    menu: Menu,
    device_items: Vec<MenuItem>,
    no_devices_item: MenuItem,
    _version_item: MenuItem,
    _version_separator: PredefinedMenuItem,
    _separator: PredefinedMenuItem,
    _settings_item: MenuItem,
    _refresh_item: MenuItem,
    _check_updates_item: MenuItem,
    _reset_item: MenuItem,
    _restart_item: MenuItem,
    _quit_item: MenuItem,
    _language_submenu: Submenu,
    pub language_item_ids: Vec<(MenuId, Language)>,
    pub settings_item_id: MenuId,
    pub refresh_item_id: MenuId,
    pub check_updates_item_id: MenuId,
    pub reset_item_id: MenuId,
    pub restart_item_id: MenuId,
    pub quit_item_id: MenuId,
}

impl SystemTray {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        // Create 32x32 RGBA icon buffer for tray icon
        let width = 32u32;
        let height = 32u32;
        let mut rgba = vec![0u8; (width * height * 4) as usize];

        // Draw battery icon into rgba buffer
        for y in 0..height {
            for x in 0..width {
                let idx = ((y * width + x) * 4) as usize;
                // Outer battery border: 4..26 x, 9..23 y
                let in_shell = (4..=26).contains(&x) && (9..=23).contains(&y);
                let on_shell_border = (x == 4 || x == 26 || y == 9 || y == 23) && in_shell;
                let in_tip = (27..=28).contains(&x) && (13..=19).contains(&y);
                let in_fill = (6..=22).contains(&x) && (11..=21).contains(&y);

                if on_shell_border || in_tip {
                    rgba[idx] = 230;
                    rgba[idx + 1] = 230;
                    rgba[idx + 2] = 230;
                    rgba[idx + 3] = 255;
                } else if in_fill {
                    // Mint neon green charge
                    rgba[idx] = 34;
                    rgba[idx + 1] = 197;
                    rgba[idx + 2] = 94;
                    rgba[idx + 3] = 255;
                }
            }
        }

        let icon = Icon::from_rgba(rgba, width, height)?;

        let menu = Menu::new();
        let version_item = MenuItem::new(
            format!("BatteryDock v{}", env!("CARGO_PKG_VERSION")),
            false,
            None,
        );
        let version_separator = PredefinedMenuItem::separator();
        let no_devices_item = MenuItem::new("No devices connected", false, None);
        let separator = PredefinedMenuItem::separator();
        #[cfg(target_os = "macos")]
        let (
            settings_label,
            refresh_label,
            check_updates_label,
            reset_label,
            restart_label,
            quit_label,
        ) = (
            "Settings...",
            "Refresh Devices",
            "Check for Updates...",
            "Reset Dock Position",
            "Restart BatteryDock",
            "Quit BatteryDock",
        );
        #[cfg(not(target_os = "macos"))]
        let (
            settings_label,
            refresh_label,
            check_updates_label,
            reset_label,
            restart_label,
            quit_label,
        ) = (
            "⚙ Settings",
            "🔄 Refresh Devices",
            "🔎 Check for Updates...",
            "📌 Reset Dock Position",
            "♻ Restart BatteryDock",
            "❌ Exit BatteryDock",
        );

        let settings_item = MenuItem::new(settings_label, true, None);
        let refresh_item = MenuItem::new(refresh_label, true, None);
        let check_updates_item = MenuItem::new(check_updates_label, true, None);
        let reset_item = MenuItem::new(reset_label, true, None);
        let restart_item = MenuItem::new(restart_label, true, None);
        let quit_item = MenuItem::new(quit_label, true, None);

        // Language quick switcher: one entry per supported locale, using each
        // language's own native name so the list stays readable in any locale.
        let language_submenu = Submenu::new("🌐 Language", true);
        let mut language_item_ids: Vec<(MenuId, Language)> = Vec::new();
        for &lang in Language::ALL {
            let item = MenuItem::new(lang.display_name(), true, None);
            language_item_ids.push((item.id().clone(), lang));
            language_submenu.append(&item)?;
        }

        let settings_id = settings_item.id().clone();
        let refresh_id = refresh_item.id().clone();
        let check_updates_id = check_updates_item.id().clone();
        let reset_id = reset_item.id().clone();
        let restart_id = restart_item.id().clone();
        let quit_id = quit_item.id().clone();

        #[cfg(target_os = "macos")]
        {
            menu.append(&no_devices_item)?;
            menu.append(&separator)?;
        }
        menu.append(&version_item)?;
        menu.append(&version_separator)?;
        menu.append(&settings_item)?;
        menu.append(&refresh_item)?;
        menu.append(&check_updates_item)?;
        menu.append(&language_submenu)?;
        #[cfg(not(target_os = "macos"))]
        menu.append(&reset_item)?;
        menu.append(&restart_item)?;
        menu.append(&quit_item)?;

        let tray_icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu.clone()))
            .with_tooltip("BatteryDock - Peripheral Battery Monitor")
            .with_icon(icon)
            .build()?;

        Ok(Self {
            _tray_icon: tray_icon,
            menu,
            device_items: Vec::new(),
            no_devices_item,
            _version_item: version_item,
            _version_separator: version_separator,
            _separator: separator,
            _settings_item: settings_item,
            _refresh_item: refresh_item,
            _check_updates_item: check_updates_item,
            _reset_item: reset_item,
            _restart_item: restart_item,
            _quit_item: quit_item,
            _language_submenu: language_submenu,
            language_item_ids,
            settings_item_id: settings_id,
            refresh_item_id: refresh_id,
            check_updates_item_id: check_updates_id,
            reset_item_id: reset_id,
            restart_item_id: restart_id,
            quit_item_id: quit_id,
        })
    }

    #[allow(dead_code)]
    #[allow(unused_variables)]
    pub fn set_title(&self, title: Option<&str>) {
        #[cfg(target_os = "macos")]
        {
            self._tray_icon.set_title(title);
        }
    }

    #[allow(dead_code)]
    #[allow(unused_variables)]
    pub fn update_devices(&mut self, devices: &[DeviceBattery], show_percentage_text: bool) {
        #[cfg(target_os = "macos")]
        {
            // 1. Update compact Menu Bar title next to the battery icon
            if devices.is_empty() || !show_percentage_text {
                self._tray_icon.set_title::<&str>(None);
            } else {
                let parts: Vec<String> = devices
                    .iter()
                    .take(3)
                    .map(|d| {
                        let bolt = if d.is_charging { "⚡" } else { "" };
                        format!("{}%{}", d.percentage, bolt)
                    })
                    .collect();
                let suffix = if devices.len() > 3 { " …" } else { "" };
                let title = format!(" {}{}", parts.join(" · "), suffix);
                self._tray_icon.set_title(Some(&title));
            }

            // 2. Rebuild dynamic device rows at the top of the Menu Bar dropdown
            for old in self.device_items.drain(..) {
                let _ = self.menu.remove(&old);
            }
            let _ = self.menu.remove(&self.no_devices_item);

            if devices.is_empty() {
                let _ = self.menu.insert(&self.no_devices_item, 0);
            } else {
                for (idx, dev) in devices.iter().enumerate() {
                    let emoji = match dev.device_type {
                        DeviceType::Mouse => "🖱",
                        DeviceType::Keyboard => "⌨",
                        DeviceType::Headset => "🎧",
                        DeviceType::Gamepad => "🎮",
                        DeviceType::VRHeadset => "🥽",
                        _ => "🔋",
                    };
                    let bolt = if dev.is_charging { " ⚡" } else { "" };
                    let label = format!("{} {} — {}%{}", emoji, dev.name, dev.percentage, bolt);
                    let item = MenuItem::new(label, false, None);
                    let _ = self.menu.insert(&item, idx);
                    self.device_items.push(item);
                }
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod macos_tray_bridge {
    use super::SystemTray;
    use crate::battery::DeviceBattery;
    use std::cell::RefCell;
    use std::sync::{Mutex, OnceLock};

    extern "C" {
        fn pthread_main_np() -> i32;
    }

    thread_local! {
        static MACOS_TRAY: RefCell<Option<SystemTray>> = const { RefCell::new(None) };
    }

    static LAST_SNAPSHOT: OnceLock<Mutex<(Vec<(String, u8, bool)>, bool)>> = OnceLock::new();

    pub fn register(tray: SystemTray) {
        MACOS_TRAY.with(|cell| {
            *cell.borrow_mut() = Some(tray);
        });
    }

    pub fn update(devices: Vec<DeviceBattery>, show_percentage_text: bool) {
        let key: Vec<(String, u8, bool)> = devices
            .iter()
            .map(|d| (d.name.clone(), d.percentage, d.is_charging))
            .collect();
        let state_mtx = LAST_SNAPSHOT.get_or_init(|| Mutex::new((Vec::new(), true)));
        if let Ok(mut prev) = state_mtx.lock() {
            if prev.0 == key && prev.1 == show_percentage_text {
                return;
            }
            *prev = (key, show_percentage_text);
        }

        let is_main = unsafe { pthread_main_np() != 0 };
        if is_main {
            MACOS_TRAY.with(|cell| {
                if let Some(t) = cell.borrow_mut().as_mut() {
                    t.update_devices(&devices, show_percentage_text);
                }
            });
        } else {
            dispatch2::DispatchQueue::main().exec_async(move || {
                MACOS_TRAY.with(|cell| {
                    if let Some(t) = cell.borrow_mut().as_mut() {
                        t.update_devices(&devices, show_percentage_text);
                    }
                });
            });
        }
    }
}

#[cfg(target_os = "macos")]
pub fn register_macos_tray(tray: SystemTray) {
    macos_tray_bridge::register(tray);
}

#[cfg(target_os = "macos")]
pub fn update_macos_tray(devices: Vec<DeviceBattery>, show_percentage_text: bool) {
    macos_tray_bridge::update(devices, show_percentage_text);
}
