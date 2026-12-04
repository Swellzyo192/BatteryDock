<div align="center">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**Todas las baterías de tus periféricos inalámbricos en una app nativa y limpia para Windows y macOS. Sin bloatware.**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[Descargar v1.2.0](https://github.com/jorjanion/BatteryDock/releases/latest) · [Reportar un error](https://github.com/jorjanion/BatteryDock/issues/new) · [Pedir soporte de dispositivo](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [Cambios](../../CHANGELOG.md)

<br />

<sub>
<a href="../../README.md">English</a> ·
<b>Español</b> ·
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
<a href="README.zh-CN.md">简体中文</a> ·
<a href="README.zh-TW.md">繁體中文</a>
</sub>

</div>

---

Si usas un ratón inalámbrico de una marca, unos auriculares de otra y encima un mando o cascos Bluetooth, comprobar cuánta batería queda suele implicar tener tres programas pesados en segundo plano o bucear en los ajustes del sistema.

**BatteryDock** sustituye todo eso por una aplicación nativa y ligera en Rust: una pastilla flotante en tu barra de tareas de Windows 10/11 y un icono nativo en la barra de menús de macOS (Apple Silicon e Intel). Sin Electron, sin telemetría, sin cuentas y sin suites de fabricantes.

---

## Vista previa

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>Un periférico</b>: Icono vectorial nítido, barra de batería con colores y porcentaje directo en la barra de tareas.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>Varios periféricos a la vez</b>: Reordena tus dispositivos, cámbiales el nombre u oculta los que no quieras ver.</sub>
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
        <sub><b>Barra de menús de macOS</b>: Icono nativo de batería y porcentajes en tiempo real en la barra superior, funcionando en segundo plano con total discreción sin llenar el Dock.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="BatteryDock macOS Menu Bar dropdown" /><br /><br />
        <sub><b>Menú rápido en macOS</b>: Haz clic en el icono de la barra de menús para ver todos tus periféricos conectados y abrir Ajustes o actualizar al instante.</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>Periféricos</b>: Autonomía estimada en vivo, gráfica de historial de 24h, apodos y alertas individuales.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>Alertas y Audio</b>: Avisos de batería baja, crítica y carga completa al 100% con prueba de sonido.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>Personalización</b>: Temas Liquid Glass / Oscuro / Claro / Sistema, HUD para juegos, atajos y 22 idiomas.</sub>
      </td>
    </tr>
  </table>
</div>

---

## Qué hace

### Pastilla minimalista en la barra de tareas (Windows y opcional en macOS)
- **4 temas visuales:** Elige entre **Liquid Glass** (ultratransparente), **Oscura** (acrílico oscuro), **Clara** (acrílico claro) o **Sistema** (sigue automáticamente el tema de tu sistema operativo).
- **Sin estorbos:** Haz clic izquierdo en cualquier parte de la pastilla para abrir Ajustes, clic derecho para el menú rápido o arrástrala a cualquier monitor.
- **Comportamiento inteligente:** Se mantiene siempre por encima de la barra de tareas de Windows incluso al abrir Inicio, Búsqueda o Widgets, y se oculta sola en vídeos y juegos a pantalla completa.
- **Diseño a tu medida:** Reordena tus periféricos con un clic, ponles apodos, oculta dispositivos concretos o muestra/oculta el porcentaje numérico.

### Modo nativo en la barra de menús de macOS
- **La barra de menús primero:** En macOS, BatteryDock vive por defecto en la barra de menús superior con un icono de batería y porcentajes en tiempo real para hasta 3 dispositivos seguidos, además de la lista completa en el menú desplegable.
- **Agente silencioso en segundo plano:** Funciona discretamente sin ocupar espacio en el Dock mientras está en reposo. Al abrir Ajustes, aparece en el Dock con el icono de BatteryDock y vuelve a ocultarse al cerrar la ventana.
- **Pastilla flotante opcional:** ¿Prefieres usar también la pastilla flotante en macOS? Puedes activarla en cualquier momento desde **Ajustes > Ubicación del dock**.

### Overlay opcional para juegos y pantalla completa (HUD)
- **Desactivado por defecto** para que tus películas y YouTube a pantalla completa queden totalmente limpios.
- Al activarlo, BatteryDock salta automáticamente a una esquina durante juegos a pantalla completa sin bordes para que nunca te quedes sin batería en mitad de una partida.
- **Colócalo donde quieras:** Elige entre 4 esquinas rápidas con margen configurable o usa Posición libre con sliders X/Y (0% a 100%) y vista previa en vivo.
- **Modo Click-through:** Los clics del ratón atraviesan el HUD y van directos al juego.
- **Atajo de teclado global configurable:** Asigna cualquier combinación (por defecto `Alt + B`, o cualquier `Ctrl/Alt/Shift + tecla` / `F1` a `F12`) para mostrar u ocultar el overlay sin hacer Alt+Tab.

### Telemetría inteligente y alertas
- **Historial de batería de 24 horas:** Cada tarjeta incluye una mini gráfica local con la evolución de carga y descarga.
- **Autonomía y modo reposo:** Estima el tiempo restante de uso o de carga completa y detecta cuándo un periférico entra en reposo.
- **Alertas de batería baja, crítica y 100% cargada:** Configura umbrales globales o por dispositivo, silencia dispositivos concretos y recibe un sonido suave y notificaciones nativas de escritorio incluso con la pastilla oculta.

### 22 idiomas integrados
- Detecta automáticamente el idioma del sistema al iniciar y lo aplica si está soportado (con inglés por defecto en caso contrario).
- Carga fuentes nativas del sistema bajo demanda para mostrar con nitidez alfabetos latino, cirílico, árabe, hindi, japonés, coreano y chino sin descargas adicionales.

---

## Hardware compatible

BatteryDock se comunica directamente con tu hardware por HID, WinRT, macOS IOKit y Bluetooth para que no necesites software pesado del fabricante en segundo plano.

| Categoría | Protocolo / Método | Ejemplos compatibles |
| :--- | :--- | :--- |
| **Apple y Bluetooth de macOS** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad y dispositivos de audio o entrada Bluetooth en macOS |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT y macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## Descarga e instalación

Descarga la última versión desde la **[página de Releases](https://github.com/jorjanion/BatteryDock/releases/latest)**:

### Windows (10 / 11)
1. Descarga **`BatteryDock-Setup-v1.2.0.exe`** (instalador para Windows) o **`BatteryDock-Windows-Portable.zip`** si prefieres una versión portable sin instalación.
2. Ejecútalo y, si quieres, activa **Iniciar BatteryDock con Windows** en Ajustes.
3. BatteryDock aparecerá en tu barra de tareas junto al reloj. Incluye actualizaciones automáticas desde GitHub (puedes desactivarlas en Ajustes).

### macOS (Apple Silicon e Intel)
1. Descarga **`BatteryDock-macOS.dmg`** (binario universal compatible con Mac Apple Silicon e Intel).
2. Abre el archivo DMG y arrastra **BatteryDock** a tu carpeta **Aplicaciones**.
3. Abre BatteryDock. Verás el icono de batería y los porcentajes en tiempo real en la barra de menús superior y, si quieres, puedes activar **Iniciar BatteryDock al iniciar macOS** en Ajustes.

### Notas de seguridad (SmartScreen y Gatekeeper de macOS)
Al ser un proyecto gratuito y open source sin certificado de firma de pago:
- **Windows SmartScreen** puede mostrar *"Windows protegió su PC"* la primera vez. Haz clic en **Más información** y luego en **Ejecutar de todas formas**.
- **Gatekeeper de macOS** puede avisar de que no se puede verificar la aplicación. Haz clic derecho sobre **BatteryDock.app** y elige **Abrir**, o ve a **Ajustes del Sistema > Privacidad y seguridad > Abrir igualmente** (también puedes ejecutar `xattr -cr /Applications/BatteryDock.app`).

Cada binario se compila públicamente desde el código fuente en los runners de GitHub en [`.github/workflows/release.yml`](../../.github/workflows/release.yml), y puedes auditar o compilar el código tú mismo en cualquier momento.

---

## Configuración

Los ajustes se guardan en un archivo TOML plano (junto con `history.toml` para el historial de batería en la misma carpeta):
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

Todo se puede ajustar en vivo desde la ventana de Ajustes y los cambios se aplican al instante sin reiniciar.

---

## Compilar desde el código fuente

Requisitos: Windows 10/11 (toolchain MSVC) o macOS (Xcode Command Line Tools), además de [Rust](https://rustup.rs/).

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
*(Para empaquetar el paquete `.app` universal y el `.dmg` en macOS, ejecuta `./scripts/package_macos.sh` con los targets `aarch64-apple-darwin` y `x86_64-apple-darwin` instalados.)*

---

## Contribuir, Issues y Pull Requests

BatteryDock es open source y crece gracias a la comunidad. Cualquier aporte, reporte de fallo, traducción o petición de hardware es más que bienvenido.

- **¿No aparece tu dispositivo?** Abre una **[petición de soporte de dispositivo](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)**. Para hacerlo facilísimo, entra en **Ajustes > Personalización > Copiar diagnóstico de hardware** y pega el informe anónimo en el issue (solo incluye VID/PID/UsagePage y nodos Bluetooth sin números de serie ni direcciones MAC).
- **¿Encontraste un fallo o tienes una idea?** Abre un **[Issue](https://github.com/jorjanion/BatteryDock/issues)** indicando tu versión del sistema operativo (Windows o macOS) y cómo reproducirlo.
- **¿Quieres añadir una marca, protocolo o función?** Las Pull Requests son bienvenidas. Haz fork del repositorio, ejecuta `cargo test --locked` y `cargo clippy --locked`, y abre tu PR.

---

## Licencia

Licencia MIT. Consulta [LICENSE](../../LICENSE) para más detalles.
