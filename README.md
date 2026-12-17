<p align="center">
  <a href="https://github.com/scorpionlegend/sparkpc-antivirus/releases/latest">
    <img src="docs/assets/banner.svg" alt="SparkPC Antivirus" width="100%">
  </a>
</p>

<h1 align="center">SparkPC Antivirus</h1>

<p align="center">
  <strong>Big protection, small footprint.</strong><br>
  Scans, shields, firewall, privacy and cleanup &mdash; one native window, no browser inside.
</p>

<p align="center">
  <a href="https://github.com/scorpionlegend/sparkpc-antivirus/releases/latest">
    <img src="https://img.shields.io/badge/Download_for_free-Windows_%7C_macOS_%7C_Linux-2fbf71?style=for-the-badge" alt="Download for free">
  </a>
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Built_with-Rust_%2B_egui-2a303b" alt="Rust + egui">
  <img src="https://img.shields.io/badge/Platforms-Windows_%7C_macOS_%7C_Linux-2a303b" alt="Windows, macOS, Linux">
  <img src="https://img.shields.io/badge/License-MIT-2a303b" alt="MIT license">
  <img src="https://img.shields.io/badge/Account-not_required-2a303b" alt="No account required">
</p>

> [!WARNING]
> **SparkPC - Antivirus is not fully operational yet.** Some features are still
> demonstrations rather than implementations that do what they promise: the registry and
> cookie findings, the Software and Driver updaters, firewall rules and the privacy tools
> (VPN, Webcam Shield, Password Protection, AntiTrack). The scanner is a small signature
> engine, not a full antivirus - see [What this is (and isn't)](#what-this-is-and-isnt).

---

## A calmer antivirus, in one window

![SparkPC Antivirus overview](shots/overview.png)

SparkPC brings the whole antivirus workspace into a single, fast, native app: a protection
dashboard, on-demand scans with live progress, real-time shields, a firewall, privacy tools,
performance cleanup, quarantine, notifications and settings. It is written in pure Rust on
egui/eframe &mdash; no Electron, no web view, no account.

Hit **Smart Scan** on the overview to check the machine, or open any protection area to see
its shields and their state.

## What it does

### Check everything, quickly

- **Smart Scan** &mdash; a six-stage scan through running programs, startup items, browser
  habits, vulnerable settings and junk. The progress bar and stage are driven by the real
  file engine, so the scan ends when the files are actually read.
- **A real file engine** &mdash; scans read actual files (the selected folder for a custom
  scan, your home folder otherwise) in the background and flag the EICAR test file and
  known-bad SHA-256 hashes. No heuristics, no definitions: it is not a full antivirus.
- **Real definition updates** &mdash; "Check for updates" downloads `signatures.json` from
  this repository over HTTPS, installs the new hashes and caches them for the next run.
- **In-app app updates** &mdash; the update card finds the newest release, downloads it with
  a progress bar and swaps it in place: on Windows the app restarts into the new build,
  elsewhere the package lands in your Downloads folder.
- **Full Scan** &mdash; sweeps every area the scanner knows about.
- **Custom Scan** &mdash; pick exactly the folders and drives you want.
- **Broken shortcut check** &mdash; reads the .lnk files on your Desktop and Start Menu (and
  dangling symlinks elsewhere) and can move the broken ones to Quarantine.
- **Browser add-on check** &mdash; lists the Chromium extensions that ask for broad access
  (cookies, history, every page, the browser itself) and explains each permission. Removal
  asks first and moves the extension to Quarantine, so it can be undone.
- **Scan history** &mdash; what ran, when, and what it found.

### Watch your back in real time

- **Real-time File Shield** &mdash; while it is on, it watches your Downloads,
  Desktop and temp folders and moves anything matching a signature to
  Quarantine the moment it appears.
- **Twelve protection shields** &mdash; each with its own switch, its settings key and a
  clear reason (and a fix) when something is turned off.
- **Firewall** &mdash; on/off, network profile (Public / Private / Domain), ask mode, per-app
  rules and an Internet Lock.
- **Protection areas** &mdash; Computer, Web &amp; Email, Hacker Attacks and Personal Data,
  each with its own page of shield cards.

### Keep private things private

- **Webcam Shield** &mdash; nothing sees through your camera uninvited.
- **Sensitive Data Shield** &mdash; keeps an eye on the files that matter.
- **Password Protection**, **AntiTrack** and the **VPN** card.

### Keep the machine fast

- **Startup apps** &mdash; the real list of what opens when you sign in (Windows Run key and
  Startup folder, `~/.config/autostart` on Linux, LaunchAgents on macOS), each with a switch;
  turning one off is reversible.
- **Junk Cleaner** &mdash; clears junk by category, with the size of each shown first.
- **Software Updater** &mdash; keeps the programs you use current.
- **Driver Updater** &mdash; finds and installs driver updates.

### Deal with what was found

- **Quarantine** &mdash; resolving a threat really moves the file into a held folder;
  restore it or delete it for good from the Quarantine page.
- **Notifications** &mdash; findings, updates and reminders in one place.

### Make it yours

- **Settings** &mdash; light or dark theme, the scan scheduler, update mode and more;
  your settings, shields and firewall state are remembered between runs, and
  "Start with Windows" really registers the app at sign-in.
- **Custom titlebar** &mdash; the app draws its own window chrome, and the icon is drawn
  procedurally in code.

## Take a look

| | |
|---|---|
| ![Scan Center](shots/scans.png) | ![Protection](shots/protection.png) |
| ![Smart Scan running](shots/scan-running.png) | ![Settings](shots/settings.png) |
| ![Firewall](shots/firewall.png) | ![Privacy](shots/privacy.png) |

## Download

Grab the app from the
[latest release](https://github.com/scorpionlegend/sparkpc-antivirus/releases/latest):

| Platform | Packages |
|---|---|
| Windows 10 / 11 (64-bit) | `SparkPC-Antivirus-windows-x64.exe` (portable) &middot; `SparkPC-Antivirus-windows-x64-setup.exe` (installer) &middot; `SparkPC-Antivirus-windows-x64.msi` |
| macOS | `SparkPC-Antivirus-macos.dmg` &middot; `SparkPC-Antivirus-macos.pkg` &middot; `SparkPC-Antivirus-macos.tar.gz` |
| Debian / Ubuntu | `SparkPC-Antivirus-linux-x64.deb` |
| Fedora / RHEL / openSUSE | `SparkPC-Antivirus-linux-x64.rpm` |
| Any Linux (portable) | `SparkPC-Antivirus-linux-x64.AppImage` &middot; `SparkPC-Antivirus-linux-x64.tar.gz` |
| Flatpak | `SparkPC-Antivirus-linux-x64.flatpak` |

Release packages for every platform are built by GitHub Actions on `v*` tags.

The executables are unsigned, so Windows SmartScreen may warn: choose **More info
&rarr; Run anyway**. On macOS, right-click the app and choose **Open** the first time.

## System requirements

- **Windows** 10 or later (64-bit), **macOS** 11 or later, or a 64-bit **Linux** desktop
- A desktop session with OpenGL support (the window is drawn with glow via eframe)

## Build from source

Requires a recent stable Rust toolchain.

```sh
cargo run --release     # build and run
cargo test --release    # run the test suite
cargo build --release   # optimized build
```

On Windows the build script embeds the app icon into the executable; on the other platforms
the icon is only set on the window at runtime. On Linux, install the usual windowing
development packages if the build asks for them (the list is in
`.github/workflows/ci.yml`).

Useful flags:

- `--page <name>` &mdash; start on a page (`Overview`, `Scans`, `Protection`, `Computer`,
  `Web & Email`, `Hacker Attacks`, `Personal Data`, `Firewall`, `Privacy`, `Performance`,
  `Quarantine`, `Notifications`, `Settings`).
- `--screenshot <file.png>` &mdash; draw a fixed number of frames, save a picture of the
  window and exit.

## Private by design

- No account, no ads, no telemetry &mdash; the only network calls are the definition
  update and the release check you ask for, both over HTTPS.
- No image assets: the icon, the brand mark and every glyph are drawn in code.
- Everything else lives in the local process &mdash; nothing is uploaded anywhere.

## What this is (and isn't)

This is a UI and behaviour rebuild made for learning and fun, with a small real scan
engine on top: it walks actual files and detects the EICAR test file and a short list of
known-bad SHA-256 hashes. It has no heuristics, no cloud lookups and no malware
definitions &mdash; do not rely on it for real protection. The junk finding is tied to the
real junk list of the Performance page, the startup finding to the real startup entries, the
shortcut finding to a real check of the Desktop and Start Menu, and the add-on finding to the
extensions installed in your Chromium browsers; the registry and cookie items are demo data
that only clear from the list.

Not affiliated with AVG or Gen Digital. No AVG artwork or wording is used; the interface is
original work inspired by the product category.

## License

[MIT](LICENSE) &mdash; use it, read it, change it.
