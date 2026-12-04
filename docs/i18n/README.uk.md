<div align="center">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**Заряд усіх бездротових пристроїв в одній легкій нативній панелі для Windows і macOS. Без зайвого софту виробників.**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[Завантажити v1.2.0](https://github.com/jorjanion/BatteryDock/releases/latest) · [Повідомити про помилку](https://github.com/jorjanion/BatteryDock/issues/new) · [Запросити пристрій](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [Зміни](../../CHANGELOG.md)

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
<b>Українська</b> ·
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

Якщо ви користуєтеся бездротовою мишею одного бренду, гарнітурою іншого та Bluetooth-навушниками або геймпадом, перевірка заряду зазвичай вимагає тримати у фоні кілька важких програм або постійно зазирати в системні налаштування.

**BatteryDock** замінює все це одним легким нативним додатком на Rust: плаваючою панеллю прямо на панелі завдань Windows 10/11 і нативною іконкою в рядку меню macOS (Apple Silicon та Intel). Без Electron, телеметрії, акаунтів і зайвих фірмових пакетів.

---

## Скріншоти

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>Один пристрій</b>: Чітка векторна іконка, кольоровий індикатор і відсоток на панелі завдань.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>Кілька пристроїв</b>: Змінюйте порядок, перейменовуйте або приховуйте зайві пристрої.</sub>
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
        <sub><b>Рядок меню macOS</b>: Нативна іконка батареї та актуальні відсотки прямо у верхній панелі, з тихою роботою у фоні без захаращення Dock.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="BatteryDock macOS Menu Bar dropdown" /><br /><br />
        <sub><b>Швидке меню macOS</b>: Натисніть на іконку в рядку меню, щоб побачити всі підключені пристрої, перейти до налаштувань або оновити дані.</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>Пристрої</b>: Оцінка автономності, графік заряду за 24 години, власні назви та окремі сповіщення.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>Сповіщення та звук</b>: Попередження про низький, критичний і 100% заряд із перевіркою звуку.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>Персоналізація</b>: Теми Liquid Glass / Темна / Світла / Системна, ігровий HUD, гаряча клавіша та 22 мови.</sub>
      </td>
    </tr>
  </table>
</div>

---

## Можливості

### Мінімалістична панель на панелі завдань (Windows та опціонально на macOS)
- **4 теми оформлення:** **Liquid Glass** (прозора), **Темна**, **Світла** або **Системна** (автоматично повторює тему ОС).
- **Нічого зайвого:** Лівий клік відкриває налаштування, правий викликає швидке меню, а перетягуванням панель можна розмістити на будь-якому моніторі.
- **Розумна поведінка:** Залишається поверх панелі завдань навіть при відкритому «Пуску» чи «Пошуку» і автоматично ховається в повноекранному відео та іграх.
- **Гнучкий макет:** Змінюйте порядок в один клік, давайте власні назви, приховуйте пристрої або вимикайте показ відсотків.

### Нативний режим рядка меню macOS
- **Рядок меню передусім:** На macOS BatteryDock за замовчуванням працює у верхньому рядку меню, показуючи іконку батареї та відсотки заряду до 3 пристроїв поруч, а також повний список у випадному меню.
- **Тихий фоновий агент:** Чисто працює у фоні без іконки в Dock під час простою. Коли ви відкриваєте Налаштування, іконка BatteryDock з'являється в Dock і зникає після закриття вікна.
- **Опціональна плаваюча панель:** Хочете мати плаваючу панель і на macOS? Її можна будь-коли увімкнути в розділі **Налаштування > Розташування дока**.

### Ігровий та повноекранний оверлей (HUD)
- **Вимкнений за замовчуванням**, щоб не заважати під час перегляду фільмів і YouTube.
- Після увімкнення автоматично з'являється у куті екрана в іграх у повноекранному режимі без рамки.
- **Будь-яке місце екрана:** 4 кути з регульованим відступом або вільна позиція X/Y (0% - 100%) з живим переглядом.
- **Режим Click-through:** Кліки миші проходять крізь оверлей прямо в гру.
- **Глобальна гаряча клавіша:** Призначте будь-яку комбінацію (за замовчуванням `Alt + B`), щоб перемикати HUD без Alt+Tab.

### Розумна телеметрія та сповіщення
- **Історія за 24 години:** На картці кожного пристрою відображається легкий локальний графік.
- **Автономність і режим сну:** Оцінює залишок роботи або зарядки та розпізнає сплячий режим.
- **Сповіщення про низький, критичний і 100% заряд:** Загальні чи індивідуальні пороги, вимкнення для окремих пристроїв, м'який звук і сповіщення Windows.

### 22 вбудовані мови
- Автоматично визначає мову Windows при першому запуску (англійська за замовчуванням для непідтримуваних).
- Завантажує системні шрифти Windows за потреби для чіткого відображення всіх алфавітів.

---

## Підтримуване обладнання

BatteryDock читає заряд напряму через HID, WinRT, macOS IOKit та Bluetooth без софту виробників.

| Категорія | Протокол / Метод | Підтримувані приклади |
| :--- | :--- | :--- |
| **Apple та Bluetooth на macOS** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad та аудіо- або пристрої введення Bluetooth на macOS |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT та macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## Завантаження та встановлення

Завантажте останню версію зі **[сторінки Releases](https://github.com/jorjanion/BatteryDock/releases/latest)**:

### Windows (10 / 11)
1. Завантажте **`BatteryDock-Setup-v1.2.0.exe`** (інсталятор Windows) або **`BatteryDock-Windows-Portable.zip`** (портативна версія без встановлення).
2. Запустіть і за бажанням увімкніть **Запускати BatteryDock разом із Windows** у налаштуваннях.
3. Панель з'явиться біля годинника. Вбудовані автооновлення з GitHub тримають програму актуальною (їх можна вимкнути в налаштуваннях).

### macOS (Apple Silicon та Intel)
1. Завантажте **`BatteryDock-macOS.dmg`** (універсальний бінарний файл для Mac з Apple Silicon та Intel).
2. Відкрийте DMG і перетягніть **BatteryDock** до папки **Програми (Applications)**.
3. Запустіть BatteryDock. У верхньому рядку меню з'явиться іконка батареї з відсотками заряду, а за бажанням можна увімкнути **Запускати BatteryDock разом із macOS** у налаштуваннях.

### Примітки щодо безпеки (SmartScreen та macOS Gatekeeper)
Оскільки BatteryDock є безкоштовним open-source проєктом без платного сертифіката підпису:
- **Windows SmartScreen** під час першого запуску може показати попередження *«Windows захистила ваш ПК»*. Натисніть **Додатково**, а потім **Виконати все одно**.
- **macOS Gatekeeper** може повідомити, що неможливо перевірити програму. Клацніть правою кнопкою миші на **BatteryDock.app** і виберіть **Відкрити**, або перейдіть до **Системні параметри > Приватність і безпека > Все одно відкрити** (або виконайте `xattr -cr /Applications/BatteryDock.app`).

Усі релізи публічно збираються з вихідного коду на раннерах GitHub у [`.github/workflows/release.yml`](../../.github/workflows/release.yml), і ви можете переглянути або зібрати код самостійно в будь-який час.

---

## Конфігурація

Налаштування зберігаються у звичайному файлі TOML (поруч із `history.toml` для історії заряду в тій самій теці):
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

Усе можна змінювати наживо з вікна налаштувань, і зміни застосовуються миттєво без перезапуску.

---

## Збірка з вихідного коду

Вимоги: Windows 10/11 (інструментарій MSVC) або macOS (Xcode Command Line Tools), а також [Rust](https://rustup.rs/).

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
*(Щоб зібрати універсальний пакунок `.app` і `.dmg` на macOS, запустіть `./scripts/package_macos.sh` із встановленими цілями `aarch64-apple-darwin` та `x86_64-apple-darwin`.)*

---

## Участь, Issues та Pull Requests

BatteryDock розвивається відкрито зі спільнотою. Повідомлення про баги, переклади, запити пристроїв і PR завжди вітаються.

- **Пристрій не видно?** Створіть **[запит підтримки пристрою](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)**. Відкрийте **Налаштування > Персоналізація > Копіювати діагностику обладнання** і вставте анонімний звіт в issue.
- **Помилка чи ідея?** Створіть **[Issue](https://github.com/jorjanion/BatteryDock/issues)** із версією ОС (Windows або macOS) і кроками відтворення.
- **Хочете додати код?** Pull Requests вітаються. Запустіть `cargo test --locked` і `cargo clippy --locked` перед надсиланням.

---

## Ліцензія

Ліцензія MIT. Детальніше в [LICENSE](../../LICENSE).
