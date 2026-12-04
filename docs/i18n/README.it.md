<div align="center">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**Tutte le batterie delle tue periferiche wireless in un'app nativa ed essenziale per Windows e macOS. Zero software pesanti dei produttori.**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[Scarica v1.2.0](https://github.com/jorjanion/BatteryDock/releases/latest) · [Segnala un bug](https://github.com/jorjanion/BatteryDock/issues/new) · [Richiedi supporto dispositivo](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [Changelog](../../CHANGELOG.md)

<br />

<sub>
<a href="../../README.md">English</a> ·
<a href="README.es.md">Español</a> ·
<a href="README.fr.md">Français</a> ·
<a href="README.de.md">Deutsch</a> ·
<a href="README.pt-BR.md">Português</a> ·
<b>Italiano</b> ·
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
<a href="README.zh-CN.md">简体中文</a> ·
<a href="README.zh-TW.md">繁體中文</a>
</sub>

</div>

---

Se usi un mouse wireless di un marchio, delle cuffie di un altro e in più un controller o auricolari Bluetooth, controllare la carica della batteria spesso significa tenere aperti tre programmi pesanti in background o scavare nelle impostazioni di sistema.

**BatteryDock** sostituisce tutto con una leggera app nativa in Rust: una barra fluttuante sulla barra delle applicazioni di Windows 10/11 e un'icona nativa nella barra dei menu su macOS (Apple Silicon e Intel). Niente Electron, niente telemetria, niente account e nessuna suite dei produttori.

---

## Anteprima

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>Singola periferica</b>: Icona vettoriale nitida, barra colorata e percentuale nella barra delle applicazioni.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>Più periferiche</b>: Riordina i dispositivi, rinominali o nascondi quelli che non ti servono.</sub>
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
        <sub><b>Barra dei menu macOS</b>: Icona nativa della batteria e percentuali in tempo reale nella barra superiore, discreta in background senza ingombrare il Dock.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="BatteryDock macOS Menu Bar dropdown" /><br /><br />
        <sub><b>Menu rapido macOS</b>: Fai clic sull'icona nella barra dei menu per vedere tutte le periferiche collegate, aprire le Impostazioni o aggiornare.</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>Periferiche</b>: Autonomia stimata, grafico 24h, nomi personalizzati e avvisi per dispositivo.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>Avvisi e Audio</b>: Notifiche per batteria scarica, critica e carica al 100% con prova audio.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>Personalizzazione</b>: Temi Liquid Glass / Scuro / Chiaro / Sistema, HUD giochi, scorciatoia e 22 lingue.</sub>
      </td>
    </tr>
  </table>
</div>

---

## Funzionalità

### Barra minimalista nella taskbar (Windows e opzionale su macOS)
- **4 temi visivi:** Scegli tra **Liquid Glass** (ultratrasparente), **Scuro**, **Chiaro** o **Sistema** (segue automaticamente il tema del sistema operativo).
- **Nessun ingombro:** Clic sinistro per aprire le Impostazioni, clic destro per il menu rapido, oppure trascinala su qualsiasi monitor.
- **Comportamento intelligente:** Resta sopra la barra delle applicazioni di Windows anche con Start o Ricerca aperti e si nasconde nei video e giochi a schermo intero.
- **Layout su misura:** Riordina i dispositivi con un clic, assegna soprannomi, nascondi periferiche o attiva/disattiva la percentuale.

### Modalità nativa nella barra dei menu di macOS
- **Prima la barra dei menu:** Su macOS, BatteryDock vive di default nella barra dei menu superiore con un'icona batteria e la percentuale dal vivo fino a 3 dispositivi affiancati, oltre all'elenco completo nel menu a discesa.
- **Agente silenzioso in background:** Gira in modo discreto in background senza icona nel Dock quando è inattivo. Quando apri le Impostazioni compare nel Dock con l'icona di BatteryDock e scompare alla chiusura.
- **Barra fluttuante opzionale:** Preferisci usare la barra fluttuante anche su macOS? Puoi attivarla in qualsiasi momento in **Impostazioni > Posizione del dock**.

### Overlay opzionale per giochi e schermo intero (HUD)
- **Disattivato di default** per non disturbare film o YouTube a schermo intero.
- Quando attivo, compare in un angolo dello schermo durante i giochi a schermo intero senza bordi.
- **Ovunque sullo schermo:** 4 angoli con margine regolabile oppure posizione libera X/Y (0% - 100%) con anteprima dal vivo.
- **Modalità Click-through:** I clic del mouse attraversano l'HUD direttamente nel gioco.
- **Scorciatoia globale configurabile:** Imposta qualsiasi combinazione (default `Alt + B`) per mostrare o nascondere l'overlay senza Alt+Tab.

