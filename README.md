<div align="center" dir="rtl">

<img src="assets/icon.png" alt="Mehran Unlocker" width="128" height="128" />

# مهران آنلاکر (Mehran Unlocker)

**ترکیب یکپارچه VPN، پروکسی و آنلاکر ورود (Sign-in Unlocker) با رابط کاربری مدرن و دوزبانه**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/mehranbagvand/mehran-unlocker?color=3ee8b5&label=Release)](https://github.com/mehranbagvand/mehran-unlocker/releases)
[![Platform](https://img.shields.io/badge/Platform-Linux%20x86__64-orange.svg)](#نصب-و-راه‌اندازی)
[![Language](https://img.shields.io/badge/UI-Persian%20%2F%20English-purple.svg)](#ویژگی‌های-کلیدی)

</div>

---

<div dir="rtl">

## معرفی پروژه

**مهران آنلاکر (Mehran Unlocker)** یک اپلیکیشن دسکتاپ سریع و یکپارچه برای لینوکس (نوشته شده با Rust و egui) است که هسته پرقدرت VPN/Proxy را با **Antigravity Sign-in Unlocker** ترکیب می‌کند تا بدون نیاز به اجرای هم‌زمان چندین برنامه، هم ترافیک شما از طریق پروکسی سیستم، تونل (TUN) یا پروکسی محلی (`127.0.0.1:10808`) عبور کند و هم عملیات آنلاک ورود با یک کلیک انجام شود.

تمامی داده‌ها، پورت‌ها و تنظیمات این برنامه به‌صورت **کاملاً ایزوله** در مسیر اختصاصی خود برنامه نگهداری می‌شوند و هیچ تداخلی با برنامه‌های دیگر ندارند.

---

## ویژگی‌های کلیدی

- **اتصال یک‌کلیکه (Power Orb)**: دکمه اتصال هوشمند با نمایش وضعیت لحظه‌ای (`قطع` / `در حال اتصال` / `متصل`)، آی‌پی خروجی، آدرس پروکسی و ترافیک ارسالی/دریافتی.
- **سه حالت شبکه انعطاف‌پذیر**:
  - **پروکسی سیستم (System Proxy)**: تنظیم خودکار پروکسی روی سیستم‌عامل.
  - **تونل (TUN)**: عبور تمام ترافیک سیستم از تونل امن (با پشتیبانی از فیلتر برنامه‌ها).
  - **پروکسی محلی (Local Proxy)**: ارائه پروکسی SOCKS5/HTTP روی `127.0.0.1:10808` (قابل تغییر در تنظیمات).
- **انتخاب لوکیشن و تست پینگ زنده**: صفحه اختصاصی لیست کشورها با پرچم، جستجو، انتخاب خودکار (Auto) و پینگ لحظه‌ای سرورها.
- **آنلاکر ورود یکپارچه (Sign-in Unlocker)**: اتصال خودکار پروکسی آنلاکر و پچ کردن ورود اکانت بدون درخواست رمز مجدد در اتصال‌های بعدی.
- **تنظیمات کامل VPN و شبکه**: مدیریت اکانت‌ها (از جمله ورود فایرفاکس)، تنظیمات WARP، مسیریابی (Routing)، DNS و تست آن، رله API، پروکسی بالادست و پشتیبان‌گیری/بازیابی تنظیمات.
- **رابط کاربری دوزبانه (فارسی / انگلیسی)**: پشتیبانی کامل از چیدمان راست‌به‌چپ (RTL)، فونت‌های فارسی **Yekan Bakh FaNum** و **B Titr Bold** و ترجمه کامل لاگ‌ها و راهنماهای شناور (Tooltip).
- **بروزرسانی از گیت‌هاب**: بررسی و دریافت آخرین نسخه مستقیماً از تب «درباره ما».

---

## نصب و راه‌اندازی

### روش ۱: نصب از فایل آماده (Release) — پیشنهادی

1. آخرین نسخه را از صفحه [Releases](https://github.com/mehranbagvand/mehran-unlocker/releases) دانلود کنید (`mehran-unlocker-v1.0.0-linux-x86_64.tar.gz`).
2. فایل را استخراج کرده و اسکریپت نصب را اجرا کنید:

```bash
tar -xzf mehran-unlocker-v1.0.0-linux-x86_64.tar.gz
cd mehran-unlocker-v1.0.0-linux-x86_64
bash linux/install.sh
```

پس از نصب، برنامه از منوی برنامه‌های دسکتاپ با نام **Mehran Unlocker** یا از طریق دستور زیر در ترمینال قابل اجراست:

```bash
mehran-unlocker
```

### روش ۲: بیلد از سورس (Build from Source)

پیش‌نیازها: `Rust / Cargo` و کتابخانه‌های سیستمی توسعه GUI در لینوکس (`libgtk-3-dev`, `libxcb-*`, `libxkbcommon-dev` و ...)

```bash
git clone https://github.com/mehranbagvand/mehran-unlocker.git
cd mehran-unlocker
cargo build --release
bash linux/install.sh
```

---

## مسیر فایل‌ها و داده‌ها

- مسیر نصب برنامه و هسته: `~/.local/share/mehran-unlocker/`
- داده‌های ایزوله VPN (اکانت‌ها، کانفیگ، روتینگ): `~/.local/share/mehran-unlocker/vpn-data/`
- پورت پیش‌فرض API داخلی هسته: `127.0.0.1:10821`
- پورت پیش‌فرض پروکسی محلی: `127.0.0.1:10808`

---

## تشکر و قدردانی (Acknowledgments)

این پروژه با تکیه بر پروژه‌های ارزشمند و متن‌باز زیر ساخته شده است؛ صمیمانه از سازندگان و مشارکت‌کنندگان این پروژه‌ها سپاسگزاریم:

- **[confeden/Antigravity](https://github.com/confeden/Antigravity)** — برای توسعه هسته پرقدرت **Antigravity Sign-in Unlocker**.
- **ArmanVPN (`arman-vpn-core`)** — برای هسته سریع و پایدار VPN/Proxy/TUN و الهام‌بخشی در طراحی رابط کاربری مدرن.

---

## حمایت مالی (دونیت) ❤️

اگر **مهران آنلاکر** برای شما مفید بوده و در کارهای روزمره به شما کمک کرده است، می‌توانید برای حمایت از توسعه و نگهداری پروژه از راه‌های زیر کمک کنید:

- **پرداخت ریالی (درگاه ایران)**: [لینک دونیت شما — مثلا پی‌پینگ / زرین‌پال / حامی‌باش](https://YOUR_IRAN_DONATE_LINK)
- **تتر (USDT - شبکه TRC20)**: `YOUR_TRC20_WALLET_ADDRESS`
- **تون‌کوین (TON)**: `YOUR_TON_WALLET_ADDRESS`

> ⭐ همچنین اگر از پروژه خوشتان آمد، با دادن **ستاره (Star)** در گیت‌هاب از این پروژه حمایت کنید!

---

## توسعه‌دهنده و مجوز (License)

توسعه‌یافته توسط **مهران بگوند (Mehran Bagvand)**
منتشر شده تحت مجوز آزاد **[MIT License](LICENSE)**.

</div>
