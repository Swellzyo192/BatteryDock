<div align="center">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**모든 무선 주변기기 배터리를 Windows와 macOS용 깔끔한 네이티브 독 하나로. 무거운 제조사 앱은 필요 없습니다.**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[v1.0.0 다운로드](https://github.com/jorjanion/BatteryDock/releases/latest) · [버그 제보](https://github.com/jorjanion/BatteryDock/issues/new) · [장치 지원 요청](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [변경 기록](../../CHANGELOG.md)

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
<b>한국어</b> ·
<a href="README.zh-CN.md">简体中文</a> ·
<a href="README.zh-TW.md">繁體中文</a>
</sub>

</div>

---

서로 다른 브랜드의 무선 마우스와 헤드셋, 여기에 블루투스 컨트롤러나 헤드폰까지 함께 사용하면 배터리를 확인할 때마다 무거운 백그라운드 앱 세 개를 번갈아 보거나 시스템 설정 깊숙이 들어가야 합니다.

**BatteryDock**은 이 모든 번거로움을 가벼운 네이티브 Rust 앱 하나로 대체합니다. Windows 10/11에서는 작업 표시줄 위의 플로팅 캡슐로, macOS(Apple Silicon 및 Intel)에서는 네이티브 메뉴 막대 아이콘으로 깔끔하게 동작합니다. Electron 없음, 텔레메트리 없음, 계정 및 제조사 전용 소프트웨어 불필요.

---

## 미리보기

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>단일 장치</b>: 선명한 벡터 아이콘, 색상별 배터리 막대, 백분율을 작업 표시줄에 바로 표시.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>여러 장치 동시 표시</b>: 순서 변경, 별명 지정, 원하지 않는 장치 숨기기 지원.</sub>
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
        <sub><b>macOS 메뉴 막대</b>: 네이티브 배터리 아이콘과 실시간 백분율을 상단 막대에 바로 표시하며, Dock을 어지럽히지 않고 백그라운드에서 조용히 실행됩니다.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="BatteryDock macOS Menu Bar dropdown" /><br /><br />
        <sub><b>macOS 빠른 메뉴</b>: 메뉴 막대 아이콘을 클릭해 연결된 모든 주변기기를 확인하고 설정 화면이나 새로고침으로 바로 이동할 수 있습니다.</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>장치</b>: 예상 잔여 시간, 24시간 배터리 그래프, 별명 및 장치별 알림 설정.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>알림 및 오디오</b>: 배터리 부족, 위험, 100% 완충 알림과 사운드 테스트.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>사용자 지정</b>: Liquid Glass / 다크 / 라이트 / 시스템 테마, 게임 HUD, 전역 단축키, 22개 언어.</sub>
      </td>
    </tr>
  </table>
</div>

---

## 주요 기능

### 미니멀한 작업 표시줄 캡슐 (Windows 및 macOS 선택 지원)
- **4가지 테마:** **Liquid Glass** (초투명), **다크**, **라이트**, **시스템** (OS 테마 자동 연동).
- **군더더기 없는 조작:** 왼쪽 클릭으로 설정 열기, 오른쪽 클릭으로 빠른 메뉴, 드래그하여 어느 모니터에나 배치 가능.
- **스마트 작업 표시줄 동작:** 시작 메뉴나 검색을 열어도 작업 표시줄 위에 유지되며 전체 화면 영상과 게임에서는 자동으로 숨겨집니다.
- **유연한 배치:** 클릭 한 번으로 장치 순서 변경, 별명 설정, 개별 숨기기, 백분율 표시 전환.

### 네이티브 macOS 메뉴 막대 모드
- **메뉴 막대 기본 지원:** macOS에서는 기본적으로 상단 메뉴 막대에 자리 잡아 최대 3대 기기의 배터리 아이콘과 실시간 백분율을 나란히 표시하며, 드롭다운 메뉴에서 전체 장치 목록을 볼 수 있습니다.
- **조용한 백그라운드 에이전트:** 대기 중에는 Dock 아이콘 없이 백그라운드에서 깔끔하게 실행됩니다. 설정을 열면 Dock에 BatteryDock 아이콘이 표시되고 창을 닫으면 다시 사라집니다.
- **선택형 플로팅 캡슐:** macOS에서도 화면 위에 뜨는 배터리 캡슐을 쓰고 싶다면 **설정 > 독 위치**에서 언제든 켤 수 있습니다.

### 선택형 게임 및 전체 화면 오버레이 (HUD)
- **기본값은 꺼짐**이므로 전체 화면 영상이나 YouTube 시청을 방해하지 않습니다.
- 켜면 테두리 없는 전체 화면 게임 중 화면 모서리에 배터리가 자동으로 표시됩니다.
- **원하는 위치에 배치:** 여백 조절이 가능한 4개 모서리 또는 실시간 미리보기 지원 자유 위치 X/Y (0%~100%).
- **클릭 통과(Click-through):** 마우스 클릭이 HUD를 통과해 게임으로 바로 전달됩니다.
- **전역 단축키:** 원하는 키 조합(기본 `Alt + B`)으로 Alt+Tab 없이 게임 중 바로 켜고 끌 수 있습니다.

### 스마트 텔레메트리 및 알림
- **24시간 배터리 기록:** 각 장치 카드에 충전 및 방전 추이 그래프가 표시됩니다.
- **잔여 시간 및 절전 감지:** 남은 사용 시간 또는 완충 시간을 추정하고 절전 모드를 감지합니다.
- **부족, 위험 및 100% 완충 알림:** 전체 또는 장치별 임계값, 개별 음소거, 부드러운 알림음, Windows 데스크톱 알림 지원.

### 22개 언어 기본 내장
- 처음 실행 시 Windows 언어를 자동 감지해 적용합니다(미지원 언어는 영어 기본값).
- Windows 기본 시스템 글꼴을 필요 시 불러와 모든 문자를 선명하게 표시합니다.

---

## 지원 하드웨어

BatteryDock은 제조사 프로그램 없이 HID, WinRT, macOS IOKit, Bluetooth로 하드웨어를 직접 읽습니다.

| 분류 | 프로토콜 / 방식 | 지원 예시 |
| :--- | :--- | :--- |
| **Apple & macOS Bluetooth** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad, 및 macOS의 Bluetooth 오디오 또는 입력 장치 |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT, & macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## 다운로드 및 설치

**[Releases 페이지](https://github.com/jorjanion/BatteryDock/releases/latest)**에서 최신 버전을 받으세요:

### Windows (10 / 11)
1. **`BatteryDock-Setup-v1.2.0.exe`** (설치 파일) 또는 **`BatteryDock-Windows-Portable.zip`** (무설치 포터블)을 다운로드합니다.
2. 실행 후 필요하면 설정에서 **Windows 시작 시 자동 실행**을 켭니다.
3. 시계 옆 작업 표시줄에 표시되며 내장 GitHub 자동 업데이트로 최신 버전을 유지합니다(설정에서 끌 수 있음).

### macOS (Apple Silicon & Intel)
1. **`BatteryDock-macOS.dmg`** (Apple Silicon 및 Intel Mac 모두 지원하는 유니버설 바이너리)를 다운로드합니다.
2. DMG를 열고 **BatteryDock**을 **응용 프로그램(Applications)** 폴더로 끌어다 놓습니다.
3. BatteryDock을 실행하면 상단 메뉴 막대에 배터리 아이콘과 실시간 백분율이 표시되며, 필요하면 설정에서 **macOS 시작 시 BatteryDock 자동 실행**을 켤 수 있습니다.

### 보안 안내 (SmartScreen 및 macOS Gatekeeper)
유료 코드 서명 인증서가 없는 무료 오픈소스 앱이므로 첫 실행 시 보안 경고가 뜰 수 있습니다:
- **Windows SmartScreen:** *"Windows의 PC 보호"* 창이 나타나면 **추가 정보**를 누른 뒤 **실행**을 클릭하세요.
- **macOS Gatekeeper:** 앱을 확인할 수 없다는 메시지가 나오면 **BatteryDock.app**을 오른쪽 클릭해 **열기**를 선택하거나 **시스템 설정 > 개인정보 보호 및 보안 > 확인 없이 열기**를 클릭하세요(또는 터미널에서 `xattr -cr /Applications/BatteryDock.app` 실행).

모든 릴리스 바이너리는 [`.github/workflows/release.yml`](../../.github/workflows/release.yml)의 GitHub 호스트 러너에서 소스 코드로부터 공개 빌드되며, 언제든지 코드를 확인하거나 직접 빌드할 수 있습니다.

---

## 설정 파일

설정은 일반 TOML 파일에 저장되며(같은 폴더의 `history.toml`에 배터리 추이 저장) 재시작 없이 즉시 반영됩니다:
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

---

## 소스에서 빌드

요구 사항: Windows 10/11 (MSVC 툴체인) 또는 macOS (Xcode Command Line Tools), 그리고 [Rust](https://rustup.rs/).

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
*(macOS에서 유니버설 `.app` 번들과 `.dmg`를 빌드하려면 `aarch64-apple-darwin` 및 `x86_64-apple-darwin` 타깃을 모두 설치한 뒤 `./scripts/package_macos.sh`를 실행하세요.)*

---

## 기여, Issue 및 Pull Request

BatteryDock은 커뮤니티와 함께 만드는 오픈소스 프로젝트입니다. 버그 제보, 번역, 장치 지원 요청, PR을 언제든 환영합니다.

- **장치가 보이지 않나요?** **[장치 지원 요청](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)**을 열어주세요. **설정 > 사용자 지정 > 하드웨어 진단 복사**를 눌러 익명 리포트를 바로 붙여넣을 수 있습니다.
- **버그나 아이디어가 있나요?** 사용 중인 OS 버전(Windows 또는 macOS) 및 재현 방법과 함께 **[Issue](https://github.com/jorjanion/BatteryDock/issues)**를 열어주세요.
- **코드로 기여하고 싶나요?** Pull Request를 환영합니다. 보내기 전에 `cargo test --locked`와 `cargo clippy --locked`를 실행해 주세요.

---

## 라이선스

MIT 라이선스. 자세한 내용은 [LICENSE](../../LICENSE)를 참고하세요.
