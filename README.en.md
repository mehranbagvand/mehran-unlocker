<div align="center">

<img src="assets/icon.png" alt="Mehran Unlocker" width="128" height="128" />

# Mehran Unlocker

**Unified VPN, Proxy & Sign-in Unlocker with a modern bilingual UI (Persian RTL / English LTR)**

[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Release](https://img.shields.io/github/v/release/mehranbagvand/mehran-unlocker?color=3ee8b5&label=Release)](https://github.com/mehranbagvand/mehran-unlocker/releases)
[![Platform](https://img.shields.io/badge/Platform-Linux%20%7C%20Windows%20x86__64-orange.svg)](#installation)
[![Built with Rust](https://img.shields.io/badge/Built%20with-Rust%20%2B%20egui-DEA584.svg)](Cargo.toml)
[![Language](https://img.shields.io/badge/UI-Persian%20%2F%20English-purple.svg)](#key-features)

[فارسی](README.md) | **English**

</div>

---

## Overview

**Mehran Unlocker** is a fast, unified desktop application for Linux and Windows built with **Rust** and **`egui`**. It combines **Firefox VPN Core** (`arman-vpn-core` / `arman-vpn-tun`) with **Antigravity Sign-in Unlocker** so you can route traffic via System Proxy, TUN, or Local Proxy (`127.0.0.1:10808`) and perform one-click sign-in unlocking from a single app.

All app data, ports, and configurations are stored in an **isolated directory**, avoiding conflicts with other installed tools.

---

## Key Features

- **One-Click Power Orb**: Real-time connection status (`Disconnected` / `Connecting` / `Connected`), exit IP, proxy address, and live upload/download traffic.
- **Three Flexible Network Modes**:
  - **System Proxy**: Automatically configures OS proxy settings.
  - **TUN**: Routes system traffic through a secure tunnel with per-app filtering support.
  - **Local Proxy**: Exposes a SOCKS5/HTTP proxy on `127.0.0.1:10808` (configurable).
- **Location Picker & Live Ping**: Dedicated countries list with flags, search, Auto selection, and live server latency testing.
- **Integrated Sign-in Unlocker**: Automated unlocker proxy connection, browser sign-in, verification code submission, and email link polling.
- **Full VPN & Network Settings**: Account management (including Firefox sign-in), WARP settings, Routing, DNS & DNS testing, API Relay, Upstream Proxy, and Backup/Restore.
- **Bilingual UI (Persian / English)**: Full RTL/LTR layout support with Persian fonts (**Yekan Bakh FaNum** & **B Titr Bold**), translated logs, and hover tooltips.
- **In-App Git Updates**: Check and pull updates directly from the About tab.

---

## Installation

### Option 1: Prebuilt Release (Recommended)

#### Linux
1. Download `mehran-unlocker-v1.0.3-linux-x86_64.tar.gz` from [Releases](https://github.com/mehranbagvand/mehran-unlocker/releases/latest).
2. Extract and run the installer:

```bash
tar -xzf mehran-unlocker-v1.0.3-linux-x86_64.tar.gz
cd mehran-unlocker-v1.0.3-linux-x86_64
bash linux/install.sh
```

Launch **Mehran Unlocker** from your desktop menu or run:

```bash
mehran-unlocker
```

#### Windows
1. Download and extract `mehran-unlocker-v1.0.3-windows-x86_64.zip` from [Releases](https://github.com/mehranbagvand/mehran-unlocker/releases/latest).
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
- **v1.0.3 (Current)**: Bilingual RTL/LTR UI, System Proxy / TUN / Local Proxy, Sign-in Unlocker with verification code & email link polling, Linux & Windows releases
- **v1.1.0**: System tray icon, auto-connect on startup, macOS support
- **v1.2.0**: Enhanced per-app split tunneling UI, import/export routing presets, keyboard shortcuts
- **v1.3.0+**: Live latency/traffic graphs, quick multi-account switcher, smart diagnostics

---

## Contributing

Contributions are welcome! Please read **[CONTRIBUTING.md](CONTRIBUTING.md)** before submitting a Pull Request, or open an issue via **[Issues](https://github.com/mehranbagvand/mehran-unlocker/issues)**.

---

## Acknowledgments

- **[confeden/Antigravity](https://github.com/confeden/Antigravity)** — for **Antigravity Sign-in Unlocker**.
- **Firefox VPN Core / ArmanVPN (`arman-vpn-core`)** — for the fast, reliable VPN/Proxy/TUN core and UI inspiration.

---

## Author & Support ❤️

Designed & built by **Mehran Bagvand**

- **GitHub**: [@mehranbagvand](https://github.com/mehranbagvand)
- **Donate (Donito)**: [https://donito.me/mehranBagvand](https://donito.me/mehranBagvand)

> ⭐ If you find **Mehran Unlocker** useful, please consider giving the repository a **Star**!

---

## License

Released under the **[MIT License](LICENSE)**.
