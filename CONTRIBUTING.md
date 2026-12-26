# Contributing to Mehran Unlocker

Thank you for your interest in contributing to **Mehran Unlocker**!

## Prerequisites

- **Rust & Cargo** (stable toolchain)
- **Linux GUI build dependencies** (Ubuntu/Debian):
  ```bash
  sudo apt-get update
  sudo apt-get install -y \
    libgtk-3-dev \
    libxcb-render0-dev \
    libxcb-shape0-dev \
    libxcb-xfixes0-dev \
    libxkbcommon-dev \
    libssl-dev \
    pkg-config
  ```

## Building & Testing

```bash
# Clone the repository
git clone https://github.com/mehranbagvand/mehran-unlocker.git
cd mehran-unlocker

# Run unit tests
cargo test -- --skip cdp_extracts_fxa_from_local_storage

# Build release binary
cargo build --release
```

## Pull Request Guidelines

1. Keep changes focused and well-scoped.
2. Ensure `cargo test -- --skip cdp_extracts_fxa_from_local_storage` passes.
3. Verify UI changes in both **Persian (RTL)** and **English (LTR)** modes.
4. Do not commit secrets, credentials, or personal `.env` files.
5. Open a Pull Request using the repository PR template.
