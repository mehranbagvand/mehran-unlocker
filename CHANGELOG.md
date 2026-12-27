# Changelog

All notable changes to **Mehran Unlocker** are documented in this file.

## [v1.0.5] - 2026-12-27
### Features
- **Default Iran Direct Bypass (Clean List)**: Added `DEFAULT_IR_DIRECT_RULES` (`geosite:ir`, `ext:iran.dat:ir`, `geoip:ir`, `geoip:private`, `domain:ir`) seeded automatically in `vpn-data/config.json` when user rules are empty, while preserving custom user-defined rules. Added a one-click "Use Default Iran Clean List" reset button and an active/inactive Iran Bypass badge on the main screen.
- **System Tray & Close Confirmation Dialog**: Added cross-platform system tray support (`ksni` on Linux, `tray-icon` on Windows) with Show/Quit menu items, explicit window minimize support, and a modern borderless close confirmation modal with backdrop scrim, `Escape`/outside dismiss, `×` icon, and active-connection subtitle inside the Minimize button.
- **Redesigned Settings UI**: Split the settings screen into 4 categorized sub-tabs (`Network`, `Routing & DNS`, `Accounts`, `System & Logs`) with animated toggle switches, multi-column dark inputs, status banners, and full RTL/LTR support.
- **Modern Add Account Modal & Account Row Polish**: Replaced inline sign-in with a modal dialog supporting email/password, browser sign-in, CAPTCHA, email link, and TOTP verification; replaced missing `▲`/`▼` glyphs with vector chevron buttons and unified button styling.
- **Dedicated Servers Tab**: Promoted Locations/Servers to a top-level sidebar tab (`ActiveTab::Servers`) with a globe vector icon and removed the Back button.
- **Redesigned Classic Unlocker, About & Sidebar**: Upgraded `classic_unlocker_tab.rs` with toggle switches and active counter badge; refreshed `about_tab.rs` with bordered cards and version pill; made the sidebar slimmer (`214px`) with smaller icon (`32×32`) and title (`15px`).
- **Clickable Live Ping**: Parsed `last_test.tunnel_ms` from `/api/status` (`LastTestInfo`), placed the color-coded clickable Ping button next to the "Connected" caption on the main screen, and triggered a fresh ping + status refresh on click.
- **Automatic Startup Update Check**: Added a non-blocking background GitHub Release check on launch with a clickable "New update available" banner.
- **Vazirmatn Font (Persian RTL + English Digits)**: Replaced `YekanBakhFaNum-Regular.ttf` / `BTitrBold.ttf` with `Vazirmatn-Regular.ttf` and normalized hardcoded Persian digits in `i18n.rs` so Persian shaping stays intact while all numerals display in English (`0-9`).

### Bug Fixes
- **Proxy Disconnect / Mode-Switch Race Conditions**: Prevented silent swallowing of `set_system_proxy_mode("clear")` errors, waited for the core to stop before reconnecting/switching modes (`wait_for_stop`), rolled back proxy mode when startup fails or times out, and cleared system proxy + `OwnProxy` on app exit (`stop_if_owned` / `on_exit`).
- **Settings Empty-View Layout Bug**: Fixed unbounded `ui.with_layout` calls in Settings header/sub-tabs/toggle rows that consumed vertical height and hid scrollable content in `egui`.
- **Updater Polishing**: Only show "Open GitHub Release" when a newer release exists (`has_update == true`), and only show "Pull & Rebuild" on Linux source installs (`can_pull_and_rebuild()`).
- **RTL Close Dialog Wrapping**: Split `close_prompt_msg` into explicit centered lines to prevent reversed Persian line order in `egui`.

## [v1.0.4] - 2026-12-26
- Optimistic UI updates with automatic rollback and error reporting for network mode, location selection, and account management.
- Capability guards for `TUN` and `System Proxy` modes before switching.
- Account priority reordering (`▲` / `▼`) and status/unlimited quota display in VPN Settings.
- Cross-platform release updater in About tab (GitHub Releases API check for prebuilt/Windows installs, git pull+rebuild for Linux source installs).
- OS-aware missing core binary messages, cleaned flag asset lookup, and reduced compiler warnings.
- Added bilingual `README.md` / `README.en.md`, `ROADMAP.md`, `CONTRIBUTING.md`, `FUNDING.yml`, and GitHub issue/PR templates.

## [v1.0.3] - 2026-12-20
- Complete sign-in verification code & email link polling in `browser_signin`.
- Submit verification code directly on Enter key press.
- Ignore `.devpilot` workspace directory in `.gitignore`.

## [v1.0.2] - 2026-12-19
- Added Windows `x86_64` support and multi-platform GitHub Actions release workflow (`release.yml`).
- Automated packaging for Linux (`.tar.gz`) and Windows (`.zip`) on tag push.

## [v1.0.1] - 2026-12-19
- Required user email in sign-in flow and fixed account deletion, CAPTCHA handling, and browser sign-in.
- Added Donito donation link and button in the About tab.
- Added Persian `README.md`, MIT `LICENSE`, acknowledgments, and Firefox VPN core documentation.
