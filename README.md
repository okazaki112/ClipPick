<div align="center">

# ClipPick · 拾零

**A keyboard-first clipboard tool built with Rust and CPUI. Global hotkey, instant panel, paste directly into whatever you're using — no mouse, no cloud, no bloat.**

[![Version](https://img.shields.io/badge/version-0.0.1-14B8A6)](CHANGELOG.md)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%2019045%2B%20%2F%2011-lightgrey)](#download)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.89%2B-orange)](https://www.rust-lang.org/)
[![Stars](https://img.shields.io/github/stars/okazaki112/ClipPick?style=flat&color=14B8A6)](https://github.com/okazaki112/ClipPick/stargazers)

English | [简体中文](./README.zh-CN.md)

</div>

> **New in 0.0.1 — a complete rework.** ClipPick is no longer a window you click. It lives in the background, wakes on a hotkey, and pastes straight into your current app.

## The workflow

```
Copy anything  →  Ctrl+Shift+X  →  Ctrl+↓ to pick  →  Ctrl+Enter
                                                        │
                              text lands in the app you were already using
```

No window switching. No right-click-copy-then-paste dance. Your hands never leave the keyboard.

## Why ClipPick

- **Keyboard-first** — modeled after Raycast and Maccy. Search, select and paste without touching the mouse.
- **Direct paste** — writes the entry to your clipboard, restores focus to your app, then simulates `Ctrl+V` (Win32 `SendInput`). The text lands where you were typing.
- **Lives in the tray** — runs in the background with no window. Right-click the tray icon for panel / settings / quit.
- **Tiny and native** — pure Rust + CPUI, pure-CPU rasterization, no WebView, no account, no cloud. A single small binary.
- **Live history** — the panel refreshes automatically as you copy new text; the newest entry is always `Ctrl+1`.

## Features

| Feature | Description |
|---|---|
| Global hotkey | `Ctrl+Shift+X` shows / hides the floating panel from anywhere |
| Quick paste 1–9 | `Ctrl+1`…`Ctrl+9` pastes the Nth entry instantly |
| Keyboard navigation | `Ctrl+↑/↓` to select, `Ctrl+Enter` to paste, `Ctrl+Esc` to dismiss |
| Live panel | Borderless, always-on-top, auto-refreshing; draggable by its title bar |
| System tray | Left-click to open the panel; right-click menu for panel / settings / quit |
| Automatic history | Every distinct copy is recorded, de-duplicated, newest first |
| Privacy ignore | Skip sensitive content by keyword (`password`, `密码`, `token`, `密钥` by default) |
| Pause / resume | Temporarily stop recording from the tray or settings |
| Capacity control | 50 / 200 / 500 / 1000 entries |
| Persistence | Save / load history to a local file; export as readable text |
| Appearance | Light / dark theme and three text scales |

## Download

Grab a Windows x64 build from [Releases](https://github.com/okazaki112/ClipPick/releases/latest):

- **`clip-pick-windows-x64.exe`** — standalone binary, no install needed
- **`clip-pick-portable-windows-x64.zip`** — binary + docs + license
- **`clip-pick-setup-windows-x64.exe`** — NSIS installer (Chinese UI)

## Getting started

1. Run the executable. A floating panel appears automatically on first launch.
2. Copy a few pieces of text — the panel refreshes and the newest shows as `Ctrl+1`.
3. Press `Ctrl+Shift+X` to hide, again to show. Use `Ctrl+1~9` for direct paste, or `Ctrl+↓` + `Ctrl+Enter`.
4. Find **拾零 ClipPick** in the system tray: left-click opens the panel, right-click opens the menu.

> The app has no main window by design. Settings live in the tray menu → **设置…**.

## Build from source

Requires Rust 1.89+ (edition 2024), on Windows:

```bash
cargo build --release
cargo test
```

The release binary is `target/release/clip-pick.exe`. Builds and snapshots are produced in CI via GitHub Actions.

## Architecture

| Module | Role |
|---|---|
| `main.rs` | App state, background residency (`run_in_background`), hotkey/tray event dispatch |
| `hotkey.rs` | Global hotkey registration (`global-hotkey`) + event channel |
| `tray.rs` | System tray icon and context menu (`tray-icon` + `muda`) |
| `panel.rs` | The floating quick-paste panel + Win32 `SendInput` direct-paste |
| `settings.rs` | The settings window (the only "main" window) |
| `model.rs` | Pure data layer: history, de-dup, filter, sort — no UI/IO dependency |
| `storage.rs` | Local save/load (`CP2` format) and readable export |
| `theme.rs` | Aurora Teal design tokens |

## License

MIT — see [LICENSE](LICENSE).
