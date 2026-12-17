<div align="center">

# SparkPC - Antivirus

**A native antivirus suite for the desktop - written in pure Rust with egui.**

![Rust](https://img.shields.io/badge/Rust-2021-000000?logo=rust&logoColor=white)
![egui](https://img.shields.io/badge/GUI-egui%20%2F%20eframe-1f6feb)
![Platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-4c8bf5)
![License](https://img.shields.io/badge/license-MIT-2ea043)

<img src="shots/overview.png" alt="The SparkPC overview screen" width="820">

</div>

SparkPC re-creates the experience of a modern antivirus suite - the layout and
feature set were studied from AVG Internet Security - as a single, fast, native
desktop app: a protection dashboard, on-demand scans with live progress and
results, real-time shields, a firewall, privacy tools, performance cleanup,
quarantine, notifications and settings.

> **Note:** this is a UI/behaviour rebuild. The scanner is simulated and does
> **not** detect real malware.

## Features

- **Overview** - protection score, the four protection areas (Computer,
  Web & Email, Hacker Attacks, Personal Data), an up-to-date strip and
  quick-launch scan cards.
- **Scan Center** - Smart Scan (six stages), Full Scan and Custom Scan with
  per-stage progress, findings, resolve/quarantine actions and history.
- **Protection** - twelve shields plus the firewall, each with its own switch.
- **Firewall** - on/off, network profile (Public / Private / Domain), ask mode
  and per-app rules.
- **Privacy** - VPN card, Webcam Shield, Sensitive Data Shield, Password
  Protection and AntiTrack.
- **Performance** - junk cleanup by category, Software Updater and Driver
  Updater.
- **Quarantine** - restore or delete held files.
- **Notifications & Settings** - including a light theme and the scan
  scheduler.
- **Native window chrome** - the app draws its own titlebar; the icon is drawn
  procedurally (no image assets ship with the app) and is embedded into the
  Windows executable at build time.

## Screenshots

| Scans | Protection |
| --- | --- |
| <img src="shots/scans.png" alt="Scan Center"> | <img src="shots/protection.png" alt="Protection shields"> |

| Scan in progress | Settings |
| --- | --- |
| <img src="shots/scan-running.png" alt="Smart Scan running"> | <img src="shots/settings.png" alt="Settings"> |

## Build and run

```powershell
cargo build --release
cargo run --release
```

Requirements: a recent Rust toolchain and a desktop OS. Windows, macOS and
Linux are supported - on Windows the build script embeds the app icon into the
executable; elsewhere the icon is only set on the window at runtime. The first
build downloads the eframe/egui crates.

### Command-line options

- `--screenshot <file.png>` - open the window without taking focus (behind
  other windows on Windows), draw a fixed number of frames, save a picture of
  the window and exit.
- `--page <name>` - start on a page: `Overview`, `Scans`, `Protection`,
  `Computer`, `Web & Email`, `Hacker Attacks`, `Personal Data`, `Firewall`,
  `Privacy`, `Performance`, `Quarantine`, `Notifications` or `Settings`.

## Project layout

```
src/main.rs         entry point, window setup and CLI flags
src/app.rs          app state, routing, titlebar and sidebar
src/pages.rs        every screen of the app
src/model.rs        shields, scans, threats, settings and their data
src/theme.rs        palette, typography, widgets and the vector brand mark
src/icon_raster.rs  the icon, drawn procedurally to RGBA pixels
build.rs            embeds the icon and metadata into the Windows executable
```

## Disclaimer

This project is not affiliated with AVG or Gen Digital. No AVG artwork or
wording is included; the interface is original work inspired by the product
category. The scanner is simulated - do not rely on it for real protection.

## License

MIT - see [LICENSE](LICENSE).
