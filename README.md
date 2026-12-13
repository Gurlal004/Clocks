# Clocks

A minimalist, pure-Rust floating desktop world-clock widget.

## Quick Controls
- **Move any clock**: Click and drag any clock tile anywhere on your screen.
- **Hover over a clock**: Reveals three buttons on that tile:
  - **`+`** — Search any city or country (or pick from **Recents**) to add a clock.
  - **`⚙`** — Toggle **24h / 12h**, customize **Day / Night** colors, **Always on top**, or **Quit**.
  - **`×`** — Remove that clock.
- **Show / Hide all clocks**: Press **`Ctrl + Shift + Space`** (or click the system tray icon).

---

## Option 1 — Download & Run (No Rust Required)

### Windows
1. Download **`Clocks.exe`** from **Releases → Latest Build** on GitHub (or double-click `Clocks.exe` / `run_clocks.bat` if you already have the folder).
2. If Windows SmartScreen appears, click **More info → Run anyway**.

### macOS
1. Open the GitHub repository's **Releases** page (on the right sidebar) and download **`Clocks-macOS`** from **Latest Build**.
2. Open **Terminal** and run these one-time setup commands:
   ```bash
   cd ~/Downloads
   chmod +x Clocks-macOS
   xattr -d com.apple.quarantine Clocks-macOS
   ./Clocks-macOS
   ```
   *(If macOS didn't quarantine the file, `xattr` may say "No such xattr"—that's fine, just continue with `./Clocks-macOS`.)*
3. After this one-time setup, you can double-click **`Clocks-macOS`** anytime to open it.

---

## Option 2 — Clone & Build from Source

### 1. Install Rust
- **macOS / Linux**:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  source "$HOME/.cargo/env"
  ```
  *(Or restart your Terminal after installing.)*
- **Windows**: Download and run `rustup-init.exe` from https://rustup.rs.

### 2. Clone the Repository & Run
```bash
git clone <your-repo-url>
cd Clocks
cargo run --release
```
*(Or run `cargo build --release` to compile without launching immediately.)*
