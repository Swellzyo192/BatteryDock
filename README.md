<div align="center">

<img src="assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**All your wireless peripheral batteries in one clean, native dock for Windows and macOS. Zero vendor bloat.**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[Download v1.2.0](https://github.com/jorjanion/BatteryDock/releases/latest) · [Report a Bug](https://github.com/jorjanion/BatteryDock/issues/new) · [Request Device Support](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [Changelog](CHANGELOG.md)

<br />

<sub>
<b>English</b> ·
<a href="docs/i18n/README.es.md">Español</a> ·
<a href="docs/i18n/README.fr.md">Français</a> ·
<a href="docs/i18n/README.de.md">Deutsch</a> ·
<a href="docs/i18n/README.pt-BR.md">Português</a> ·
<a href="docs/i18n/README.it.md">Italiano</a> ·
<a href="docs/i18n/README.nl.md">Nederlands</a> ·
<a href="docs/i18n/README.pl.md">Polski</a> ·
<a href="docs/i18n/README.sv.md">Svenska</a> ·
<a href="docs/i18n/README.cs.md">Čeština</a> ·
<a href="docs/i18n/README.sk.md">Slovenčina</a> ·
<a href="docs/i18n/README.ru.md">Русский</a> ·
<a href="docs/i18n/README.uk.md">Українська</a> ·
<a href="docs/i18n/README.tr.md">Türkçe</a> ·
<a href="docs/i18n/README.ar.md">العربية</a> ·
<a href="docs/i18n/README.hi.md">हिन्दी</a> ·
<a href="docs/i18n/README.id.md">Bahasa Indonesia</a> ·
<a href="docs/i18n/README.vi.md">Tiếng Việt</a> ·
<a href="docs/i18n/README.ja.md">日本語</a> ·
<a href="docs/i18n/README.ko.md">한국어</a> ·
<a href="docs/i18n/README.zh-CN.md">简体中文</a> ·
<a href="docs/i18n/README.zh-TW.md">繁體中文</a>
</sub>

</div>

---

If you use a wireless mouse from one brand, a headset from another, and a Bluetooth controller or headphones on top, checking your battery levels usually means juggling three heavy background apps or digging into system settings.

**BatteryDock** replaces all of that with a lightweight native Rust app: a floating pill right on your Windows 10/11 taskbar, and a native Menu Bar icon on macOS (Apple Silicon and Intel). No Electron, no telemetry, no accounts, and no manufacturer suites required.

---

## Preview

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="docs/screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>Single peripheral</b>: Clean vector icon, color-coded battery bar, and percentage right on the taskbar.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="docs/screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>Multiple peripherals side by side</b>: Reorder devices, rename them, or hide the ones you do not want to see.</sub>
      </td>
    </tr>
  </table>
</div>

### macOS

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="docs/screenshots/macos-menubar.png" alt="BatteryDock in the macOS Menu Bar" /><br /><br />
        <sub><b>macOS Menu Bar</b>: Native battery icon and live percentages right in the top bar, running quietly in the background without cluttering the Dock.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="docs/screenshots/macos-menu.png" alt="BatteryDock macOS Menu Bar dropdown" /><br /><br />
        <sub><b>macOS quick menu</b>: Click the Menu Bar icon to see every connected peripheral and jump straight into Settings or refresh.</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="docs/screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>Peripherals</b>: Live autonomy estimate, 24h battery sparkline, custom nicknames, and per-device alerts.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="docs/screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>Alerts & Audio</b>: Low, critical, and 100% full-charge notifications with a gentle chime preview.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="docs/screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>Customization</b>: Liquid Glass / Dark / Light / System themes, Gaming HUD overlay, hotkeys, and 22 languages.</sub>
      </td>
    </tr>
  </table>
</div>

---

## What It Does

### Minimalist Taskbar Pill (Windows & Optional on macOS)
- **4 visual themes:** Choose between **Liquid Glass** (ultra-transparent), **Dark** (frosted acrylic), **Light** (frosted white acrylic), or **System** (automatically matches your OS theme).
- **Zero clutter:** Left-click anywhere on the pill to open Settings, right-click for the quick menu, or drag it anywhere on any monitor.
- **Smart taskbar behavior:** Stays cleanly above the Windows taskbar even when opening Start, Search, or Widgets, and automatically hides during fullscreen videos and games.
- **Custom device layout:** Reorder peripherals on the pill with one click, give them custom nicknames, hide specific devices, or toggle percentage text on and off.

### Native macOS Menu Bar Mode
- **Menu Bar first:** On macOS, BatteryDock lives in the top Menu Bar by default with a battery icon and live percentage readout for up to 3 devices side by side, plus the full device list in the dropdown menu.
- **Quiet background agent:** Runs cleanly in the background with no Dock icon while idle. When you open Settings, it shows in the Dock with the BatteryDock icon and disappears again when closed.
- **Optional floating pill:** Prefer the floating battery pill on macOS too? You can enable it anytime in **Settings > Dock Placement**.

