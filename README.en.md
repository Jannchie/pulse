<p align="center">
  <img src="docs/icon.png" width="96" alt="Pulse">
  <h1 align="center">Pulse</h1>
  <p align="center">
    <a href="https://github.com/Jannchie/pulse/actions/workflows/ci.yml"><img src="https://github.com/Jannchie/pulse/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
    <a href="https://harl.jannchie.com/u/jannchie?project=pulse"><img src="https://harl.jannchie.com/badge/jannchie/tokens.svg?project=pulse&amp;range=all" alt="Harness Tokens"></a>
    <a href="https://harl.jannchie.com/u/jannchie?project=pulse"><img src="https://harl.jannchie.com/badge/jannchie/cost.svg?project=pulse&amp;range=all" alt="Harness Cost"></a>
    <a href="https://harl.jannchie.com/u/jannchie?project=pulse"><img src="https://harl.jannchie.com/badge/jannchie/hours.svg?project=pulse&amp;range=all" alt="Harness Time"></a>
  </p>
  <p align="center"><a href="README.md">中文</a> · English · <a href="README.ja.md">日本語</a></p>
  <img src="docs/screenshot.en.png" alt="Pulse performance page">
</p>

Pulse is a replacement for the Windows Task Manager, written natively in Rust with egui. It is available as an installer and as a portable single executable. The interface is available in English, Simplified Chinese and Japanese; it follows the Windows display language by default and can be changed under Settings → Appearance.

Compared with the built-in Task Manager:

- Closing the window keeps Pulse running in the notification area; click the icon to reopen it. It can start in the notification area at sign-in (turned on as administrator, it uses a scheduled task with highest privileges, so there is no UAC prompt). Launching Pulse again brings up the running window.
- The Activity page records how long each program is in the foreground and how much of that time you were typing (time away for over 5 minutes and a locked screen are not counted). View it by day, week, month, year or all time, over the past 24 hours, 7, 30 or 365 days, or for any range picked on a calendar, with a heatmap of the past year. Programs are sorted into games, development, productivity, creative, communication, browsing, media and system tools, and clicking a category shows only that category (for example, how long you played each game). Games are recognized from the Windows Game Bar list of known games, Steam / Epic / GOG library folders and game engine files next to the exe; other categories come from a list of well-known apps. Click the category tag next to a program (or right-click it) to change its category; your choices are saved in `%APPDATA%\Pulse\categories.ini`. Network traffic per program (downloaded and uploaded, requires running as administrator) is listed below the apps. Overall resource usage and the busiest processes are also recorded every minute. Data stays on this PC (`%LOCALAPPDATA%\Pulse\history.db`).
- Search covers process names, descriptions, command lines and paths, with fuzzy matching, typo tolerance and `:port` lookup.
- Per-process GPU usage and VRAM, network traffic, listening ports and CPU time.
- Tells same-named processes apart: node.exe shows as "vite · project" or "pnpm dev · project", and likewise for Python, Java and .NET; child processes of Chrome, Edge, VS Code and other Chromium apps are labeled as renderer, GPU process or network service; vmmemWSL shows the running WSL distributions.
- The performance page shows NVMe health (remaining life, power-on hours, data written), memory modules and performance/efficiency cores. On the CPU page you can switch the power plan and power mode, turn turbo boost on or off and cap the maximum speed, without administrator rights.
- Near-zero CPU while idle: the window repaints only when data or input changes.

## Install

Download one of the following from [Releases](https://github.com/Jannchie/pulse/releases). Requires Windows 10 or 11 (x64).

- **Installer (recommended)**: `pulse-<version>-windows-x64-setup.exe` installs Pulse for all users to `C:\Program Files\Pulse` and adds a Start menu shortcut. It can be uninstalled from Settings → Apps.
- **Portable**: `pulse-<version>-windows-x64.exe` runs directly and writes no installation data.

Pulse checks for a new version at startup and once a day and shows a notice in the title bar; updates are downloaded, verified and installed only after you confirm. Automatic checks can be turned off under Settings → General.

## Quick start

```powershell
pulse.exe :5173        # opens with the process listening on port 5173 selected by the filter
```

Command-line arguments become the initial search. Right-click a process to end, suspend, change priority or affinity, create a dump file or open its location. Under "Apply at every launch" in the same menu, check priority, affinity or efficiency mode and Pulse will set it every time that program starts (Pulse needs to be running, for example in the notification area). Manage these in Settings.

## Common tasks

- **Find what holds a port**: search `:8080`, or enable "Listening ports" in the toolbar.
- **Find what holds a file**: paste a file or folder path into the search box, or click "File locks" in the toolbar and choose a file. Only the processes using it remain (open files, loaded DLLs, or a working directory inside the folder), and you can end them from there.
- **Combine terms**: space-separated terms must all match; `!chrome` excludes, `^node` matches a prefix, `'vite` matches exactly.
- **End a process tree**: right-click a process and choose "End process tree"; children are ended before the parent.
- **Replace Ctrl+Shift+Esc**: enable "Replace Task Manager" under Settings → System; Windows then launches Pulse whenever Task Manager is requested.

These features require running as administrator (the toolbar offers "Restart as admin"): per-process network statistics, modified/standby memory, ending system processes, starting and stopping services, editing startup items for all users, and replacing Task Manager.

## Build from source

Requires Rust 1.88 or later and the MSVC toolchain (used to compile the executable's icon resource).

```powershell
cargo build --release   # output: target\release\pulse.exe
```

To publish a release, bump the version in `pulse/Cargo.toml` and push a matching tag (for example `v0.2.0`); CI builds it and creates the release.

## License

[MIT](LICENSE). You may use, modify and distribute it freely, including commercially, as long as the copyright and license notice are kept. The [nucleo-matcher](https://crates.io/crates/nucleo-matcher) dependency is licensed under MPL-2.0; its source code is available on crates.io.
