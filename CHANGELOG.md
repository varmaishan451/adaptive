# Changelog

All notable changes to **Adaptive** will be documented in this file.

## [0.1.0] - 2027-01-01

### Added
- **Contextual Workspace Switcher:** Minimal dark Windows 10/11 desktop companion with 4 pre-seeded workspaces (**Productivity**, **Development**, **Study**, **Gaming**) and keyboard navigation (`Arrow` keys, `Enter`, `1`–`9` quick select, `Escape`).
- **Workspace CRUD & Customization:** Create, rename, edit icon/accent/wallpaper, and delete workspaces with automatic fallback and SQLite persistence (`%APPDATA%\com.adaptive.desktop\adaptive.db`).
- **Native Windows Integration:** Per-workspace desktop wallpaper switching (`SystemParametersInfoW`), Windows login autostart toggle (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run\Adaptive`), and persistent floating desktop launcher icon (`#launcher`).
- **Desktop Widget Window Host & 11 Built-In Widgets:**
  - *Productivity:* Apps, Time (`clock`), Pomodoro, Greetings
  - *Development:* Apps, Time (`clock`), 20-20-20 Eye Reminder, Greetings
  - *Study:* Apps, Exam Timer, Stopwatch, Recent Docs
  - *Gaming:* Games (with read-only local Steam library scan), Achievements (optional Steam Web API), Controllers (XInput Player 1–4 status)
- **Per-Workspace Widget Management:** Add/remove widgets, toggle visibility, reset layout grid, and persist dragged positions and per-widget configs.
- **Third-Party `.adwidget` Package System:** ZIP archive validation (zip-slip and size checks), manifest permissions declaration, install/uninstall management, and sandboxed `<iframe sandbox="allow-scripts">` rendering.
