# Adaptive

**Adaptive** is a Windows-only desktop customization and contextual workspace companion built with **Tauri 2**, **React + TypeScript**, and **Rust + SQLite**. Instead of booting into the same static desktop every day, Adaptive lets you switch between tailored environments—each with its own wallpaper and independent desktop widgets.

---

## Features in v0.1.0

- **4 Default Workspaces:**
  - **Productivity** — Apps, Time, Pomodoro, Greetings
  - **Development** — Apps, Time, 20-20-20 Eye Reminder, Greetings
  - **Study** — Apps, Exam Timer, Stopwatch, Recent Docs
  - **Gaming** — Games (local Steam library discovery + custom shortcuts), Achievements (optional Steam Web API), Controllers (XInput Player 1–4)
- **Full Workspace Management:** Create, edit (name, icon, accent dot, wallpaper), switch (`1`–`9` or `Arrow` keys + `Enter`), and delete workspaces.
- **Native Windows Integration:**
  - Automatic per-workspace Windows desktop wallpaper switching (`SystemParametersInfoW`)
  - Optional launch on Windows startup (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`)
  - Persistent draggable **Adaptive** desktop launcher icon (`46×46`) and bottom-layered desktop widgets (`WS_EX_TOOLWINDOW`)
- **Widget Manager & Custom `.adwidget` Packages:** Assign/remove built-in or third-party widgets per workspace, toggle visibility, reset positions, and install standalone `.adwidget` ZIP packages rendered inside a sandboxed `<iframe>` (`allow-scripts`, no `window.__TAURI__` access).

---

## Download & Install (Windows 10/11 x64)

1. Download the `Adaptive_0.1.0_x64-setup.exe` (NSIS) or `Adaptive_0.1.0_x64_en-US.msi` installer from the [GitHub Releases](../../releases) page.
2. Run the installer.
   > **SmartScreen Notice:** The `v0.1.0` installer is currently **unsigned**, so Windows Defender SmartScreen may display *"Windows protected your PC"*. Click **More info** → **Run anyway** to continue.
3. Requires Microsoft Edge WebView2 Runtime (automatically downloaded by the installer if not already present).

---

## Known Limitations & Roadmap

- **Windows-only (`x64`):** Built specifically for Windows 10/11 desktop integration.
- **Unsigned binary (`v0.1.0`):** Code signing and auto-updater integration are planned for future releases.
- **Third-party `.adwidget` permissions:** Currently restricted to read-only `postMessage` workspace context inside a sandboxed `<iframe>`; granular bridge APIs for declared permissions will expand in upcoming versions.
- **Desktop Z-ordering:** Uses `WS_EX_TOOLWINDOW` + `HWND_BOTTOM` rather than `WorkerW` embedding for reliability across Windows 10/11 builds (clicking **Win+D** minimizes desktop widgets along with normal windows; click the taskbar or **Adaptive** launcher to restore).

---

## Development Setup

### Prerequisites
- Windows 10/11 (`x64`) with Visual Studio Build Tools 2022 (MSVC C++ + Windows 10/11 SDK)
- Rust (`stable-x86_64-pc-windows-msvc`), Node.js LTS, and WebView2 Runtime

### Commands

```powershell
# Install frontend dependencies
npm.cmd install

# Run in development mode
npm.cmd run tauri dev

# Verify TypeScript, ESLint, and Rust tests
npm.cmd run typecheck
npm.cmd run lint
cargo test --manifest-path src-tauri/Cargo.toml

# Build production Windows installers (NSIS + MSI)
npm.cmd run tauri build
```

## License

[MIT](LICENSE)
