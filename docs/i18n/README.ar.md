<div align="center" dir="rtl">

<img src="../../assets/logo.png" alt="BatteryDock Logo" width="148" style="border-radius: 24px;" />

# BatteryDock

**مستويات بطارية جميع أجهزتك اللاسلكية في شريط واحد أنيق وأصلي لنظامي Windows وmacOS. بدون برامج الشركات الثقيلة.**

[![GitHub stars](https://img.shields.io/github/stars/jorjanion/BatteryDock?style=flat-square&logo=github)](https://github.com/jorjanion/BatteryDock/stargazers)
[![Latest Release](https://img.shields.io/github/v/release/jorjanion/BatteryDock?style=flat-square&color=22c55e)](https://github.com/jorjanion/BatteryDock/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/jorjanion/BatteryDock/total?style=flat-square&color=38bdf8)](https://github.com/jorjanion/BatteryDock/releases)
[![Build Status](https://img.shields.io/github/actions/workflow/status/jorjanion/BatteryDock/release.yml?branch=main&style=flat-square)](https://github.com/jorjanion/BatteryDock/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg?style=flat-square)](../../LICENSE)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20%7C%20macOS-0078D6?style=flat-square)](https://github.com/jorjanion/BatteryDock)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

[تنزيل v1.2.0](https://github.com/jorjanion/BatteryDock/releases/latest) · [الإبلاغ عن خطأ](https://github.com/jorjanion/BatteryDock/issues/new) · [طلب دعم جهاز](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md) · [سجل التغييرات](../../CHANGELOG.md)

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
<b>العربية</b> ·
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

إذا كنت تستخدم فأرة لاسلكية من شركة، وسماعة من شركة أخرى، ويد تحكم أو سماعات بلوتوث، فإن التحقق من مستويات البطارية يتطلب عادةً تشغيل عدة برامج ثقيلة في الخلفية أو البحث داخل إعدادات النظام.

**BatteryDock** يستبدل كل ذلك بتطبيق أصلي خفيف مكتوب بلغة Rust: شريط عائم مباشرة على شريط مهام Windows 10/11، وأيقونة أصلية في شريط القوائم على macOS (أجهزة Apple Silicon وIntel). بدون Electron، بدون تتبع، بدون حسابات، وبدون الحاجة لبرامج الشركات المصنّعة.

---

## معاينة

### Windows

<div align="center">
  <table>
    <tr>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-single.png" alt="BatteryDock single peripheral pill" /><br /><br />
        <sub><b>جهاز واحد</b>: أيقونة واضحة ومؤشر بطارية ملون ونسبة مئوية مباشرة على شريط المهام.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../screenshots/dock-multi.png" alt="BatteryDock multiple peripherals pill" /><br /><br />
        <sub><b>عدة أجهزة معاً</b>: أعد ترتيب الأجهزة أو غيّر أسماءها أو أخفِ ما لا تريد رؤيته.</sub>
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
        <sub><b>شريط القوائم في macOS</b>: أيقونة بطارية أصلية ونسب مئوية فورية في الشريط العلوي، يعمل بهدوء في الخلفية دون إزدحام شريط Dock.</sub>
      </td>
      <td align="center" valign="middle" width="50%">
        <img src="../../docs/screenshots/macos-menu.png" alt="BatteryDock macOS Menu Bar dropdown" /><br /><br />
        <sub><b>قائمة macOS السريعة</b>: انقر على أيقونة شريط القوائم لعرض جميع الأجهزة المتصلة والانتقال مباشرة إلى الإعدادات أو التحديث.</sub>
      </td>
    </tr>
  </table>
</div>

<div align="center">
  <table>
    <tr>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-peripherals.jpg" alt="BatteryDock Peripherals dashboard v1.0.0" /><br />
        <sub><b>الأجهزة</b>: تقدير الوقت المتبقي، رسم بياني لآخر 24 ساعة، أسماء مخصصة وتنبيهات لكل جهاز.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-alerts.jpg" alt="BatteryDock Alerts and Audio settings v1.0.0" /><br />
        <sub><b>التنبيهات والصوت</b>: إشعارات البطارية المنخفضة والحرجة واكتمال الشحن 100% مع تجربة الصوت.</sub>
      </td>
      <td align="center" valign="top" width="33%">
        <img src="../screenshots/settings-customization.jpg" alt="BatteryDock Customization settings v1.0.0" /><br />
        <sub><b>التخصيص</b>: سمات Liquid Glass / داكن / فاتح / النظام، تراكب الألعاب HUD، اختصار عالمي و22 لغة.</sub>
      </td>
    </tr>
  </table>
</div>

---

## المميزات

### شريط بسيط على شريط المهام (Windows واختياري على macOS)
- **4 سمات بصرية:** اختر بين **Liquid Glass** (شفاف)، **داكن**، **فاتح**، أو **النظام** (يتبع سمة نظام التشغيل تلقائياً).
- **بدون ازدحام:** النقر الأيسر يفتح الإعدادات، النقر الأيمن يفتح القائمة السريعة، ويمكنك سحبه لأي شاشة.
- **سلوك ذكي:** يبقى فوق شريط المهام حتى عند فتح قائمة ابدأ أو البحث، ويختفي تلقائياً أثناء الفيديو والألعاب بملء الشاشة.
- **تخطيط مخصص:** أعد ترتيب الأجهزة بنقرة واحدة، أضف أسماء مخصصة، أخفِ أجهزة معينة أو أظهر/أخفِ النسبة المئوية.

### وضع شريط القوائم الأصلي في macOS
- **شريط القوائم أولاً:** على macOS، يعمل BatteryDock افتراضياً في شريط القوائم العلوي مع أيقونة بطارية وقراءة فورية للنسبة المئوية لما يصل إلى 3 أجهزة جنباً إلى جنب، بالإضافة إلى القائمة الكاملة للأجهزة في القائمة المنسدلة.
- **تطبيق خلفي هادئ:** يعمل بسلاسة في الخلفية دون إظهار أيقونة في Dock أثناء الخمول. وعند فتح الإعدادات، يظهر في Dock بأيقونة BatteryDock ثم يختفي مجدداً عند الإغلاق.
- **شريط عائم اختياري:** هل تفضل استخدام الشريط العائم على macOS أيضاً؟ يمكنك تفعيله في أي وقت من **الإعدادات > موضع الشريط (Dock Placement)**.

### تراكب اختياري للألعاب وملء الشاشة (HUD)
- **معطّل افتراضياً** حتى تبقى الأفلام ويوتيوب بملء الشاشة دون أي عائق.
- عند التفعيل، يظهر تلقائياً في زاوية الشاشة أثناء الألعاب بوضع ملء الشاشة بدون حدود.
- **ضعه في أي مكان:** 4 زوايا مع هامش قابل للتعديل أو موضع حر X/Y (من 0% إلى 100%) مع معاينة مباشرة.
- **تجاهل النقرات (Click-through):** تمر نقرات الفأرة مباشرة إلى اللعبة.
- **اختصار لوحة مفاتيح عالمي:** عيّن أي اختصار (الافتراضي `Alt + B`) لإظهار أو إخفاء التراكب أثناء اللعب دون Alt+Tab.

### مراقبة ذكية وتنبيهات
- **سجل البطارية لآخر 24 ساعة:** تعرض كل بطاقة جهاز رسماً بيانياً خفيفاً للشحن والتفريغ.
- **الوقت المتبقي ووضع السكون:** يقدر الوقت المتبقي للاستخدام أو اكتمال الشحن ويكتشف الأجهزة الخاملة.
- **تنبيهات الانخفاض والخطر والشحن 100%:** حدود عامة أو لكل جهاز، كتم أجهزة معينة، نغمة لطيفة وإشعارات ويندوز الأصلية.

### 22 لغة مدمجة
- يكتشف لغة نظام ويندوز تلقائياً عند التشغيل الأول (أو يستخدم الإنجليزية إذا لم تكن مدعومة).
- يحمّل خطوط ويندوز الأصلية عند الحاجة لعرض واضح لكل اللغات.

---

## الأجهزة المدعومة

يتصل BatteryDock مباشرة بأجهزتك عبر HID وWinRT وmacOS IOKit والبلوتوث دون الحاجة لبرامج الشركات.

| الفئة | البروتوكول / الطريقة | أمثلة مدعومة |
| :--- | :--- | :--- |
| **أجهزة Apple وبلوتوث macOS** | Apple IOKit (`ioreg` / HID) | AirPods، AirPods Pro / Max، Magic Mouse، Magic Keyboard، Magic Trackpad، وأجهزة الصوت أو الإدخال عبر البلوتوث على macOS |
| **Logitech Wireless** | Direct HID++ 2.0 & G HUB IPC | Lightspeed headsets (G733, G535, G935, G435), mice (G PRO, Superlight, G502, MX Master), keyboards (G915) |
| **Razer Wireless** | Native Razer HyperSpeed HID | Viper, DeathAdder, Basilisk, Naga, Cobra, BlackWidow, Barracuda, BlackShark |
| **SteelSeries, Corsair & Glorious** | Native USB-HID | Arctis / Aerox / Rival, Corsair wireless mice & headsets, Glorious Model O / D |
| **HyperX & Astro Gaming** | Native Wireless Audio HID | HyperX Cloud II / III / Alpha / Flight / Stinger Wireless, Astro A50 / A30 |
| **Bluetooth Classic & BLE** | Windows PnP (`DEVPKEY_Bluetooth_Battery`) وBLE GATT وmacOS IOKit | Sony WH/WF series (WH-1000XM4/XM5, WH-CH720N), JBL (Tune 770NC, Live), Bose, Sennheiser, AirPods, BT mice & keyboards |
| **Xbox Controllers** | XInput & Windows Gaming Input (WinRT) | Xbox Series X/S, Xbox One, Xbox Elite Series 2 |
| **PlayStation Controllers** | Direct Sony USB & Bluetooth HID | DualSense, DualSense Edge, DualShock 4 (USB, BT, & Wireless Adapter) |
| **Nintendo Controllers** | Direct Nintendo HID | Switch Pro Controller, Joy-Con L/R |

---

## التنزيل والتثبيت

احصل على أحدث إصدار من **[صفحة الإصدارات](https://github.com/jorjanion/BatteryDock/releases/latest)**:

### Windows (10 / 11)
1. نزّل **`BatteryDock-Setup-v1.2.0.exe`** (مثبّت Windows)، أو **`BatteryDock-Windows-Portable.zip`** إذا كنت تفضل نسخة محمولة بدون تثبيت.
2. شغّله ويمكنك تفعيل خيار **تشغيل BatteryDock عند بدء تشغيل Windows** من الإعدادات.
3. سيظهر الشريط بجانب الساعة، وتبقيك التحديثات التلقائية المدمجة من GitHub على أحدث إصدار دائماً (ويمكن إيقافها من الإعدادات).

### macOS (Apple Silicon وIntel)
1. نزّل **`BatteryDock-macOS.dmg`** (حزمة ثنائية شاملة لأجهزة Mac بمعالجات Apple Silicon وIntel).
2. افتح ملف DMG واسحب **BatteryDock** إلى مجلد **التطبيقات (Applications)**.
3. شغّل BatteryDock. ستظهر أيقونة البطارية والنسب المئوية المباشرة في شريط القوائم العلوي، ويمكنك اختيارياً تفعيل **تشغيل BatteryDock عند بدء تشغيل macOS** من الإعدادات.

### ملاحظات الأمان (SmartScreen وmacOS Gatekeeper)
لأن BatteryDock مشروع مجاني مفتوح المصدر بدون شهادة توقيع رقمية مدفوعة:
- **Windows SmartScreen** قد يعرض رسالة *"حماية Windows لجهاز الكمبيوتر"* عند التشغيل الأول. اضغط **معلومات إضافية** ثم **التشغيل على أي حال**.
- **macOS Gatekeeper** قد يذكر أنه تعذر التحقق من التطبيق. انقر بزر الفأرة الأيمن على **BatteryDock.app** واختر **فتح (Open)**، أو انتقل إلى **إعدادات النظام > الخصوصية والأمان > الفتح على أي حال** (أو نفّذ الأمر `xattr -cr /Applications/BatteryDock.app`).

يتم بناء كل ملف إصدار علناً من الكود المصدري عبر خوادم GitHub في [`.github/workflows/release.yml`](../../.github/workflows/release.yml)، ويمكنك فحص الكود أو بناؤه بنفسك في أي وقت.

---

## الإعدادات

تُحفظ الإعدادات في ملف TOML نصي (بجانب ملف `history.toml` لسجل البطارية في نفس المجلد):
- **Windows:** `%APPDATA%\jorjanion\BatteryDock\config\config.toml`
- **macOS:** `~/Library/Application Support/com.jorjanion.BatteryDock/config.toml`

يمكن تعديل كل شيء مباشرة من نافذة الإعدادات، وتُطبق التغييرات فوراً بدون إعادة تشغيل.

---

## البناء من الكود المصدري

المتطلبات: Windows 10/11 (أدوات MSVC) أو macOS (Xcode Command Line Tools)، بالإضافة إلى [Rust](https://rustup.rs/).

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
*(لبناء حزمة `.app` الشاملة وملف `.dmg` على macOS، شغّل `./scripts/package_macos.sh` بعد تثبيت الهدفين `aarch64-apple-darwin` و`x86_64-apple-darwin`.)*

---

## المساهمة والمشكلات وطلبات الأجهزة

BatteryDock مفتوح المصدر ومرحب بمساهمات المجتمع. نرحب بتقارير الأخطاء والترجمات وطلبات الأجهزة وPull Requests.

- **جهازك لا يظهر؟** افتح **[طلب دعم جهاز](https://github.com/jorjanion/BatteryDock/issues/new?template=device-support.md)**. افتح **الإعدادات > التخصيص > نسخ تشخيص الأجهزة** والصق التقرير المجهول مباشرة في الطلب.
- **وجدت خطأ أو لديك فكرة؟** افتح **[Issue](https://github.com/jorjanion/BatteryDock/issues)** مع ذكر إصدار نظام التشغيل (Windows أو macOS) وخطوات التكرار.
- **تريد المساهمة بالكود؟** نرحب بـ Pull Requests. شغّل `cargo test --locked` و`cargo clippy --locked` قبل الإرسال.

---

## الترخيص

ترخيص MIT. انظر [LICENSE](../../LICENSE).
