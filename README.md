<div align="center" dir="rtl">

<img src="assets/icon.png" alt="Mehran Unlocker" width="128" height="128" />

# مهران آنلاکر (Mehran Unlocker)

**ترکیب یکپارچه VPN، پروکسی و آنلاکر ورود (Sign-in Unlocker) با رابط کاربری مدرن و دوزبانه**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/mehranbagvand/mehran-unlocker?color=3ee8b5&label=Release)](https://github.com/mehranbagvand/mehran-unlocker/releases)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Windows%20x86__64-orange.svg)](#نصب-و-راه‌اندازی)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust%20%2B%20egui-DEA584.svg)](Cargo.toml)
[![Language](https://img.shields.io/badge/UI-Persian%20%2F%20English-purple.svg)](#ویژگی‌های-کلیدی)

**فارسی** | [English](README.en.md)

</div>

---

<div dir="rtl">

## معرفی پروژه

**مهران آنلاکر (Mehran Unlocker)** یک اپلیکیشن دسکتاپ سریع و یکپارچه برای لینوکس و ویندوز (نوشته شده با Rust و `egui`) است که از **هسته فایرفاکس VPN (Firefox VPN Core)** در کنار **Antigravity Sign-in Unlocker** استفاده می‌کند تا بدون نیاز به اجرای هم‌زمان چندین برنامه، هم ترافیک شما از طریق پروکسی سیستم، تونل (TUN) یا پروکسی محلی (`127.0.0.1:10808`) عبور کند و هم عملیات آنلاک ورود با یک کلیک انجام شود.

تمامی داده‌ها، پورت‌ها و تنظیمات این برنامه به‌صورت **کاملاً ایزوله** در مسیر اختصاصی خود برنامه نگهداری می‌شوند و هیچ تداخلی با برنامه‌های دیگر ندارند.

---

## ویژگی‌های کلیدی

- **اتصال یک‌کلیکه (Power Orb)**: دکمه اتصال هوشمند با نمایش وضعیت لحظه‌ای (`قطع` / `در حال اتصال` / `متصل`)، آی‌پی خروجی، آدرس پروکسی و ترافیک ارسالی/دریافتی.
- **سه حالت شبکه انعطاف‌پذیر**:
  - **پروکسی سیستم (System Proxy)**: تنظیم خودکار پروکسی روی سیستم‌عامل.
  - **تونل (TUN)**: عبور تمام ترافیک سیستم از تونل امن (با پشتیبانی از فیلتر برنامه‌ها).
  - **پروکسی محلی (Local Proxy)**: ارائه پروکسی SOCKS5/HTTP روی `127.0.0.1:10808` (قابل تغییر در تنظیمات).
- **انتخاب لوکیشن و تست پینگ زنده**: صفحه اختصاصی لیست کشورها با پرچم، جستجو، انتخاب خودکار (Auto) و پینگ لحظه‌ای سرورها.
- **آنلاکر ورود یکپارچه (Sign-in Unlocker)**: اتصال خودکار پروکسی آنلاکر، پشتیبانی از کد تایید و بررسی لینک ایمیل بدون نیاز به ورود مجدد رمز.
- **تنظیمات کامل VPN و شبکه**: مدیریت اکانت‌ها (از جمله ورود فایرفاکس)، تنظیمات WARP، مسیریابی (Routing)، DNS و تست آن، رله API، پروکسی بالادست و پشتیبان‌گیری/بازیابی تنظیمات.
- **رابط کاربری دوزبانه (فارسی / انگلیسی)**: پشتیبانی کامل از چیدمان راست‌به‌چپ (RTL)، فونت‌های فارسی **Yekan Bakh FaNum** و **B Titr Bold** و ترجمه کامل لاگ‌ها و راهنماهای شناور (Tooltip).
- **بروزرسانی از گیت‌هاب**: بررسی و دریافت آخرین نسخه مستقیماً از تب «درباره ما».

---

## نصب و راه‌اندازی

### روش ۱: نصب از فایل آماده (Release) — پیشنهادی

#### لینوکس (Linux)
1. آخرین نسخه را از صفحه [Releases](https://github.com/mehranbagvand/mehran-unlocker/releases/latest) دانلود کنید (`mehran-unlocker-v1.0.4-linux-x86_64.tar.gz`).
2. فایل را استخراج کرده و اسکریپت نصب را اجرا کنید:

```bash
tar -xzf mehran-unlocker-v1.0.4-linux-x86_64.tar.gz
cd mehran-unlocker-v1.0.4-linux-x86_64
bash linux/install.sh
```

پس از نصب، برنامه از منوی برنامه‌های دسکتاپ با نام **Mehran Unlocker** یا از طریق دستور زیر در ترمینال قابل اجراست:

```bash
mehran-unlocker
```

#### ویندوز (Windows)
1. فایل `mehran-unlocker-v1.0.4-windows-x86_64.zip` را از صفحه [Releases](https://github.com/mehranbagvand/mehran-unlocker/releases/latest) دانلود و استخراج کنید.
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
├── src/                # کد اصلی رابط کاربری (egui)، کلاینت VPN، آنلاکر و ترجمه (i18n)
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

برای مشاهده برنامه توسعه کامل، نسخه‌های آینده و ویژگی‌های در دست ساخت، فایل **[ROADMAP.md](ROADMAP.md)** را ببینید:
- **نسخه فعلی (`v1.0.4`)**: رابط دوزبانه RTL/LTR، سه حالت شبکه، آنلاکر ورود با کد تایید و لینک ایمیل، و بیلد لینوکس/ویندوز
- **نسخه `v1.1.0`**: آیکون سینی سیستم (System Tray)، اتصال خودکار هنگام اجرا و پشتیبانی از macOS
- **نسخه `v1.2.0`**: بهبود Split Tunneling، پروفایل‌های مسیریابی (Import/Export) و میانبرهای صفحه‌کلید
- **نسخه `v1.3.0+`**: نمودار زنده پینگ/ترافیک، مدیریت چنداکانته سریع و عیب‌یابی هوشمند

برای مشاهده تغییرات نسخه‌ها نیز می‌توانید **[CHANGELOG.md](CHANGELOG.md)** را مطالعه کنید.

---

## مشارکت و گزارش باگ (Contributing)

از مشارکت شما استقبال می‌کنیم! لطفاً پیش از ارسال Pull Request راهنمای **[CONTRIBUTING.md](CONTRIBUTING.md)** را بخوانید و برای گزارش باگ یا پیشنهاد ویژگی از فرم‌های آماده در بخش **[Issues](https://github.com/mehranbagvand/mehran-unlocker/issues)** استفاده کنید.

---

## تشکر و قدردانی (Acknowledgments)

این پروژه با تکیه بر پروژه‌های ارزشمند و متن‌باز زیر ساخته شده است؛ صمیمانه از سازندگان و مشارکت‌کنندگان این پروژه‌ها سپاسگزاریم:

- **[confeden/Antigravity](https://github.com/confeden/Antigravity)** — برای توسعه هسته پرقدرت **Antigravity Sign-in Unlocker**.
- **هسته فایرفاکس VPN (Firefox VPN Core) / ArmanVPN (`arman-vpn-core`)** — برای هسته سریع و پایدار VPN/Proxy/TUN مبتنی بر زیرساخت فایرفاکس VPN و الهام‌بخشی در طراحی رابط کاربری مدرن.

---

## درباره توسعه‌دهنده و حمایت مالی ❤️

طراحی و توسعه‌یافته توسط **مهران بگوند (Mehran Bagvand)**

- **پروفایل گیت‌هاب**: [@mehranbagvand](https://github.com/mehranbagvand)
- **حمایت مالی (دونیتو)**: [https://donito.me/mehranBagvand](https://donito.me/mehranBagvand)

> ⭐ اگر **مهران آنلاکر** برای شما مفید بوده، با دادن **ستاره (Star)** در گیت‌هاب و معرفی آن به دیگران از ادامه توسعه پروژه حمایت کنید!

---

## مجوز (License)

منتشر شده تحت مجوز آزاد **[MIT License](LICENSE)**.

</div>