### Telemetria intelligente e avvisi
- **Cronologia di 24 ore:** Ogni scheda mostra un grafico leggero con l'andamento di carica e scarica.
- **Autonomia e sospensione:** Stima il tempo residuo o alla carica completa e rileva lo stato di standby.
- **Avvisi scarica, critica e 100%:** Soglie globali o per dispositivo, silenziamento singolo, suono discreto e notifiche native del sistema.

### 22 lingue integrate
- Rileva automaticamente la lingua del sistema al primo avvio (con inglese come fallback).
- Utilizza i font nativi di sistema su richiesta per una resa nitida in ogni alfabeto senza download aggiuntivi.

---

## Hardware supportato

BatteryDock legge direttamente i dispositivi via HID, WinRT, macOS IOKit e Bluetooth senza suite dei produttori.

| Categoria | Protocollo / Metodo | Esempi supportati |
| :--- | :--- | :--- |
| **Apple e Bluetooth macOS** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad e dispositivi Bluetooth audio o di input su macOS |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT e macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## Download e installazione

Scarica l'ultima versione dalla **[pagina Releases](https://github.com/jorjanion/BatteryDock/releases/latest)**:

### Windows (10 / 11)
1. Scarica **`BatteryDock-Setup-v1.2.0.exe`** (installer Windows) oppure **`BatteryDock-Windows-Portable.zip`** (versione portatile senza installazione).
2. Avvialo e abilita eventualmente **Avvia BatteryDock con Windows** nelle impostazioni.
3. Apparirà nella barra delle applicazioni accanto all'orologio con aggiornamenti automatici da GitHub (disattivabili nelle impostazioni).

### macOS (Apple Silicon e Intel)
1. Scarica **`BatteryDock-macOS.dmg`** (binario universale per Mac Apple Silicon e Intel).
2. Apri il file DMG e trascina **BatteryDock** nella cartella **Applicazioni**.
3. Avvia BatteryDock. Vedrai l'icona della batteria e le percentuali dal vivo nella barra dei menu superiore, e puoi attivare **Avvia BatteryDock all'avvio di macOS** nelle impostazioni.

### Note di sicurezza (SmartScreen e Gatekeeper macOS)
Essendo un progetto open source gratuito senza certificato di firma a pagamento:
- **Windows SmartScreen** potrebbe mostrare *"Windows ha protetto il PC"* al primo avvio. Fai clic su **Ulteriori informazioni** e poi su **Esegui comunque**.
- **Gatekeeper di macOS** potrebbe segnalare che l'app non può essere verificata. Fai clic con il tasto destro su **BatteryDock.app** e scegli **Apri**, oppure vai su **Impostazioni di Sistema > Privacy e sicurezza > Apri comunque** (in alternativa esegui `xattr -cr /Applications/BatteryDock.app`).

Tutti i binari sono compilati pubblicamente dal codice sorgente sui runner GitHub in [`.github/workflows/release.yml`](../../.github/workflows/release.yml), e puoi ispezionare o compilare il codice in qualsiasi momento.

---

## Configurazione

Le impostazioni sono salvate in un semplice file TOML (insieme a `history.toml` per i trend della batteria nella stessa cartella):
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

Tutto è modificabile in tempo reale dalle Impostazioni, con applicazione immediata senza riavvio.

---

## Compilazione da sorgente

Requisiti: Windows 10/11 (toolchain MSVC) o macOS (Xcode Command Line Tools), più [Rust](https://rustup.rs/).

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
*(Per creare il bundle universale `.app` e il file `.dmg` su macOS, esegui `./scripts/package_macos.sh` con i target `aarch64-apple-darwin` e `x86_64-apple-darwin` installati.)*

---

## Contribuire, Issue e Pull Request

BatteryDock è open source e aperto alla community. Bug report, traduzioni, richieste di dispositivi e PR sono sempre benvenuti.

- **Dispositivo non rilevato?** Apri una **[richiesta di supporto](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)**. Usa **Impostazioni > Personalizzazione > Copia diagnostica hardware** e incolla il report anonimo nell'issue.
- **Bug o idea?** Apri una **[Issue](https://github.com/jorjanion/BatteryDock/issues)** indicando la versione del sistema operativo (Windows o macOS) e i passaggi per riprodurlo.
- **Vuoi aggiungere codice?** Le Pull Request sono benvenute. Esegui `cargo test --locked` e `cargo clippy --locked` prima di inviare.

---

## Licenza

Licenza MIT. Vedi [LICENSE](../../LICENSE).
