<div align="center">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**将所有无线外设电量收纳在 Windows 与 macOS 的一个轻量原生组件中，告别臃肿的厂商驱动套件。**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[下载 v1.2.0](https://github.com/jorjanion/BatteryDock/releases/latest) · [报告问题](https://github.com/jorjanion/BatteryDock/issues/new) · [请求设备支持](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [更新日志](../../CHANGELOG.md)

<br />

<sub>
<a href="../../README.md">English</a> ·
<a href="README.es.md">Español</a> ·
<a href="README.fr.md">Français</a> ·
<a href="README.de.md">Deutsch</a> ·
<a href="README.pt-BR.md">Português</a> ·
<a href="README.it.md">Italiano</a> ·
<a href="README.nl.md">Nederlands</a> ·
<a href="README.pl.md">Polski</a> ·
<a href="README.sv.md">Svenska</a> ·
<a href="README.cs.md">Čeština</a> ·
<a href="README.sk.md">Slovenčina</a> ·
<a href="README.ru.md">Русский</a> ·
<a href="README.uk.md">Українська</a> ·
<a href="README.tr.md">Türkçe</a> ·
<a href="README.ar.md">العربية</a> ·
<a href="README.hi.md">हिन्दी</a> ·
<a href="README.id.md">Bahasa Indonesia</a> ·
<a href="README.vi.md">Tiếng Việt</a> ·
<a href="README.ja.md">日本語</a> ·
<a href="README.ko.md">한국어</a> ·
<b>简体中文</b> ·
<a href="README.zh-TW.md">繁體中文</a>
</sub>

</div>

---

如果你同时使用不同品牌的无线鼠标、耳机，再加上蓝牙手柄或无线耳机，查看电量往往意味着要在后台运行三个沉重的厂商软件，或者层层点开系统设置。

**BatteryDock** 用一个轻量的原生 Rust 应用取代这一切: 在 Windows 10/11 任务栏上化作一枚悬浮电量胶囊，在 macOS (Apple Silicon 与 Intel) 上则以原生菜单栏图标呈现。无 Electron，无遥测，无需账号，也无需安装厂商配套软件。

---

## 界面预览

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>单个外设</b>: 清晰矢量图标、彩色电量条与百分比直接显示在任务栏上。</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>多外设并排</b>: 自由排序、自定义别名或隐藏不想显示的设备。</sub>
      </td>
    </tr>
  </table>
</div>

### macOS

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menubar.png" alt="BatteryDock in the macOS Menu Bar" /><br /><br />
        <sub><b>macOS 菜单栏</b>: 原生电池图标与实时百分比直接驻留在顶部菜单栏，在后台安静运行而不占用程序坞 (Dock) 空间。</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="BatteryDock macOS Menu Bar dropdown" /><br /><br />
        <sub><b>macOS 快捷菜单</b>: 点击菜单栏图标即可查看所有已连接外设，并直接打开设置或手动刷新。</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>外设面板</b>: 实时续航估算、24 小时电量趋势图、别名及单设备警报。</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>警报与音效</b>: 低电量、极低电量及 100% 充满提醒，支持提示音试听。</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>个性化设置</b>: Liquid Glass / 深色 / 浅色 / 跟随系统主题、游戏 HUD 悬浮窗、快捷键与 22 种语言。</sub>
      </td>
    </tr>
  </table>
</div>

---

## 核心功能

### 极简任务栏电量条 (Windows 原生支持，macOS 可选启用)
- **4 种视觉主题:** 可选 **Liquid Glass** (超透明玻璃)、**深色**、**浅色** 或 **跟随系统** (自动匹配系统主题)。
- **简洁交互:** 左键点击电量条打开设置，右键打开快捷菜单，也可直接拖动到任意显示器。
- **智能任务栏适配:** 打开开始菜单、搜索或小组件时依然稳居前端，全屏看视频或玩游戏时自动隐藏。
- **自定义布局:** 一键调整设备排序、设置别名、隐藏单个设备，或开关百分比文字。

### 原生 macOS 菜单栏模式
- **菜单栏优先:** 在 macOS 上，BatteryDock 默认驻留在顶部菜单栏中，以电池图标和实时百分比并排显示最多 3 台设备，并在下拉菜单中展示完整的设备列表。
- **安静的后台常驻:** 空闲时在后台安静运行，不会在程序坞 (Dock) 中显示图标；打开设置窗口时会在程序坞显示 BatteryDock 图标，关闭后再次自动隐藏。
- **可选悬浮电量条:** 如果你也想在 macOS 上使用悬浮胶囊，可以随时在 **设置 > 电量条位置** 中启用。

### 可选游戏与全屏悬浮窗 (HUD)
- **默认关闭**，确保全屏观影和刷视频不受打扰。
- 开启后，在无边框全屏游戏中会自动显示在屏幕角落，避免团战中途突然没电。
- **任意摆放:** 支持 4 个角落预设 (可调边距) 或自由位置 X/Y (0% 到 100%)，带实时预览。
- **鼠标穿透 (Click-through):** 点击直接穿透到游戏画面，完全不干扰操作。
- **全局快捷键:** 自定义任意快捷键 (默认 `Alt + B`)，无需 Alt+Tab 即可在游戏内随时呼出或隐藏。

### 智能遥测与提醒
- **24 小时电量曲线:** 每个设备卡片均绘制轻量级本地充放电趋势图。
- **续航与休眠识别:** 估算剩余使用时间或充满所需时间，并识别设备休眠状态。
- **低电量、极低电量与 100% 充满提醒:** 支持全局或单设备阈值、单独静音、柔和提示音与 Windows 桌面通知。

### 内置 22 种语言
- 首次启动自动识别 Windows 系统语言并切换 (暂未支持的语言默认英文)。
- 按需加载 Windows 原生系统字体，确保各种文字清晰无方块。

---

## 支持硬件

BatteryDock 通过 HID、WinRT、macOS IOKit 和蓝牙直接读取硬件电量，无需后台常驻厂商软件。

| 类别 | 协议 / 方式 | 支持示例 |
| :--- | :--- | :--- |
| **Apple & macOS 蓝牙** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad, 以及 macOS 上的蓝牙音频或输入设备 |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT, & macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## 下载与安装

前往 **[Releases 页面](https://github.com/jorjanion/BatteryDock/releases/latest)** 获取最新版本:

### Windows (10 / 11)
1. 下载 **`BatteryDock-Setup-v1.2.0.exe`** (安装版) 或 **`BatteryDock-Windows-Portable.zip`** (免安装便携版)。
2. 运行后可在设置中按需开启开机自启。
3. 电量条将出现在任务栏时钟旁，内置 GitHub 自动更新检查 (可在设置中关闭)。

### macOS (Apple Silicon & Intel)
1. 下载 **`BatteryDock-macOS.dmg`** (同时适配 Apple Silicon 与 Intel Mac 的通用二进制包)。
2. 打开 DMG 镜像，将 **BatteryDock** 拖入 **应用程序 (Applications)** 文件夹。
3. 启动 BatteryDock 后，顶部菜单栏会显示电池图标与实时百分比；你也可以在设置中按需勾选 **随 macOS 开机自动启动**。

### 安全说明 (SmartScreen 与 macOS Gatekeeper)
由于 BatteryDock 是免费开源项目且尚未购买商业代码签名证书:
- **Windows SmartScreen:** 首次运行可能弹出 *"Windows 已保护你的电脑"* 提示。点击 **更多信息** 然后选择 **仍要运行**。
- **macOS Gatekeeper:** 系统可能提示无法验证开发者。请右键点击 **BatteryDock.app** 选择 **打开**，或前往 **系统设置 > 隐私与安全性 > 仍要打开** (也可在终端运行 `xattr -cr /Applications/BatteryDock.app`)。

所有发布包均通过 [`.github/workflows/release.yml`](../../.github/workflows/release.yml) 在 GitHub 托管构建机上从源码公开编译，你随时可以查阅或自行编译源码。

---

## 配置说明

设置保存在纯文本 TOML 文件中 (同目录下另有 `history.toml` 用于记录电量趋势)，在设置窗口中的修改会立即生效，无需重启:
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

---

## 从源码构建

环境要求: Windows 10/11 (MSVC 工具链) 或 macOS (Xcode Command Line Tools)，以及 [Rust](https://rustup.rs/)。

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
*(如需在 macOS 上构建通用 `.app` 应用包和 `.dmg` 镜像，请在安装 `aarch64-apple-darwin` 与 `x86_64-apple-darwin` 双目标后运行 `./scripts/package_macos.sh`。)*

---

## 参与贡献、Issue 与 Pull Request

BatteryDock 是社区驱动的开源项目，非常欢迎提交 Bug 报告、翻译、新设备适配请求与 PR。

- **未识别到你的设备？** 提交 **[设备支持请求](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)**。在 **设置 > 个性化 > 复制硬件诊断信息** 一键复制匿名报告并粘贴到 Issue 即可。
- **发现 Bug 或有新想法？** 欢迎提交 **[Issue](https://github.com/jorjanion/BatteryDock/issues)**，附上系统版本 (Windows 或 macOS) 和复现步骤。
- **想贡献代码？** 欢迎提交 Pull Request，提交前请运行 `cargo test --locked` 和 `cargo clippy --locked`。

---

## 开源协议

MIT 协议，详见 [LICENSE](../../LICENSE)。
