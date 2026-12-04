<div align="center">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**Заряд всех беспроводных устройств в одной лёгкой нативной панели для Windows и macOS. Без тяжёлых программ производителей.**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[Скачать v1.2.0](https://github.com/jorjanion/BatteryDock/releases/latest) · [Сообщить об ошибке](https://github.com/jorjanion/BatteryDock/issues/new) · [Запросить устройство](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [Список изменений](../../CHANGELOG.md)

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
<b>Русский</b> ·
<a href="README.uk.md">Українська</a> ·
<a href="README.tr.md">Türkçe</a> ·
<a href="README.ar.md">العربية</a> ·
<a href="README.hi.md">हिन्दी</a> ·
<a href="README.id.md">Bahasa Indonesia</a> ·
<a href="README.vi.md">Tiếng Việt</a> ·
<a href="README.ja.md">日本語</a> ·
<a href="README.ko.md">한국어</a> ·
<a href="README.zh-CN.md">简体中文</a> ·
<a href="README.zh-TW.md">繁體中文</a>
</sub>

</div>

---

Если вы пользуетесь беспроводной мышью одного бренда, гарнитурой другого и Bluetooth-наушниками или геймпадом, проверка заряда обычно требует держать в фоне несколько тяжёлых программ или постоянно заходить в системные настройки.

**BatteryDock** заменяет всё это одним лёгким нативным приложением на Rust: плавающей панелью прямо на панели задач Windows 10/11 и нативным значком в строке меню macOS (Apple Silicon и Intel). Без Electron, телеметрии, аккаунтов и лишних фирменных утилит.

---

## Скриншоты

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>Одно устройство</b>: Чёткая векторная иконка, цветной индикатор и процент заряда на панели задач.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>Несколько устройств сразу</b>: Меняйте порядок, переименовывайте или скрывайте ненужные устройства.</sub>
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
        <sub><b>Строка меню macOS</b>: Нативный значок батареи и актуальные проценты заряда прямо в верхней панели, с тихой работой в фоне без перегрузки Dock.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="BatteryDock macOS Menu Bar dropdown" /><br /><br />
        <sub><b>Быстрое меню macOS</b>: Нажмите на значок в строке меню, чтобы увидеть все подключённые устройства, открыть настройки или обновить данные.</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>Устройства</b>: Прогноз времени работы, график заряда за 24 часа, свои имена и отдельные пороги уведомлений.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>Уведомления и звук</b>: Оповещения о низком, критическом и 100% заряде с проверкой звука.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>Настройка</b>: Темы Liquid Glass / Тёмная / Светлая / Системная, игровой HUD, горячие клавиши и 22 языка.</sub>
      </td>
    </tr>
  </table>
</div>

---

## Возможности

### Минималистичная панель на панели задач (Windows и опционально на macOS)
- **4 темы оформления:** **Liquid Glass** (ультрапрозрачная), **Тёмная**, **Светлая** или **Системная** (автоматически подстраивается под тему ОС).
- **Ничего лишнего:** Левый клик открывает настройки, правый вызывает быстрое меню, а перетаскиванием панель можно разместить на любом мониторе.
- **Умное поведение:** Всегда остаётся поверх панели задач даже при открытом «Пуске» или «Поиске» и автоматически скрывается в полноэкранном видео и играх.
- **Гибкая настройка:** Меняйте порядок устройств в один клик, задавайте удобные имена, скрывайте устройства или отключайте отображение процентов.

### Нативный режим строки меню macOS
- **Строка меню на первом месте:** На macOS BatteryDock по умолчанию живёт в верхней строке меню, показывая иконку батареи и проценты заряда до 3 устройств рядом, а также полный список устройств в выпадающем меню.
- **Тихий фоновый режим:** Работает в фоне без иконки в Dock, пока окно закрыто. При открытии настроек иконка BatteryDock появляется в Dock и снова исчезает после закрытия окна.
- **Плавающая панель по желанию:** Хотите использовать плавающую панель и на macOS? Её можно включить в любой момент в разделе **Настройки > Расположение дока**.

### Игровой и полноэкранный оверлей (HUD)
- **Отключён по умолчанию**, чтобы не мешать при просмотре фильмов и YouTube.
- При включении BatteryDock автоматически появляется в углу экрана в полноэкранных играх без рамки.
- **Любая точка экрана:** 4 угла с настраиваемым отступом или свободная позиция X/Y (от 0% до 100%) с предпросмотром в реальном времени.
- **Режим Click-through:** Клики мыши проходят сквозь оверлей прямо в игру.
- **Глобальная горячая клавиша:** Назначьте любое сочетание (по умолчанию `Alt + B`), чтобы включать или скрывать HUD прямо в игре без Alt+Tab.

### Умная телеметрия и уведомления
- **История заряда за 24 часа:** На карточке каждого устройства отображается компактный график зарядки и разряда.
- **Прогноз автономности и сон:** Оценивает оставшееся время работы или зарядки и определяет спящий режим устройства.
- **Уведомления о низком, критическом и 100% заряде:** Общие или индивидуальные пороги, отключение звука для выбранных устройств, мягкий сигнал и нативные уведомления Windows.

### 22 встроенных языка
- При первом запуске автоматически определяет язык Windows и включает его (или английский по умолчанию).
- Подгружает системные шрифты Windows по требованию для чёткого отображения любых алфавитов.

---

## Поддерживаемые устройства

BatteryDock читает заряд напрямую через HID, WinRT, macOS IOKit и Bluetooth без софта от производителей.

| Категория | Протокол / Метод | Поддерживаемые примеры |
| :--- | :--- | :--- |
| **Apple и Bluetooth на macOS** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad и аудио- или устройства ввода Bluetooth на macOS |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT и macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## Скачивание и установка

Скачайте актуальную версию на **[странице Releases](https://github.com/jorjanion/BatteryDock/releases/latest)**:

### Windows (10 / 11)
1. Скачайте **`BatteryDock-Setup-v1.2.0.exe`** (установщик Windows) или **`BatteryDock-Windows-Portable.zip`** (портативная версия без установки).
2. Запустите файл и при желании включите **Запускать BatteryDock при входе в Windows** в настройках.
3. Панель появится рядом с часами. Встроенные автообновления с GitHub поддерживают актуальную версию (их можно отключить в настройках).

### macOS (Apple Silicon и Intel)
1. Скачайте **`BatteryDock-macOS.dmg`** (универсальный бинарный файл для Mac с Apple Silicon и Intel).
2. Откройте образ DMG и перетащите **BatteryDock** в папку **Программы (Applications)**.
3. Запустите BatteryDock. В верхней строке меню появится иконка батареи с процентами заряда, а при желании можно включить **Запускать BatteryDock при входе в macOS** в настройках.

### Примечания о безопасности (SmartScreen и macOS Gatekeeper)
Поскольку это бесплатный проект с открытым исходным кодом без платного сертификата подписи:
- **Windows SmartScreen** при первом запуске может показать предупреждение *«Система Windows защитила ваш компьютер»*. Нажмите **Подробнее**, затем **Выполнить в любом случае**.
- **macOS Gatekeeper** может сообщить, что не удаётся проверить подлинность приложения. Нажмите правой кнопкой мыши на **BatteryDock.app** и выберите **Открыть**, либо перейдите в **Системные настройки > Конфиденциальность и безопасность > Подтвердить вход (Открыть в любом случае)** (или выполните `xattr -cr /Applications/BatteryDock.app`).

Каждый релиз собирается публично из исходного кода на раннерах GitHub в [`.github/workflows/release.yml`](../../.github/workflows/release.yml), и вы в любой момент можете проверить или собрать код самостоятельно.

---

## Конфигурация

Настройки хранятся в обычном файле TOML (вместе с `history.toml` для истории заряда в той же папке):
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

Все параметры можно менять прямо в окне настроек, и изменения применяются мгновенно без перезапуска.

---

## Сборка из исходного кода

Требования: Windows 10/11 (инструментарий MSVC) или macOS (Xcode Command Line Tools), а также [Rust](https://rustup.rs/).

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
*(Чтобы собрать универсальный пакет `.app` и образ `.dmg` на macOS, запустите `./scripts/package_macos.sh` при установленных целях `aarch64-apple-darwin` и `x86_64-apple-darwin`.)*

---

## Участие, Issues и Pull Requests

BatteryDock развивается открыто вместе с сообществом. Сообщения об ошибках, переводы, запросы устройств и PR всегда приветствуются.

- **Устройство не отображается?** Создайте **[запрос поддержки устройства](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)**. Откройте **Настройки > Настройка > Копировать диагностику устройств** и вставьте анонимный отчёт прямо в issue.
- **Нашли баг или есть идея?** Создайте **[Issue](https://github.com/jorjanion/BatteryDock/issues)** с версией ОС (Windows или macOS) и шагами воспроизведения.
- **Хотите добавить бренд или функцию?** Pull Requests приветствуются. Запустите `cargo test --locked` и `cargo clippy --locked` перед отправкой.

---

## Лицензия

Лицензия MIT. Подробнее в [LICENSE](../../LICENSE).
