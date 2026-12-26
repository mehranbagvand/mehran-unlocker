# Changelog

All notable changes to **Mehran Unlocker** are documented in this file.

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
