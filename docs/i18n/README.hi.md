<div align="center">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**आपके सभी वायरलेस डिवाइस की बैटरी जानकारी एक साफ, नेटिव Windows और macOS डॉक में। बिना भारी वेंडर सॉफ्टवेयर के।**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[v1.0.0 डाउनलोड करें](https://github.com/jorjanion/BatteryDock/releases/latest) · [बग रिपोर्ट करें](https://github.com/jorjanion/BatteryDock/issues/new) · [डिवाइस सपोर्ट मांगें](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [चेंजलॉग](../../CHANGELOG.md)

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
<b>हिन्दी</b> ·
<a href="README.id.md">Bahasa Indonesia</a> ·
<a href="README.vi.md">Tiếng Việt</a> ·
<a href="README.ja.md">日本語</a> ·
<a href="README.ko.md">한국어</a> ·
<a href="README.zh-CN.md">简体中文</a> ·
<a href="README.zh-TW.md">繁體中文</a>
</sub>

</div>

---

यदि आप अलग-अलग ब्रांड के वायरलेस माउस, हेडसेट और ब्लूटूथ कंट्रोलर या हेडफोन इस्तेमाल करते हैं, तो बैटरी का स्तर देखने के लिए अक्सर कई भारी बैकग्राउंड ऐप चलाने पड़ते हैं या सिस्टम सेटिंग्स में जाकर देखना पड़ता है।

**BatteryDock** उन सभी को एक हल्के नेटिव Rust ऐप से बदल देता है: Windows 10/11 टास्कबार पर एक फ्लोटिंग पिल, और macOS (Apple Silicon और Intel) पर एक नेटिव मेन्यू बार आइकन। न Electron, न टेलीमेट्री, न कोई अकाउंट और न ही निर्माता कंपनी के किसी सॉफ्टवेयर की जरूरत।

---

## प्रीव्यू

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>एक डिवाइस</b>: साफ वेक्टर आइकन, रंगीन बैटरी बार और प्रतिशत सीधे टास्कबार पर।</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>एक साथ कई डिवाइस</b>: डिवाइस का क्रम बदलें, नाम बदलें या अनावश्यक डिवाइस छिपाएं।</sub>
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
        <sub><b>macOS मेन्यू बार</b>: टॉप बार में सीधे नेटिव बैटरी आइकन और लाइव प्रतिशत, बिना Dock को भरे चुपचाप बैकग्राउंड में चलता है।</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="BatteryDock macOS Menu Bar dropdown" /><br /><br />
        <sub><b>macOS क्विक मेन्यू</b>: सभी कनेक्टेड डिवाइस देखने और सीधे सेटिंग्स खोलने या रिफ्रेश करने के लिए मेन्यू बार आइकन पर क्लिक करें।</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>डिवाइस</b>: अनुमानित बैटरी समय, 24 घंटे का ग्राफ, कस्टम नाम और प्रति-डिवाइस अलर्ट।</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>अलर्ट और ऑडियो</b>: कम, गंभीर और 100% फुल चार्ज सूचनाएं और ध्वनि परीक्षण।</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>कस्टमाइज़ेशन</b>: Liquid Glass / डार्क / लाइट / सिस्टम थीम, गेमिंग HUD, शॉर्टकट और 22 भाषाएं।</sub>
      </td>
    </tr>
  </table>
</div>

---

## विशेषताएं

### मिनिमलिस्ट टास्कबार पिल (Windows और macOS पर वैकल्पिक)
- **4 थीम:** **Liquid Glass** (पारदर्शी), **डार्क**, **लाइट**, या **सिस्टम** (आपके OS की थीम अपने आप अपनाता है)।
- **सरल नियंत्रण:** लेफ्ट क्लिक से सेटिंग्स खुलती हैं, राइट क्लिक से क्विक मेनू, या इसे किसी भी मॉनिटर पर खींचें।
- **स्मार्ट व्यवहार:** Start या Search खोलने पर भी दिखाई देता है और फुलस्क्रीन वीडियो व गेम्स में अपने आप छिप जाता है।
- **कस्टम लेआउट:** एक क्लिक में डिवाइस क्रम बदलें, उपनाम दें, डिवाइस छिपाएं या प्रतिशत टेक्स्ट टॉगल करें।

### नेटिव macOS मेन्यू बार मोड
- **मेन्यू बार सबसे पहले:** macOS पर BatteryDock डिफ़ॉल्ट रूप से ऊपरी मेन्यू बार में रहता है, जहां एक बैटरी आइकन और एक साथ अधिकतम 3 डिवाइस का लाइव प्रतिशत दिखता है, साथ ही ड्रॉपडाउन मेन्यू में सभी डिवाइस की पूरी सूची मिलती है।
- **शांत बैकग्राउंड एजेंट:** निष्क्रिय रहने पर बिना किसी Dock आइकन के बैकग्राउंड में साफ-सुथरे ढंग से चलता है। जब आप सेटिंग्स खोलते हैं, तो यह Dock में BatteryDock आइकन के साथ दिखता है और बंद करने पर फिर से गायब हो जाता है।
- **वैकल्पिक फ्लोटिंग पिल:** क्या आप macOS पर भी फ्लोटिंग बैटरी पिल इस्तेमाल करना चाहते हैं? आप इसे कभी भी **सेटिंग्स > डॉक प्लेसमेंट (Dock Placement)** में जाकर चालू कर सकते हैं।

### वैकल्पिक गेमिंग और फुलस्क्रीन ओवरले (HUD)
- **डिफ़ॉल्ट रूप से बंद** ताकि फुलस्क्रीन वीडियो और YouTube बिना रुकावट चलें।
- चालू करने पर बॉर्डरलेस फुलस्क्रीन गेम्स के दौरान स्क्रीन के कोने में बैटरी दिखती है।
- **कहीं भी रखें:** एडजस्टेबल मार्जिन वाले 4 कोने या लाइव प्रीव्यू के साथ X/Y (0% से 100%) कस्टम स्थिति।
- **Click-through मोड:** माउस क्लिक सीधे गेम में जाते हैं।
- **ग्लोबल शॉर्टकट:** Alt+Tab किए बिना ओवरले दिखाने/छिपाने के लिए कोई भी कुंजी सेट करें (डिफ़ॉल्ट `Alt + B`)।

### स्मार्ट टेलीमेट्री और अलर्ट
- **24 घंटे का बैटरी ट्रेंड:** हर डिवाइस कार्ड पर चार्ज और डिस्चार्ज का हल्का लोकल ग्राफ दिखता है।
- **बैकअप समय और स्लीप मोड:** शेष समय या फुल चार्ज समय का अनुमान लगाता है और स्लीप डिवाइस पहचानता है।
- **कम, गंभीर और 100% चार्ज अलर्ट:** ग्लोबल या प्रति-डिवाइस सीमा, म्यूट विकल्प, हल्की ध्वनि और Windows नोटिफिकेशन।

### 22 भाषाएं बिल्ट-इन
- पहली बार चलने पर Windows भाषा अपने आप पहचानता है (असमर्थित होने पर English)।
- सभी लिपियों को स्पष्ट दिखाने के लिए जरूरत पर Windows के नेटिव फॉन्ट लोड करता है।

---

## समर्थित हार्डवेयर

BatteryDock बिना वेंडर सॉफ्टवेयर के HID, WinRT, macOS IOKit और Bluetooth से सीधे हार्डवेयर पढ़ता है।

| श्रेणी | प्रोटोकॉल / तरीका | समर्थित उदाहरण |
| :--- | :--- | :--- |
| **Apple और macOS Bluetooth** | Apple IOKit (`ioreg` / HID) | AirPods, AirPods Pro / Max, Magic Mouse, Magic Keyboard, Magic Trackpad, और macOS पर Bluetooth ऑडियो या इनपुट डिवाइस |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`), BLE GATT, और macOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## डाउनलोड और इंस्टॉलेशन

**[Releases पेज](https://github.com/jorjanion/BatteryDock/releases/latest)** से नवीनतम संस्करण प्राप्त करें:

### Windows (10 / 11)
1. **`BatteryDock-Setup-v1.2.0.exe`** (Windows इंस्टॉलर) डाउनलोड करें, या यदि आप बिना इंस्टॉलेशन वाला पोर्टेबल वर्जन चाहते हैं तो **`BatteryDock-Windows-Portable.zip`** डाउनलोड करें।
2. इसे चलाएं और चाहें तो सेटिंग्स में **Windows शुरू होने पर BatteryDock चलाएं** विकल्प चालू करें।
3. यह घड़ी के पास टास्कबार पर दिखाई देगा। बिल्ट-इन GitHub ऑटो-अपडेट आपको अपने आप अप-टू-डेट रखते हैं (सेटिंग्स में इसे बंद किया जा सकता है)।

### macOS (Apple Silicon और Intel)
1. **`BatteryDock-macOS.dmg`** (Apple Silicon और Intel दोनों Mac के लिए यूनिवर्सल बाइनरी) डाउनलोड करें।
2. DMG खोलें और **BatteryDock** को अपने **Applications** फोल्डर में ड्रैग करें।
3. BatteryDock लॉन्च करें। आपको ऊपरी मेन्यू बार में बैटरी आइकन और लाइव प्रतिशत दिखेंगे, और आप चाहें तो सेटिंग्स में **macOS शुरू होने पर BatteryDock चलाएं** विकल्प चालू कर सकते हैं।

### सुरक्षा नोट्स (SmartScreen और macOS Gatekeeper)
क्योंकि BatteryDock बिना पेड कोड-साइनिंग सर्टिफिकेट वाला एक मुफ्त ओपन-सोर्स प्रोजेक्ट है:
- **Windows SmartScreen** पहली बार चलाने पर *"Windows protected your PC"* दिखा सकता है। **More info** पर क्लिक करें और फिर **Run anyway** चुनें।
- **macOS Gatekeeper** कह सकता है कि ऐप को सत्यापित नहीं किया जा सकता। **BatteryDock.app** पर राइट-क्लिक करें और **Open** चुनें, या **System Settings > Privacy & Security > Open Anyway** पर जाएं (या टर्मिनल में `xattr -cr /Applications/BatteryDock.app` चलाएं)।

हर रिलीज बाइनरी [`.github/workflows/release.yml`](../../.github/workflows/release.yml) में GitHub रनर्स पर सोर्स कोड से सार्वजनिक रूप से बनाई जाती है, और आप कभी भी खुद कोड की जांच या बिल्ड कर सकते हैं।

---

## कॉन्फ़िगरेशन

सेटिंग्स एक सामान्य TOML फाइल में सेव होती हैं (उसी फोल्डर में बैटरी इतिहास के लिए `history.toml` के साथ):
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

सेटिंग्स विंडो से सब कुछ लाइव बदला जा सकता है, और बदलाव बिना रीस्टार्ट किए तुरंत लागू होते हैं।

---

## सोर्स से बिल्ड करें

आवश्यकताएं: Windows 10/11 (MSVC टूलचेन) या macOS (Xcode Command Line Tools), और [Rust](https://rustup.rs/)।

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
*(macOS पर यूनिवर्सल `.app` बंडल और `.dmg` बनाने के लिए, `aarch64-apple-darwin` और `x86_64-apple-darwin` दोनों टारगेट इंस्टॉल करके `./scripts/package_macos.sh` चलाएं।)*

---

## योगदान, Issues और Pull Requests

BatteryDock ओपन सोर्स है। बग रिपोर्ट, अनुवाद, नए डिवाइस अनुरोध और PR का हमेशा स्वागत है।

- **डिवाइस नहीं दिख रहा?** **[डिवाइस सपोर्ट अनुरोध](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)** खोलें। **सेटिंग्स > कस्टमाइज़ेशन > हार्डवेयर डायग्नोस्टिक्स कॉपी करें** पर क्लिक करें और रिपोर्ट पेस्ट करें।
- **कोई बग या सुझाव?** अपने OS संस्करण (Windows या macOS) और समस्या दोहराने के चरणों के साथ **[Issue](https://github.com/jorjanion/BatteryDock/issues)** खोलें।
- **कोड जोड़ना चाहते हैं?** Pull Requests का स्वागत है। PR से पहले `cargo test --locked` और `cargo clippy --locked` चलाएं।

---

## लाइसेंस

MIT लाइसेंस। विवरण के लिए [LICENSE](../../LICENSE) देखें।
