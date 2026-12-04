<div align="center">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**Stav baterie všech bezdrátových periferií v jedné čisté nativní liště pro Windows a macOS. Bez zbytečného softwaru výrobců.**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[Stáhnout v1.2.0](https://github.com/jorjanion/BatteryDock/releases/latest) · [Nahlásit chybu](https://github.com/jorjanion/BatteryDock/issues/new) · [Požádat o podporu zařízení](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [Změny](../../CHANGELOG.md)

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
<b>Čeština</b> ·
<a href="README.ru.md">Русский</a> ·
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

Pokud používáte bezdrátovou myš jedné značky, sluchátka druhé a k tomu Bluetooth ovladač nebo sluchátka, kontrola stavu baterie obvykle znamená mít spuštěné tři náročné aplikace na pozadí nebo složitě hledat v nastavení systému.

**BatteryDock** to vše nahrazuje jednou lehkou nativní aplikací v Rustu: plovoucí pilulkou na hlavním panelu Windows 10/11 a nativní ikonou v řádku nabídek na macOS (Apple Silicon i Intel). Žádný Electron, žádná telemetrie, žádné účty a žádný software výrobců.

---

## Náhled

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>Jedno zařízení</b>: Ostrá vektorová ikona, barevný ukazatel a procenta na hlavním panelu.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>Více zařízení</b>: Změňte pořadí, přejmenujte nebo skryjte vybraná zařízení.</sub>
      </td>
    </tr>
  </table>
</div>

### macOS

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menubar.png" alt="BatteryDock v řádku nabídek macOS" /><br /><br />
        <sub><b>Řádek nabídek macOS</b>: Nativní ikona baterie a aktuální procenta přímo v horní liště, tiše na pozadí bez zahlcení Docku.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="Rychlá nabídka BatteryDock v macOS" /><br /><br />
        <sub><b>Rychlá nabídka macOS</b>: Kliknutím na ikonu v řádku nabídek zobrazíte všechna připojená zařízení a můžete rovnou otevřít Nastavení nebo obnovit seznam.</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>Periferie</b>: Odhad výdrže, 24h graf baterie, vlastní názvy a upozornění pro jednotlivá zařízení.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>Upozornění a zvuk</b>: Oznámení při nízké, kritické i 100% plné baterii se zvukovým testem.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>Přizpůsobení</b>: Motivy Liquid Glass / Tmavý / Světlý / Systémový, herní HUD, klávesová zkratka a 22 jazyků.</sub>
      </td>
    </tr>
  </table>
</div>

---

## Funkce

### Minimalistický ukazatel na hlavním panelu (Windows a volitelně macOS)
- **4 motivy:** **Liquid Glass** (průhledný), **Tmavý**, **Světlý** nebo **Systémový** (automaticky podle Windows).
- **Čisté ovládání:** Levý klik otevře nastavení, pravý rychlou nabídku a tažením jej přesunete na jakýkoli monitor.
- **Chytré chování:** Zůstává nad hlavním panelem i při otevření Startu či Hledání a automaticky se skryje při videu či hře na celou obrazovku.
- **Vlastní rozvržení:** Přesouvejte pořadí jedním kliknutím, přejmenujte či skryjte zařízení nebo zapněte/vypněte procenta.

### Nativní režim řádku nabídek macOS
- **Řádek nabídek na prvním místě:** Na macOS žije BatteryDock ve výchozím nastavení v horním řádku nabídek s ikonou baterie a aktuálními procenty až pro 3 zařízení vedle sebe, plus kompletní seznam zařízení v rozbalovací nabídce.
- **Tichý agent na pozadí:** Běží čistě na pozadí bez ikony v Docku, když je neaktivní. Po otevření Nastavení se v Docku zobrazí ikona BatteryDock a po zavření opět zmizí.
- **Volitelná plovoucí pilulka:** Dáváte přednost plovoucí bateriové pilulce i na macOS? Kdykoli ji můžete zapnout v **Nastavení > Umístění panelu**.

### Volitelný herní překryv (HUD)
- **Ve výchozím stavu vypnutý**, aby nerušil při sledování filmů a YouTube.
- Po zapnutí se zobrazí v rohu obrazovky při hraní v bezokrajovém režimu celé obrazovky.
- **Kdekoli na obrazovce:** 4 rohy s nastavitelným okrajem nebo vlastní pozice X/Y (0% až 100%) s živým náhledem.
- **Click-through:** Kliknutí myší procházejí přímo do hry.
- **Globální zkratka:** Nastavte libovolnou kombinaci (výchozí `Alt + B`) pro okamžité skrytí nebo zobrazení bez Alt+Tab.

### Chytrá telemetrie a upozornění
- **24hodinová historie:** Každá karta obsahuje lehký lokální graf nabíjení a vybíjení.
- **Výdrž a režim spánku:** Odhaduje zbývající čas nebo dobu do plného nabití a detekuje neaktivní zařízení.
- **Upozornění na nízkou, kritickou a 100% baterii:** Globální i vlastní prahy, ztlumení, jemný zvuk a oznámení Windows.

### 22 vestavěných jazyků
- Při prvním spuštění automaticky rozpozná jazyk Windows (jinak použije angličtinu).
- Na vyžádání načítá nativní písma Windows pro ostré vykreslení všech abeced.

---

## Podporovaný hardware

BatteryDock komunikuje s hardwarem přímo přes HID, WinRT, macOS IOKit a Bluetooth bez zbytečného softwaru výrobců na pozadí.

| Kategorie | Protokol / Metoda | Podporované příklady |
| :--- | :--- | :--- |
| **Apple & macOS Bluetooth** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad a Bluetooth audio či vstupní zařízení na macOS |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT a macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## Stažení a instalace

Stáhněte nejnovější verzi na **[stránce Releases](https://github.com/jorjanion/BatteryDock/releases/latest)**:

### Windows (10 / 11)
1. Stáhněte **`BatteryDock-Setup-v1.2.0.exe`** (instalátor) nebo **`BatteryDock-Windows-Portable.zip`** (přenosná verze bez instalace).
2. Spusťte aplikaci a volitelně zapněte spuštění při startu Windows v Nastavení.
3. Panel se zobrazí vedle hodin s automatickými aktualizacemi z GitHubu (lze vypnout v Nastavení).

### macOS (Apple Silicon i Intel)
1. Stáhněte **`BatteryDock-macOS.dmg`** (univerzální binárka pro Macy s Apple Silicon i Intel).
2. Otevřete DMG a přetáhněte **BatteryDock** do složky **Aplikace** (**Applications**).
3. Spusťte BatteryDock. V horním řádku nabídek uvidíte ikonu baterie s aktuálními procenty a v Nastavení můžete volitelně zapnout **Spustit BatteryDock při startu macOS**.

### Bezpečnostní poznámky (SmartScreen a macOS Gatekeeper)
Protože je BatteryDock bezplatný open-source projekt bez placeného podpisového certifikátu:
- **Windows SmartScreen** může při prvním spuštění zobrazit *"Systém Windows ochránil váš počítač"*. Klikněte na **Další informace** a poté na **Přesto spustit**.
- **macOS Gatekeeper** může uvést, že aplikaci nelze ověřit. Klikněte pravým tlačítkem na **BatteryDock.app** a zvolte **Otevřít**, nebo přejděte do **Nastavení systému > Soukromí a zabezpečení > Přesto otevřít** (případně spusťte `xattr -cr /Applications/BatteryDock.app`).

Každá binárka vydání je sestavována veřejně ze zdrojového kódu na GitHub runnerech v [`.github/workflows/release.yml`](../../.github/workflows/release.yml) a kód si můžete kdykoli zkontrolovat nebo sami sestavit.

---

## Konfigurace

Nastavení se ukládá do prostého souboru TOML (spolu se souborem `history.toml` pro trendy baterie ve stejné složce):
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

Vše lze upravovat živě v okně Nastavení a změny se projeví ihned bez restartu.

---

## Sestavení ze zdrojového kódu

Požadavky: Windows 10/11 (MSVC toolchain) nebo macOS (Xcode Command Line Tools) a [Rust](https://rustup.rs/).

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
*(Pro sestavení univerzálního balíčku `.app` a `.dmg` na macOS spusťte `./scripts/package_macos.sh` s nainstalovanými cíli `aarch64-apple-darwin` a `x86_64-apple-darwin`.)*

---

## Přispívání, Issues a Pull Requesty

BatteryDock je open source řízený komunitou. Hlášení chyb, překlady, návrhy zařízení i PR jsou vždy vítány.

- **Vaše zařízení se nezobrazuje?** Otevřete **[žádost o podporu zařízení](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)**. Klikněte na **Nastavení > Přizpůsobení > Kopírovat diagnostiku hardwaru** a vložte anonymizovaný výpis.
- **Chyba nebo nápad?** Otevřete **[Issue](https://github.com/jorjanion/BatteryDock/issues)** s verzí vašeho OS (Windows nebo macOS) a kroky k reprodukci.
- **Chcete přidat kód?** Pull Requesty jsou vítány. Před odesláním spusťte `cargo test --locked` a `cargo clippy --locked`.

---

## Licence

Licence MIT. Viz [LICENSE](../../LICENSE).
