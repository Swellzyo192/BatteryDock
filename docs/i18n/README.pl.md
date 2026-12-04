<div align="center">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**Poziom baterii wszystkich urządzeń bezprzewodowych w jednym czystym, natywnym pasku dla Windows i macOS. Bez zbędnego oprogramowania producentów.**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[Pobierz v1.2.0](https://github.com/jorjanion/BatteryDock/releases/latest) · [Zgłoś błąd](https://github.com/jorjanion/BatteryDock/issues/new) · [Poproś o wsparcie urządzenia](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [Zmiany](../../CHANGELOG.md)

<br />

<sub>
<a href="../../README.md">English</a> ·
<a href="README.es.md">Español</a> ·
<a href="README.fr.md">Français</a> ·
<a href="README.de.md">Deutsch</a> ·
<a href="README.pt-BR.md">Português</a> ·
<a href="README.it.md">Italiano</a> ·
<a href="README.nl.md">Nederlands</a> ·
<b>Polski</b> ·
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
<a href="README.zh-CN.md">简体中文</a> ·
<a href="README.zh-TW.md">繁體中文</a>
</sub>

</div>

---

Jeśli używasz bezprzewodowej myszy jednej marki, słuchawek innej i do tego kontrolera lub słuchawek Bluetooth, sprawdzanie poziomu baterii wymaga zwykle uruchamiania trzech ciężkich aplikacji w tle albo szukania w ustawieniach systemu.

**BatteryDock** zastępuje to wszystko jedną lekką, natywną aplikacją w Rust: pływającą pastylką na pasku zadań Windows 10/11 oraz natywną ikoną na pasku menu w macOS (Apple Silicon i Intel). Bez Electrona, bez telemetrii, bez kont i bez pakietów od producentów.

---

## Podgląd

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>Jedno urządzenie</b>: Wyraźna ikona wektorowa, kolorowy pasek baterii i procent na pasku zadań.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>Wiele urządzeń</b>: Zmieniaj kolejność, nadawaj własne nazwy lub ukrywaj wybrane urządzenia.</sub>
      </td>
    </tr>
  </table>
</div>

### macOS

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menubar.png" alt="BatteryDock na pasku menu macOS" /><br /><br />
        <sub><b>Pasek menu macOS</b>: Natywna ikona baterii i procenty na żywo prosto na górnym pasku, działające cicho w tle bez zaśmiecania Docka.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="Rozwijane menu BatteryDock w macOS" /><br /><br />
        <sub><b>Szybkie menu macOS</b>: Kliknij ikonę na pasku menu, aby zobaczyć wszystkie podłączone urządzenia i szybko przejść do Ustawień lub odświeżyć listę.</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>Urządzenia</b>: Szacowany czas pracy, wykres 24h, własne nazwy i progi alertów dla każdego sprzętu.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>Alerty i dźwięk</b>: Powiadomienia o niskim, krytycznym i 100% poziomie naładowania z podglądem dźwięku.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>Personalizacja</b>: Motywy Liquid Glass / Ciemny / Jasny / Systemowy, nakładka HUD do gier, skrót i 22 języków.</sub>
      </td>
    </tr>
  </table>
</div>

---

## Funkcje

### Minimalistyczna pastylka na pasku zadań (Windows i opcjonalnie macOS)
- **4 motywy:** **Liquid Glass** (przezroczysty), **Ciemny**, **Jasny** lub **Systemowy** (dopasowany do Windows).
- **Prosta obsługa:** Lewy klik otwiera ustawienia, prawy szybkie menu, a przeciągnięcie pozwala ustawić pasek na dowolnym monitorze.
- **Inteligentne zachowanie:** Pozostaje nad paskiem zadań nawet przy otwartym menu Start czy Wyszukiwaniu i automatycznie znika na pełnym ekranie.
- **Własny układ:** Zmieniaj kolejność urządzeń jednym kliknięciem, dodawaj nazwy, ukrywaj sprzęt lub przełączaj wyświetlanie procentów.

### Natywny tryb paska menu w macOS
- **Pasek menu przede wszystkim:** W macOS BatteryDock domyślnie działa na górnym pasku menu z ikoną baterii i podglądem procentów na żywo dla maksymalnie 3 urządzeń obok siebie oraz pełną listą sprzętu w rozwijanym menu.
- **Cichy agent w tle:** Działa dyskretnie w tle bez ikony w Docku w stanie spoczynku. Po otwarciu Ustawień pojawia się w Docku z ikoną BatteryDock i znika ponownie po zamknięciu okna.
- **Opcjonalna pływająca pastylka:** Wolisz pływającą pastylkę baterii także w macOS? Możesz ją włączyć w dowolnym momencie w **Ustawienia > Położenie paska**.

### Opcjonalna nakładka w grach (HUD)
- **Domyślnie wyłączona**, aby nie przeszkadzać podczas oglądania filmów na pełnym ekranie.
- Po włączeniu pojawia się w rogu ekranu podczas gier w trybie pełnoekranowym bez ramki.
- **Dowolne położenie:** 4 narożniki z regulowanym marginesem lub własna pozycja X/Y (0% do 100%) z podglądem na żywo.
- **Tryb Click-through:** Kliknięcia myszy przechodzą prosto do gry.
- **Globalny skrót klawiszowy:** Ustaw dowolną kombinację (domyślnie `Alt + B`), aby przełączać HUD w trakcie gry bez Alt+Tab.

### Inteligentna telemetria i alerty
- **Wykres z 24 godzin:** Każda karta urządzenia pokazuje lokalny wykres ładowania i rozładowywania.
- **Czas pracy i uśpienie:** Szacuje pozostały czas działania lub ładowania oraz wykrywa tryb uśpienia.
- **Alerty niskiego, krytycznego i 100% poziomu:** Progi globalne lub indywidualne, wyciszenie, delikatny dźwięk i powiadomienia Windows.

### 22 wbudowane języki
- Automatycznie wykrywa język systemu Windows przy pierwszym uruchomieniu (z domyślnym angielskim dla nieobsługiwanych).
- Wczytuje natywne czcionki Windows na żądanie, zapewniając idealne wyświetlanie każdego alfabetu.

---

## Obsługiwany sprzęt

BatteryDock komunikuje się ze sprzętem bezpośrednio przez HID, WinRT, macOS IOKit i Bluetooth, bez ciężkiego oprogramowania producentów w tle.

| Kategoria | Protokół / Metoda | Obsługiwane przykłady |
| :--- | :--- | :--- |
| **Apple & macOS Bluetooth** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad oraz urządzenia audio i wejściowe Bluetooth w macOS |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT i macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## Pobieranie i instalacja

Pobierz najnowszą wersję ze **[strony Releases](https://github.com/jorjanion/BatteryDock/releases/latest)**:

### Windows (10 / 11)
1. Pobierz **`BatteryDock-Setup-v1.2.0.exe`** (instalator) lub **`BatteryDock-Windows-Portable.zip`** (wersja przenośna bez instalacji).
2. Uruchom aplikację i opcjonalnie włącz autostart z Windows w Ustawieniach.
3. Pastylka pojawi się obok zegara na pasku zadań, a wbudowany mechanizm aktualizacji z GitHuba zadba o najnowsze wersje (można wyłączyć w Ustawieniach).

### macOS (Apple Silicon i Intel)
1. Pobierz **`BatteryDock-macOS.dmg`** (uniwersalna binarka dla Maców z Apple Silicon i Intel).
2. Otwórz obraz DMG i przeciągnij **BatteryDock** do folderu **Aplikacje** (**Applications**).
3. Uruchom BatteryDock. Zobaczysz ikonę baterii i procenty na żywo na górnym pasku menu, a w Ustawieniach możesz opcjonalnie włączyć **Uruchamiaj BatteryDock z systemem macOS**.

### Uwagi dotyczące bezpieczeństwa (SmartScreen i macOS Gatekeeper)
Ponieważ BatteryDock jest darmowym projektem open source bez płatnego certyfikatu podpisywania kodu:
- **Windows SmartScreen** może wyświetlić komunikat *"System Windows ochronił ten komputer"* przy pierwszym uruchomieniu. Kliknij **Więcej informacji**, a następnie **Uruchom mimo to**.
- **macOS Gatekeeper** może poinformować, że nie można zweryfikować aplikacji. Kliknij **BatteryDock.app** prawym przyciskiem myszy i wybierz **Otwórz**, lub przejdź do **Ustawienia systemowe > Prywatność i ochrona > Otwórz mimo to** (ewentualnie uruchom `xattr -cr /Applications/BatteryDock.app`).

Każda binarka wydania jest kompilowana publicznie ze źródeł na runnerach GitHub w [`.github/workflows/release.yml`](../../.github/workflows/release.yml), a kod możesz w każdej chwili przejrzeć lub zbudować samodzielnie.

---

## Konfiguracja

Ustawienia zapisywane są w zwykłym pliku TOML (wraz z `history.toml` dla wykresów baterii w tym samym folderze):
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

Wszystko można zmieniać na żywo w oknie Ustawień, a zmiany działają natychmiast bez ponownego uruchamiania.

---

## Budowanie ze źródeł

Wymagania: Windows 10/11 (zestaw narzędzi MSVC) lub macOS (Xcode Command Line Tools) oraz [Rust](https://rustup.rs/).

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
*(Aby zbudować uniwersalny pakiet `.app` i obraz `.dmg` na macOS, uruchom `./scripts/package_macos.sh` z zainstalowanymi celami `aarch64-apple-darwin` i `x86_64-apple-darwin`.)*

---

## Wkład, Issues i Pull Requesty

BatteryDock to projekt open source tworzony ze społecznością. Zgłoszenia błędów, tłumaczenia, prośby o sprzęt i PR są mile widziane.

- **Brakuje Twojego urządzenia?** Otwórz **[zgłoszenie urządzenia](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)**. Kliknij **Ustawienia > Personalizacja > Kopiuj diagnostykę sprzętu** i wklej zanonimizowany raport do zgłoszenia.
- **Błąd lub pomysł?** Otwórz **[Issue](https://github.com/jorjanion/BatteryDock/issues)** z wersją systemu operacyjnego (Windows lub macOS) i krokami do odtworzenia problemu.
- **Chcesz dodać kod?** Pull Requesty są mile widziane. Uruchom `cargo test --locked` i `cargo clippy --locked` przed wysłaniem.

---

## Licencja

Licencja MIT. Zobacz [LICENSE](../../LICENSE).
