<div align="center" dir="rtl">

<img src="assets/icon.png" alt="Mehran Unlocker" width="128" height="128" />

# مهران آنلاکر (Mehran Unlocker)

**ترکیب یکپارچه VPN، پروکسی، آنلاکر ورود (Sign-in Unlocker) و دور زدن محدودیت لوکیشن Gemini جمینی**

`agy cleaner` • `agy patcher` • `antigravity cleaner` • `antigravity patcher` • `antigravity unlocker`

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/mehranbagvand/mehran-unlocker?color=3ee8b5&label=Release)](https://github.com/mehranbagvand/mehran-unlocker/releases)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Windows%20x86__64-orange.svg)](#نصب-و-راه‌اندازی)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust%20%2B%20egui-DEA584.svg)](Cargo.toml)
[![Language](https://img.shields.io/badge/UI-Persian%20%2F%20English-purple.svg)](#ویژگی‌های-کلیدی)

**فارسی** | [English](README.en.md)

</div>

---

<div align="center">

| صفحه اصلی (اتصال، پینگ زنده و بایپس ایران) | تب سرورها و لوکیشن (پرچم، جستجو و پینگ) |
| :---: | :---: |
| <img src="assets/screenshots/home.png" alt="Mehran Unlocker Home Screen" width="460" /> | <img src="assets/screenshots/servers.png" alt="Mehran Unlocker Servers Tab" width="460" /> |

</div>

---

<div dir="rtl">

## معرفی پروژه

**مهران آنلاکر (Mehran Unlocker)** یک اپلیکیشن دسکتاپ سریع، امن و یکپارچه برای لینوکس و ویندوز (نوشته‌شده با Rust و `egui`) است که به عنوان یک **Antigravity Cleaner / AGY Patcher** و ابزار کامل **دور زدن محدودیت لوکیشن جمینی (Gemini)** عمل می‌کند.

این برنامه با ترکیب **هسته فایرفاکس VPN (Firefox VPN Core)** و **Antigravity Sign-in Unlocker** به شما امکان می‌دهد بدون نیاز به اجرای هم‌زمان چندین ابزار:
- محدودیت منطقه‌ای و خطای **400** در **Gemini (جمینی)** و **Antigravity (AGY)** را دور بزنید.
- ترافیک سیستم را از طریق **پروکسی سیستم (System Proxy)**، **تونل (TUN)** یا **پروکسی محلی (`127.0.0.1:10808`)** هدایت کنید.
- سایت‌ها و آی‌پی‌های ایرانی را به‌صورت پیش‌فرض و بدون عبور از پروکسی (**Iran Direct Bypass / Clean List**) باز کنید.

تمامی داده‌ها، پورت‌ها و تنظیمات این برنامه به‌صورت **کاملاً ایزوله** در مسیر اختصاصی خود برنامه نگهداری می‌شوند و هیچ تداخلی با برنامه‌های دیگر ندارند.

---

## ویژگی‌های کلیدی

- **دور زدن محدودیت لوکیشن Gemini و آنلاکر AGY (`agy cleaner` / `agy patcher`)**: پچ و پاکسازی خودکار (`antigravity cleaner`)، اتصال پروکسی آنلاکر، دور زدن خطای 400 با DNS و ورود خودکار مرورگر با پشتیبانی از کد تایید، کپچا و لینک ایمیل.
- **لیست کلین پیش‌فرض ایران (Iran Direct Bypass)**: عبور مستقیم دامنه‌ها و آی‌پی‌های ایرانی (`geosite:ir`، `ext:iran.dat:ir`، `geoip:ir`، `geoip:private` و `domain:ir`) بدون نیاز به تنظیم دستی، همراه با امکان ثبت لیست دلخواه کاربر و دکمه بازنشانی یک‌کلیکه.
- **اتصال یک‌کلیکه (Power Orb) و پینگ زنده قابل‌کلیک**: نمایش وضعیت لحظه‌ای (`قطع` / `در حال اتصال` / `متصل`)، آی‌پی خروجی، آدرس پروکسی، ترافیک ارسالی/دریافتی و دکمه پینگ زنده در کنار «متصل» برای تست مجدد سرور متصل فعلی.
- **تب مستقل «سرورها و لوکیشن»**: لیست کشورها با پرچم، جستجو، انتخاب خودکار (Auto-Select) و تست پینگ جداگانه همه سرورها.
- **سینی سیستم (System Tray) و دیالوگ مدرن بستن برنامه**: کوچک‌سازی برنامه در کنار ساعت روی لینوکس و ویندوز تا اتصال VPN در پس‌زمینه قطع نشود.
- **سه حالت شبکه انعطاف‌پذیر**:
  - **پروکسی سیستم (System Proxy)**: تنظیم خودکار پروکسی روی سیستم‌عامل با پاکسازی کامل هنگام قطع اتصال یا خروج.
  - **تونل (TUN)**: عبور تمام ترافیک سیستم از تونل امن (با پشتیبانی از فیلتر برنامه‌ها).
  - **پروکسی محلی (Local Proxy)**: ارائه پروکسی SOCKS5/HTTP روی `127.0.0.1:10808` (قابل تغییر در تنظیمات).
- **تنظیمات کامل و دسته‌بندی‌شده (۴ زیرتب)**: **شبکه و پروکسی**، **مسیریابی و DNS**، **اکانت‌ها** (همراه با دیالوگ مدرن افزودن اکانت و اولویت‌بندی) و **سیستم و لاگ** (WARP، اتصالات فعال و لاگ زنده).
- **رابط کاربری دوزبانه (فارسی / انگلیسی)**: پشتیبانی کامل از راست‌به‌چپ (RTL)، فونت **`Vazirmatn`** (حروف فارسی صحیح + اعداد انگلیسی `0-9`)، ترجمه لاگ‌ها و راهنماهای شناور (Tooltip).
- **بررسی خودکار آپدیت از گیت‌هاب**: چک کردن نسخه جدید در پس‌زمینه هنگام اجرا و نمایش بنر «آپدیت جدید موجود است».

---

## نصب و راه‌اندازی

### روش ۱: نصب از فایل آماده (Release) — پیشنهادی

#### لینوکس (Linux)
1. آخرین نسخه را از صفحه [Releases](https://github.com/mehranbagvand/mehran-unlocker/releases/latest) دانلود کنید (`mehran-unlocker-v1.0.5-linux-x86_64.tar.gz`).
2. فایل را استخراج کرده و اسکریپت نصب را اجرا کنید:

```bash
tar -xzf mehran-unlocker-v1.0.5-linux-x86_64.tar.gz
cd mehran-unlocker-v1.0.5-linux-x86_64
bash linux/install.sh
```

پس از نصب، برنامه از منوی برنامه‌های دسکتاپ با نام **Mehran Unlocker** یا از طریق دستور زیر در ترمینال قابل اجراست:

```bash
mehran-unlocker
```

#### ویندوز (Windows)
1. فایل `mehran-unlocker-v1.0.5-windows-x86_64.zip` را از صفحه [Releases](https://github.com/mehranbagvand/mehran-unlocker/releases/latest) دانلود و استخراج کنید.
2. فایل `mehran_unlocker.exe` را اجرا کنید. (در صورتی که فایل‌های هسته در پوشه `core/` نبودند، می‌توانید `arman-vpn-core.exe` را در پوشه `core/` کنار `mehran_unlocker.exe` قرار دهید).

### روش ۲: بیلد از سورس (Build from Source)

پیش‌نیازها: `Rust / Cargo` و کتابخانه‌های سیستمی توسعه GUI در لینوکس (`libgtk-3-dev`, `libxcb-*`, `libxkbcommon-dev` و ...)

```bash
git clone https://github.com/mehranbagvand/mehran-unlocker.git
cd mehran-unlocker
cargo build --release
bash linux/install.sh
```

---

## ساختار پروژه (Architecture)

```text
mehran-unlocker/
├── assets/             # آیکون، فونت Vazirmatn و اسکرین‌شات‌ها
├── src/                # کد اصلی رابط کاربری (egui)، کلاینت VPN، tray، updater و i18n
├── upstream/           # هسته‌های یکپارچه‌شده (ag_unlocker و vpn-core)
├── linux/              # اسکریپت نصب و فایل دسکتاپ لینوکس
├── scripts/            # اسکریپت‌های کمکی همگام‌سازی
└── .github/workflows/  # پایپ‌لاین بیلد و انتشار خودکار لینوکس و ویندوز
```

---

## مسیر فایل‌ها و داده‌ها

- مسیر نصب برنامه و هسته: `~/.local/share/mehran-unlocker/`
- داده‌های ایزوله VPN (اکانت‌ها، کانفیگ، روتینگ): `~/.local/share/mehran-unlocker/vpn-data/`
- پورت پیش‌فرض API داخلی هسته: `127.0.0.1:10821`
- پورت پیش‌فرض پروکسی محلی: `127.0.0.1:10808`

---

## نقشه راه (Roadmap) 🗺️

برای مشاهده برنامه توسعه کامل و ویژگی‌های در دست ساخت، فایل **[ROADMAP.md](ROADMAP.md)** و برای تاریخچه تغییرات، **[CHANGELOG.md](CHANGELOG.md)** را ببینید:
- **نسخه فعلی (`v1.0.5`)**: لیست کلین پیش‌فرض ایران، سینی سیستم، بازطراحی تنظیمات/آنلاکر کلاسیک/درباره ما، تب مستقل سرورها، پینگ زنده قابل‌کلیک، چکر خودکار آپدیت و فونت `Vazirmatn`
- **نسخه `v1.1.0`**: اتصال خودکار هنگام اجرا و پشتیبانی از macOS
- **نسخه `v1.2.0`**: بهبود Split Tunneling، پروفایل‌های مسیریابی (Import/Export) و میانبرهای صفحه‌کلید

---

## مشارکت و گزارش باگ (Contributing)

از مشارکت شما استقبال می‌کنیم! لطفاً پیش از ارسال Pull Request راهنمای **[CONTRIBUTING.md](CONTRIBUTING.md)** را بخوانید و برای گزارش باگ یا پیشنهاد ویژگی از بخش **[Issues](https://github.com/mehranbagvand/mehran-unlocker/issues)** استفاده کنید.

---

## تشکر و قدردانی (Acknowledgments)

- **[confeden/Antigravity](https://github.com/confeden/Antigravity)** — برای توسعه هسته پرقدرت **Antigravity Sign-in Unlocker**.
- **هسته فایرفاکس VPN (Firefox VPN Core) / ArmanVPN (`arman-vpn-core`)** — برای هسته سریع و پایدار VPN/Proxy/TUN.

---

## درباره توسعه‌دهنده و حمایت مالی ❤️

طراحی و توسعه‌یافته توسط **مهران بگوند (Mehran Bagvand)**

- **پروفایل گیت‌هاب**: [@mehranbagvand](https://github.com/mehranbagvand)
- **حمایت مالی (دونیتو)**: [https://donito.me/mehranBagvand](https://donito.me/mehranBagvand)

> ⭐ اگر **مهران آنلاکر** برای شما مفید بوده، با دادن **ستاره (Star)** در گیت‌هاب از ادامه توسعه پروژه حمایت کنید!

---

## کلمات کلیدی (Keywords)

`mehran unlocker` • `agy cleaner` • `agy patcher` • `antigravity cleaner` • `antigravity patcher` • `antigravity unlocker` • `gemini location bypass` • `دور زدن محدودیت لوکیشن جمینی` • `رفع ارور 400 جمینی` • `آنلاکر انتی‌گراویتی` • `بایپس سایت‌های ایرانی`

---

## مجوز (License)

منتشر شده تحت مجوز آزاد **[MIT License](LICENSE)**.

</div>
