<div align="center">

<img src="assets/icon.png" alt="Mehran Unlocker" width="128" height="128" />

# Mehran Unlocker

**Unified VPN, Proxy, Antigravity Sign-in Unlocker & Gemini Location Bypass (AGY Cleaner / Patcher)**

`agy cleaner` • `agy patcher` • `antigravity cleaner` • `antigravity patcher` • `antigravity unlocker`

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/mehranbagvand/mehran-unlocker?color=3ee8b5&label=Release)](https://github.com/mehranbagvand/mehran-unlocker/releases)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Windows%20x86__64-orange.svg)](#installation)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust%20%2B%20egui-DEA584.svg)](Cargo.toml)
[![Language](https://img.shields.io/badge/UI-Persian%20%2F%20English-purple.svg)](#key-features)

[فارسی](README.md) | **English**

</div>

---

<div align="center">

| Home Screen (Power Orb, Live Ping & Iran Bypass) | Servers & Locations Tab (Flags, Search & Ping) |
| :---: | :---: |
| <img src="assets/screenshots/home.png" alt="Mehran Unlocker Home Screen" width="460" /> | <img src="assets/screenshots/servers.png" alt="Mehran Unlocker Servers Tab" width="460" /> |

</div>

---

## Overview

**Mehran Unlocker** is a fast, unified desktop application for Linux and Windows built with **Rust** and **`egui`**. Acting as an **Antigravity Cleaner (`agy cleaner`)**, **AGY Patcher (`antigravity patcher`)**, and **Gemini region/location restriction bypass** tool, it combines **Firefox VPN Core** (`arman-vpn-core` / `arman-vpn-tun`) with **Antigravity Sign-in Unlocker** in a single sleek interface.

All app data, ports, and configurations are stored in an **isolated directory**, avoiding conflicts with other installed tools.

---

## Key Features

- **Gemini Location Bypass & AGY Patcher (`agy cleaner` / `antigravity cleaner`)**: One-click patching, DNS HTTP 400 region bypass, automated unlocker proxy binding, browser sign-in, CAPTCHA, email link, and verification code polling.
- **Default Iran Direct Bypass (Clean List)**: Automatically routes Iranian domains and IPs (`geosite:ir`, `ext:iran.dat:ir`, `geoip:ir`, `geoip:private`, `domain:ir`) direct without going through the proxy — while preserving custom user rules and providing a one-click reset button.
- **One-Click Power Orb & Clickable Live Ping**: Shows real-time status (`Disconnected` / `Connecting` / `Connected`), exit IP, proxy address, live traffic, and a clickable Ping button next to **Connected** to re-test the active tunnel.
- **Dedicated Servers & Locations Tab**: Top-level sidebar tab with country flags, search, Auto-Select Best Server, and a separate Ping All action.
- **System Tray & Close Confirmation Dialog**: Cross-platform tray icon (`ksni` on Linux, `tray-icon` on Windows) with Show/Quit menu and a borderless close modal so connections stay alive in the background.
- **Three Flexible Network Modes**:
  - **System Proxy**: Automatically sets and cleanly clears OS proxy settings (including rollback on error/exit).
  - **TUN**: Routes system traffic through a secure tunnel with per-app filtering support.
  - **Local Proxy**: Exposes a SOCKS5/HTTP proxy on `127.0.0.1:10808` (configurable).
- **Categorized Settings UI (4 Sub-Tabs)**: **Network**, **Routing & DNS**, **Accounts** (with modern Add Account modal & priority reordering), and **System & Logs** (WARP, active connections, live logs).
- **Bilingual UI (Persian RTL / English LTR)**: Powered by the **Vazirmatn** font (proper Persian RTL shaping with English numerals `0-9`), translated logs, and hover tooltips.
- **Automatic Startup Update Check**: Non-blocking background check against GitHub Releases on launch with a clickable banner when a new version is available.

---

## Installation

### Option 1: Prebuilt Release (Recommended)

#### Linux
1. Download `mehran-unlocker-v1.0.5-linux-x86_64.tar.gz` from [Releases](https://github.com/mehranbagvand/mehran-unlocker/releases/latest).
2. Extract and run the installer:

```bash
tar -xzf mehran-unlocker-v1.0.5-linux-x86_64.tar.gz
cd mehran-unlocker-v1.0.5-linux-x86_64
bash linux/install.sh
```

Launch **Mehran Unlocker** from your desktop menu or run:

```bash
mehran-unlocker
```

#### Windows
1. Download and extract `mehran-unlocker-v1.0.5-windows-x86_64.zip` from [Releases](https://github.com/mehranbagvand/mehran-unlocker/releases/latest).
2. Run `mehran_unlocker.exe` (place `arman-vpn-core.exe` in `core/` next to `mehran_unlocker.exe` if not bundled).

### Option 2: Build from Source

```bash
git clone https://github.com/mehranbagvand/mehran-unlocker.git
cd mehran-unlocker
cargo build --release
bash linux/install.sh
```

---

## Roadmap 🗺️

See **[ROADMAP.md](ROADMAP.md)** for full milestones and **[CHANGELOG.md](CHANGELOG.md)** for release history:
- **v1.0.5 (Current)**: Default Iran direct bypass, System Tray & close dialog, redesigned Settings / Classic Unlocker / About / Sidebar, dedicated Servers tab, clickable live Ping, startup update checker, Vazirmatn font
- **v1.1.0**: Auto-connect on startup, macOS support
- **v1.2.0**: Enhanced per-app split tunneling UI, import/export routing presets, keyboard shortcuts

---

## Contributing

Contributions are welcome! Please read **[CONTRIBUTING.md](CONTRIBUTING.md)** before submitting a Pull Request, or open an issue via **[Issues](https://github.com/mehranbagvand/mehran-unlocker/issues)**.

---

## Acknowledgments

- **[confeden/Antigravity](https://github.com/confeden/Antigravity)** — for **Antigravity Sign-in Unlocker**.
- **Firefox VPN Core / ArmanVPN (`arman-vpn-core`)** — for the fast, reliable VPN/Proxy/TUN core.

---

## Author & Support ❤️

Designed & built by **Mehran Bagvand**

- **GitHub**: [@mehranbagvand](https://github.com/mehranbagvand)
- **Donate (Donito)**: [https://donito.me/mehranBagvand](https://donito.me/mehranBagvand)

> ⭐ If you find **Mehran Unlocker** useful, please consider giving the repository a **Star**!

---

## Keywords

`mehran unlocker` • `agy cleaner` • `agy patcher` • `antigravity cleaner` • `antigravity patcher` • `antigravity unlocker` • `gemini location bypass` • `gemini region unlocker` • `fix gemini 400 error` • `iran direct bypass`

---

## License

Released under the **[MIT License](LICENSE)**.
