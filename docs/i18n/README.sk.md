<div align="center">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**Stav batérie všetkých bezdrôtových periférií v jednom čistom natívnom paneli pre Windows a macOS. Bez zbytočného softvéru výrobcov.**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[Stiahnuť v1.1.1](https://github.com/jorjanion/BatteryDock/releases/latest) · [Nahlásiť chybu](https://github.com/jorjanion/BatteryDock/issues/new) · [Požiadať o podporu zariadenia](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [Zmeny](../../CHANGELOG.md)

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
<b>Slovenčina</b> ·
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

Ak používate bezdrôtovú myš jednej značky, slúchadlá druhej a k tomu Bluetooth ovládač alebo slúchadlá, kontrola stavu batérie zvyčajne znamená mať spustené tri náročné aplikácie na pozadí alebo zdĺhavé hľadanie v nastaveniach systému.

**BatteryDock** to všetko nahrádza jednou ľahkou natívnou aplikáciou v Ruste: plávajúcou pilulkou na paneli úloh Windows 10/11 a natívnou ikonou v riadku ponuky na macOS (Apple Silicon aj Intel). Žiadny Electron, žiadna telemetria, žiadne účty a žiadny softvér výrobcov.

---

## Náhľad

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>Jedno zariadenie</b>: Ostrá vektorová ikona, farebný ukazovateľ a percentá priamo na paneli úloh.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>Viac zariadení vedľa seba</b>: Zmeňte poradie, premenujte alebo skryte vybrané zariadenia.</sub>
      </td>
    </tr>
  </table>
</div>

### macOS

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menubar.png" alt="BatteryDock v riadku ponuky macOS" /><br /><br />
        <sub><b>Riadok ponuky macOS</b>: Natívna ikona batérie a aktuálne percentá priamo v hornej lište, ticho na pozadí bez zahltenia Docku.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="Rýchla ponuka BatteryDock v macOS" /><br /><br />
        <sub><b>Rýchla ponuka macOS</b>: Kliknutím na ikonu v riadku ponuky zobrazíte všetky pripojené zariadenia a môžete rovno otvoriť Nastavenia alebo obnoviť zoznam.</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>Periférie</b>: Odhad výdrže, 24-h graf batérie, vlastné prezývky a upozornenia pre jednotlivé zariadenia.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>Upozornenia a zvuk</b>: Oznámenia pri nízkej, kritickej aj 100 % plnej batérii so zvukovým testom.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>Prispôsobenie</b>: Témy Liquid Glass / Tmavá / Svetlá / Systémová, herný HUD, klávesová skratka a 22 jazykov.</sub>
      </td>
    </tr>
  </table>
</div>

---

## Funkcie

### Minimálny ukazovateľ na paneli úloh (Windows a voliteľne macOS)
- **4 témy:** **Liquid Glass** (priehľadná), **Tmavá**, **Svetlá** alebo **Systémová** (automaticky podľa Windows).
- **Žiadny neporiadok:** Ľavý klik otvorí nastavenia, pravý rýchlu ponuku a potiahnutím ho presuniete na ktorýkoľvek monitor.
- **Inteligentné správanie:** Zostáva nad panelom úloh aj pri otvorení Štartu či Hľadania a automaticky sa skryje pri videu či hre na celú obrazovku.
- **Vlastné rozloženie:** Presúvajte poradie jedným kliknutím, premenujte alebo skryte zariadenia, prípadne zapnite/vypnite percentá.

### Natívny režim riadku ponuky macOS
- **Riadok ponuky na prvom mieste:** Na macOS žije BatteryDock predvolene v hornom riadku ponuky s ikonou batérie a aktuálnymi percentami až pre 3 zariadenia vedľa seba, plus kompletný zoznam zariadení v rozbaľovacej ponuke.
- **Tichý agent na pozadí:** Beží čisto na pozadí bez ikony v Docku, keď je neaktívny. Po otvorení Nastavení sa v Docku zobrazí ikona BatteryDock a po zatvorení opäť zmizne.
- **Voliteľná plávajúca pilulka:** Dávate prednosť plávajúcej batériovej pilulke aj na macOS? Kedykoľvek ju môžete zapnúť v **Nastavenia > Umiestnenie panela**.

### Voliteľný herný prekryv (HUD)
- **Predvolene vypnutý**, aby nerušil pri sledovaní filmov a YouTube.
- Po zapnutí sa zobrazí v rohu obrazovky pri hraní v bezokrajovom režime celej obrazovky.
- **Kdekoľvek na obrazovke:** 4 rohy s nastaviteľným okrajom alebo vlastná pozícia X/Y (0 % až 100 %) so živým náhľadom.
- **Click-through:** Kliknutia myšou prechádzajú priamo do hry.
- **Globálna skratka:** Nastavte ľubovoľnú kombináciu (predvolene `Alt + B`) na okamžité skrytie alebo zobrazenie bez Alt+Tab.

### Inteligentná telemetria a upozornenia
- **24-hodinová história:** Každá karta obsahuje ľahký lokálny graf nabíjania a vybíjania.
- **Výdrž a režim spánku:** Odhaduje zostávajúci čas alebo čas do plného nabitia a deteguje neaktívne zariadenia.
- **Upozornenia na nízku, kritickú a 100 % batériu:** Globálne aj vlastné prahy, stlmenie, jemný zvuk a natívne oznámenia Windows.

### 22 vstavaných jazykov
- Pri prvom spustení automaticky rozpozná jazyk Windows (inak použije angličtinu).
- Na vyžiadanie načíta natívne písma Windows pre ostré vykreslenie všetkých abecied.

---

## Podporovaný hardvér

BatteryDock komunikuje s hardvérom priamo cez HID, WinRT, macOS IOKit a Bluetooth bez zbytočného softvéru výrobcov na pozadí.

| Kategória | Protokol / Metóda | Podporované príklady |
| :--- | :--- | :--- |
| **Apple & macOS Bluetooth** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad a Bluetooth audio či vstupné zariadenia na macOS |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **VXE / ATK Wireless Mice** | Native ATK/WE vendor HID | VXE R1 SE / SE+, R1 Pro Max, R1 Compx, ATK Nearlink dongles |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT a macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## Stiahnutie a inštalácia

Stiahnite najnovšiu verziu na **[stránke Releases](https://github.com/jorjanion/BatteryDock/releases/latest)**:

### Windows (10 / 11)
1. Stiahnite **`BatteryDock-Setup-v1.1.1.exe`** (inštalátor) alebo **`BatteryDock-Windows-Portable.zip`** (prenosná verzia bez inštalácie).
2. Spustite aplikáciu a voliteľne zapnite spustenie pri štarte Windows v Nastaveniach.
3. Panel sa zobrazí vedľa hodín s automatickými aktualizáciami z GitHubu (dá sa vypnúť v Nastaveniach).

### macOS (Apple Silicon aj Intel)
1. Stiahnite **`BatteryDock-macOS.dmg`** (univerzálna binárka pre Macy s Apple Silicon aj Intel).
2. Otvorte DMG a pretiahnite **BatteryDock** do priečinka **Aplikácie** (**Applications**).
3. Spustite BatteryDock. V hornom riadku ponuky uvidíte ikonu batérie s aktuálnymi percentami a v Nastaveniach môžete voliteľne zapnúť **Spustiť BatteryDock pri štarte macOS**.

### Bezpečnostné poznámky (SmartScreen a macOS Gatekeeper)
Keďže je BatteryDock bezplatný open-source projekt bez plateného podpisového certifikátu:
- **Windows SmartScreen** môže pri prvom spustení zobraziť *„Systém Windows ochránil váš počítač“*. Kliknite na **Ďalšie informácie** a potom na **Presto spustiť**.
- **macOS Gatekeeper** môže uviesť, že aplikáciu nie je možné overiť. Kliknite pravým tlačidlom na **BatteryDock.app** a zvoľte **Otvoriť**, alebo prejdite do **Nastavenia systému > Súkromie a bezpečnosť > Presto otvoriť** (prípadne spustite `xattr -cr /Applications/BatteryDock.app`).

Každá binárka vydania je zostavovaná verejne zo zdrojového kódu na GitHub runneroch v [`.github/workflows/release.yml`](../../.github/workflows/release.yml) a kód si môžete kedykoľvek skontrolovať alebo sami zostaviť.

---

## Konfigurácia

Nastavenia sa ukladajú do obyčajného súboru TOML (spolu so súborom `history.toml` pre trendy batérie v tom istom priečinku):
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

Všetko sa dá upravovať živo v okne Nastavení a zmeny sa prejavia okamžite bez reštartu.

---

## Zostavenie zo zdrojového kódu

Požiadavky: Windows 10/11 (MSVC toolchain) alebo macOS (Xcode Command Line Tools) a [Rust](https://rustup.rs/).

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
*(Na zostavenie univerzálneho balíčka `.app` a `.dmg` na macOS spustite `./scripts/package_macos.sh` s nainštalovanými cieľmi `aarch64-apple-darwin` a `x86_64-apple-darwin`.)*

---

## Prispievanie, Issues a Pull Requesty

BatteryDock je open source riadený komunitou. Hlásenia chýb, preklady, návrhy zariadení aj PR sú vždy vítané.

- **Vaše zariadenie sa nezobrazuje?** Otvorte **[žiadosť o podporu zariadenia](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)**. Kliknite na **Nastavenia > Prispôsobenie > Kopírovať diagnostiku hardvéru** a vložte anonymizovaný výpis.
- **Chyba alebo nápad?** Otvorte **[Issue](https://github.com/jorjanion/BatteryDock/issues)** s verziou vášho OS (Windows alebo macOS) a krokmi na reprodukciu.
- **Chcete pridať kód?** Pull Requesty sú vítané. Pred odoslaním spustite `cargo test --locked` a `cargo clippy --locked`.

---

## Licencia

Licencia MIT. Pozri [LICENSE](../../LICENSE).