### Optional Gaming & Fullscreen HUD Overlay
- **Disabled by default** so fullscreen movies and YouTube stay completely unobstructed.
- When enabled, BatteryDock automatically pops into a screen corner during borderless/fullscreen games so your mouse or headset never dies mid-match.
- **Place it anywhere:** Pick from 4 corner presets with adjustable edge margin, or switch to Custom Position with X/Y sliders (0% to 100%) and live preview.
- **Click-through mode:** Mouse clicks pass straight through the HUD into your game.
- **Configurable global hotkey:** Bind any shortcut (default `Alt + B`, or any `Ctrl/Alt/Shift + key` / `F1` to `F12`) to show or hide the overlay on the fly without Alt-Tabbing.

### Smart Telemetry & Alerts
- **24-hour battery trend:** Each device card plots a lightweight local sparkline showing charge and discharge history.
- **Autonomy & sleep detection:** Estimates remaining battery life (or time to full charge) and detects idle/sleeping peripherals.
- **Low, critical, and 100% full-charge alerts:** Configure global or per-device thresholds, mute individual peripherals, play a gentle chime, and get native Windows desktop notifications even while the pill is hidden.

### 22 Languages Built In
- Automatically detects your Windows UI language on first launch and switches to it if supported, falling back to English otherwise.
- Native Windows system font fallbacks ensure crisp rendering across Latin, Cyrillic, Arabic, Devanagari, Japanese, Korean, and Simplified/Traditional Chinese scripts without extra downloads.

---

## Supported Hardware

BatteryDock talks directly to your hardware over HID, WinRT, macOS IOKit, and Bluetooth so you do not need vendor bloatware running in the background.

| Category | Protocol / Method | Supported Examples |
| :--- | :--- | :--- |
| **Apple & macOS Bluetooth** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad, and Bluetooth audio or input devices on macOS |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **VXE / ATK Wireless Mice** | Native ATK/WE vendor HID | VXE R1 SE / SE+, R1 Pro Max, R1 Compx, ATK Nearlink dongles |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT, & macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## Download & Installation

Get the latest version from the **[Releases page](https://github.com/jorjanion/BatteryDock/releases/latest)**:

### Windows (10 / 11)
1. Download **`BatteryDock-Setup-v1.2.0.exe`** (Windows installer), or **`BatteryDock-Windows-Portable.zip`** if you prefer a portable build with no installation.
2. Run it and optionally enable **Start BatteryDock when Windows boots** in Settings.
3. BatteryDock will appear on your taskbar next to the clock. Built-in GitHub auto-updates keep you up to date automatically (can be toggled off in Settings).

### macOS (Apple Silicon & Intel)
1. Download **`BatteryDock-macOS.dmg`** (Universal binary for both Apple Silicon and Intel Macs).
2. Open the DMG and drag **BatteryDock** into your **Applications** folder.
3. Launch BatteryDock. You will see the battery icon and live percentages in the top Menu Bar, and you can optionally enable **Start BatteryDock when macOS starts** in Settings.

### Security Notes (SmartScreen & macOS Gatekeeper)
Because BatteryDock is a free, open-source project without a paid code-signing certificate:
- **Windows SmartScreen** may show *"Windows protected your PC"* on first launch. Click **More info** and then **Run anyway**.
- **macOS Gatekeeper** may say the app cannot be verified. Right-click **BatteryDock.app** and choose **Open**, or go to **System Settings > Privacy & Security > Open Anyway** (alternatively run `xattr -cr /Applications/BatteryDock.app`).

Every release binary is compiled publicly from source on GitHub-hosted runners in [`.github/workflows/release.yml`](.github/workflows/release.yml), and you can inspect or build the code yourself at any time.

---

## Configuration

Settings are stored in a plain TOML file (alongside `history.toml` for battery trends in the same folder):
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

Everything can be adjusted live from the Settings window, and changes sync immediately without restarting.

---

## Build from Source

Requirements: Windows 10/11 (MSVC toolchain) or macOS (Xcode Command Line Tools), plus [Rust](https://rustup.rs/).

**Windows:**
```powershell
git clone https://github.com/jorjanion/BatteryDock.git
cd BatteryDock
cargo test --locked
cargo build --release --locked
.\target\release\battery-dock.exe
```

**macOS:**
```bash
git clone https://github.com/jorjanion/BatteryDock.git
cd BatteryDock
cargo test --locked
cargo build --release --locked
./target/release/battery-dock
```
*(To build the Universal `.app` bundle and `.dmg` on macOS, run `./scripts/package_macos.sh` with both `aarch64-apple-darwin` and `x86_64-apple-darwin` targets installed.)*

---

## Contributing, Issues & Device Requests

BatteryDock is open source and community-driven. Contributions, bug reports, translations, and hardware support requests are always welcome.

- **Device not showing up?** Open a **[Device Support Request](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)**. To make it effortless, open **Settings > Customization > Copy Hardware Diagnostics** and paste the generated anonymized report straight into the issue (it includes only VID/PID/UsagePage and redacted Bluetooth PnP nodes, with zero serial numbers or MAC addresses).
- **Found a bug or have an idea?** Open an **[Issue](https://github.com/jorjanion/BatteryDock/issues)** with your OS version (Windows or macOS) and steps to reproduce.
- **Want to add a brand, protocol, or feature?** Pull requests are very welcome. Fork the repo, run `cargo test --locked` and `cargo clippy --locked`, and open a PR.

---

## License

MIT License. See [LICENSE](LICENSE) for details.
