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

## Running on Windows
1. Double-click **`Clocks.exe`** (or **`run_clocks.bat`**).
2. If Windows SmartScreen pops up, click **More info → Run anyway**.

---

## Running on macOS
1. Install Rust (one-time) if you don't have it:
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
2. Open **Terminal** inside the `Clocks` folder and run:
   ```bash
   cargo run --release
   ```
