<div align="center">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**あらゆるワイヤレス周辺機器のバッテリー残量を Windows と macOS のネイティブドックに一つに集約。重いメーカー製ソフトは不要です。**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[v1.0.0 をダウンロード](https://github.com/jorjanion/BatteryDock/releases/latest) · [バグを報告](https://github.com/jorjanion/BatteryDock/issues/new) · [対応デバイスをリクエスト](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [変更履歴](../../CHANGELOG.md)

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
<b>日本語</b> ·
<a href="README.ko.md">한국어</a> ·
<a href="README.zh-CN.md">简体中文</a> ·
<a href="README.zh-TW.md">繁體中文</a>
</sub>

</div>

---

別々のメーカーのワイヤレスマウスやヘッドセット、さらに Bluetooth コントローラーやヘッドホンを使っていると、バッテリー残量を確認するだけでも複数の重い常駐ソフトを切り替えたり、システム設定の奥まで開いたりしがちです。

**BatteryDock** はそれらをすべて軽快なネイティブ Rust アプリ一つに置き換えます。Windows 10/11 のタスクバー上にはフローティングピルとして、macOS (Apple Silicon / Intel) ではネイティブのメニューバーアイコンとして静かに動作します。Electron 不使用、テレメトリなし、アカウントやメーカー製スイートも不要です。

---

## プレビュー

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>単一デバイス</b>: 鮮明なベクターアイコン、色分けされたバッテリーバー、残量(%)をタスクバーに表示。</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>複数デバイス同時表示</b>: 並び替え、ニックネーム設定、不要なデバイスの非表示に対応。</sub>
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
        <sub><b>macOS メニューバー</b>: ネイティブのバッテリーアイコンとリアルタイム残量を上部バーに表示。Dock を散らかさずバックグラウンドで静かに動作します。</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="BatteryDock macOS Menu Bar dropdown" /><br /><br />
        <sub><b>macOS クイックメニュー</b>: メニューバーアイコンをクリックすると接続中の全デバイスを確認でき、設定画面の起動や再読み込みもすぐに行えます。</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>デバイス</b>: 推定残り時間、24時間バッテリー推移グラフ、個別アラート設定。</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>通知と音声</b>: 残量低下・危機・100%満充電の通知とチャイム音テスト。</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>カスタマイズ</b>: Liquid Glass / ダーク / ライト / システムテーマ、ゲーム HUD、ホットキー、22言語。</sub>
      </td>
    </tr>
  </table>
</div>

---

## 主な機能

### ミニマルなタスクバーピル (Windows および macOS のオプション機能)
- **4種類のテーマ:** **Liquid Glass** (超透明)、**ダーク**、**ライト**、**システム** (OS テーマに自動追従)。
- **シンプルな操作:** 左クリックで設定を開き、右クリックでクイックメニュー、ドラッグで好きなモニターへ移動できます。
- **スマートな表示制御:** スタートメニューや検索を開いてもタスクバー前面を維持し、フルスクリーン動画やゲーム時は自動で隠れます。
- **自由なレイアウト:** ワンクリックでの並び替え、ニックネーム変更、個別非表示、パーセント表示のオン/オフが可能。

### ネイティブ macOS メニューバーモード
- **メニューバーを標準搭載:** macOS では初期状態で上部メニューバーに常駐し、最大3台のバッテリーアイコンとリアルタイム残量(%)を並べて表示します。ドロップダウンメニューからは全デバイスの一覧を確認できます。
- **静かなバックグラウンド動作:** 待機中は Dock アイコンを表示せずバックグラウンドで静かに動作します。設定ウィンドウを開くと Dock に BatteryDock アイコンが現れ、閉じると再び消えます。
- **フローティングピルも選択可能:** macOS でもフローティング型のバッテリーピルを使いたい場合は、**設定 > ドックの配置** からいつでも有効にできます。

### オプションのゲーム・フルスクリーンオーバーレイ (HUD)
- **初期設定ではオフ**のため、フルスクリーン動画や YouTube の邪魔をしません。
- オンにすると、ボーダーレスフルスクリーンゲーム中に画面の角へバッテリーを自動表示します。
- **自由な配置:** 余白調整できる4つの角、またはライブプレビュー付き自由配置 X/Y (0%〜100%) を選択可能。
- **クリックスルー:** マウスクリックが HUD を貫通してそのままゲームに入力されます。
- **グローバルホットキー:** 任意のショートカット (初期値 `Alt + B`) で Alt+Tab せずにゲーム中に表示を切り替えられます。

### スマートテレメトリと通知
- **24時間バッテリー推移:** 各デバイスカードに充放電の推移グラフを表示します。
- **残り時間とスリープ検知:** 残り稼働時間や満充電までの時間を推定し、スリープ状態も検知します。
- **低残量・危機・100%満充電アラート:** 全体またはデバイスごとのしきい値、個別ミュート、チャイム音、Windows 通知に対応。

### 22言語を標準搭載
- 初回起動時に Windows の表示言語を自動検出し、対応言語へ切り替えます (未対応の場合は英語)。
- Windows 標準フォントを必要に応じて読み込み、日本語・中国語・韓国語・アラビア語・ヒンディー語などを鮮明に表示します。

---

## 対応ハードウェア

BatteryDock は HID、WinRT、macOS IOKit、Bluetooth 経由でハードウェアから直接読み取るため、メーカー製ソフトを常駐させる必要がありません。

| カテゴリ | プロトコル / 方式 | 対応例 |
| :--- | :--- | :--- |
| **Apple & macOS Bluetooth** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad, および macOS 上の Bluetooth オーディオ・入力デバイス |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT, & macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## ダウンロードとインストール

**[Releases ページ](https://github.com/jorjanion/BatteryDock/releases/latest)** から最新版を取得してください:

### Windows (10 / 11)
1. **`BatteryDock-Setup-v1.2.0.exe`** (インストーラー) または **`BatteryDock-Windows-Portable.zip`** (インストール不要のポータブル版) をダウンロードします。
2. 起動後、必要に応じて設定で **Windows 起動時に BatteryDock を自動起動** を有効にします。
3. タスクバーの時計の隣に表示されます。内蔵の GitHub 自動アップデートにより常に最新の状態に保てます (設定でオフにできます)。

### macOS (Apple Silicon & Intel)
1. **`BatteryDock-macOS.dmg`** (Apple Silicon と Intel Mac 両対応のユニバーサルバイナリ) をダウンロードします。
2. DMG を開き、**BatteryDock** を **アプリケーション** フォルダにドラッグします。
3. BatteryDock を起動すると、上部メニューバーにバッテリーアイコンとリアルタイム残量が表示されます。必要に応じて設定で **macOS起動時にBatteryDockを自動起動** を有効にできます。

### セキュリティに関する注意 (SmartScreen & macOS Gatekeeper)
BatteryDock は有料のコード署名証明書を持たない無料オープンソースプロジェクトであるため、初回起動時に確認が表示されることがあります:
- **Windows SmartScreen:** *"Windows によって PC が保護されました"* と表示された場合は、**詳細情報** をクリックしてから **実行** を選んでください。
- **macOS Gatekeeper:** 開発元を確認できないと表示された場合は、**BatteryDock.app** を右クリックして **開く** を選択するか、**システム設定 > プライバシーとセキュリティ > このまま開く** をクリックしてください (あるいは `xattr -cr /Applications/BatteryDock.app` を実行します)。

すべてのリリースバイナリは [`.github/workflows/release.yml`](../../.github/workflows/release.yml) 上の GitHub ホストランナーでソースから公開ビルドされており、いつでもコードを確認したり自身でビルドしたりできます。

---

## 設定ファイル

設定はプレーンな TOML ファイルに保存され (同じフォルダの `history.toml` にバッテリー推移を記録)、変更は再起動なしで即座に反映されます:
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

---

## ソースからビルド

必要環境: Windows 10/11 (MSVC ツールチェーン) または macOS (Xcode Command Line Tools)、および [Rust](https://rustup.rs/)。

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
*(macOS でユニバーサル `.app` バンドルおよび `.dmg` をビルドするには、`aarch64-apple-darwin` と `x86_64-apple-darwin` の両ターゲットをインストールした状態で `./scripts/package_macos.sh` を実行してください。)*

---

## コントリビュート・Issue・PR

BatteryDock はコミュニティ主導のオープンソースプロジェクトです。バグ報告、翻訳、対応デバイス要望、Pull Request を歓迎します。

- **デバイスが表示されない場合:** **[対応デバイスリクエスト](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)** を作成してください。**設定 > カスタマイズ > ハードウェア診断情報をコピー** で匿名レポートをそのまま貼り付けられます。
- **バグやアイデアがある場合:** OS のバージョン (Windows または macOS) と再現手順を添えて **[Issue](https://github.com/jorjanion/BatteryDock/issues)** を作成してください。
- **コードで貢献したい場合:** Pull Request 大歓迎です。送信前に `cargo test --locked` と `cargo clippy --locked` を実行してください。

---

## ライセンス

MIT ライセンス。詳細は [LICENSE](../../LICENSE) をご覧ください。
