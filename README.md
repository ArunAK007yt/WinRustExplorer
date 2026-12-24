<div align="center">

# WinRust Explorer

**A fast, lightweight, glassmorphic Windows File Explorer written in pure Rust.**

[![Latest Release](https://img.shields.io/github/v/release/ArunAK007yt/WinRustExplorer?style=for-the-badge&color=2CD6D6)](https://github.com/ArunAK007yt/WinRustExplorer/releases/latest)
[![Platform](https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-0078D4?style=for-the-badge)](https://github.com/ArunAK007yt/WinRustExplorer/releases/latest)
[![Pure Rust](https://img.shields.io/badge/Built%20with-Rust-B7410E?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)

### [⬇ Download WinRustExplorer-Setup.exe (1.73 MB)](https://github.com/ArunAK007yt/WinRustExplorer/releases/download/v1.0.0/WinRustExplorer-Setup.exe)

![WinRust Explorer Glassmorphism UI](preview.jpg)

</div>

## Features

- **Native Glassmorphism UI** — Hardware-accelerated DWM blur-behind (`ACCENT_ENABLE_BLURBEHIND`) with a dark frosted tint, crisp typography, and smooth zero-lag window dragging on both Windows 10 and Windows 11.
- **Built-in `Win+E` Redirect** — Lightweight pure-Rust `winrust-hotkey.exe` (`0%` idle CPU, event-driven `WH_KEYBOARD_LL` hook) redirects `Win+E` to WinRust Explorer without removing or modifying Windows Explorer.
- **Single-File Installer** — Everything is packed into a tiny `1.73 MB` standalone pure-Rust installer (`WinRustExplorer-Setup.exe`) with one-click **Install**, **Launch**, and **Uninstall**.
- **Tiny & Fast** — Native Win32 binaries, no Electron, no .NET, no webview overhead.
- **Safe & Reversible** — Installs cleanly into `%LOCALAPPDATA%\WinRustExplorer` and leaves system files untouched.

## What's Included

| File | Description |
|---|---|
| `rust-explorer.exe` | Glassmorphic pure-Rust File Explorer (`oxid` Liquid Glass style) |
| `winrust-hotkey.exe` | Always-on `Win+E` background interceptor (`0%` idle CPU) |

## Install

1. Download [WinRustExplorer-Setup.exe](https://github.com/ArunAK007yt/WinRustExplorer/releases/download/v1.0.0/WinRustExplorer-Setup.exe).
2. Run it and click **Install Explorer**.
3. It installs to `%LOCALAPPDATA%\WinRustExplorer`, sets the `oxid` glass theme, creates Start Menu and Startup shortcuts, and launches immediately.
4. Press **Win+E** anytime to open WinRust Explorer.

## Uninstall

Open `WinRustExplorer-Setup.exe` and click **Uninstall** to stop the processes and remove the installed files and shortcuts cleanly.

## Credits

- Based on [WinRust](https://github.com/Lemxy/WinRust) by Lemxy (MIT / Apache-2.0).
- Designed to pair seamlessly alongside [PixelPerch](https://github.com/Rover1218/PixelPerch).
