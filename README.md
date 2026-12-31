# Adaptive

**Adaptive** is a Windows-only desktop customization and contextual workspace companion built with **Tauri 2**, **React + TypeScript**, and **Rust + SQLite**.

## Default Workspaces

- **Productivity** — Apps, Time, Pomodoro, Greetings
- **Development** — Apps, Time, Eye Reminder, Greetings
- **Study** — Apps, Exam Timer, Stopwatch, Recent Docs
- **Gaming** — Games, Achievements, Controllers

## Development

```powershell
npm.cmd install
npm.cmd run tauri dev
```

## Verification Commands

```powershell
npm.cmd run typecheck
npm.cmd run lint
cargo check --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml
```
