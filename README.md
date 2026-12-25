# Sikim Taskbar

**A tiny Windows utility that toggles taskbar visibility when you launch it.**

Sikim Taskbar does one job: run the executable once to hide the Windows taskbar, then launch it again to show it. It has no graphical interface, does not stay running in the background, and is written in Rust using the native Win32 API.

## Features

- **Simple toggle:** each launch switches the primary Windows taskbar between hidden and visible.
- **No console window:** release builds use the Windows GUI subsystem.
- **No background process:** the application exits immediately after requesting the visibility change.
- **No third-party Rust dependencies:** uses direct Win32 API calls.
- **Small release build:** optimized for size with link-time optimization and symbol stripping.
- **Open source:** distributed under the GNU General Public License v3.0.

## Usage

1. Download `sikim-taskbar.exe` from [Releases](https://github.com/griffin20244/Sikim-Taskbar/releases).
2. Double-click the executable. If the taskbar is visible, Sikim Taskbar hides it.
3. Launch the executable again to show the taskbar.

You can keep the executable anywhere that is convenient, such as your Desktop or a shortcuts folder.

> **Note:** Sikim Taskbar toggles the primary Windows taskbar (`Shell_TrayWnd`). Windows shell behavior and multi-monitor configurations may affect taskbar visibility.

## Compatibility

- **Operating system:** Windows
- **Architecture:** x86-64 (x64)
- **Runtime:** no separate Rust runtime installation is required for the compiled executable

## Build from source

### Requirements

- Windows 10 or Windows 11
- [Rust](https://www.rust-lang.org/tools/install) with the MSVC toolchain
- Cargo (installed with Rust)

### Clone

```powershell
git clone https://github.com/griffin20244/Sikim-Taskbar.git
cd Sikim-Taskbar
```

### Build

```powershell
cargo build --release
```

The executable is created at:

```text
target\release\sikim-taskbar.exe
```

The release profile is configured to optimize for a compact binary. The console window is disabled in release builds.

## Project structure

```text
Sikim-Taskbar/
├── src/
│   └── main.rs
├── Cargo.toml
├── LICENSE
└── README.md
```

## How it works

Sikim Taskbar locates the primary taskbar window using the Win32 `FindWindowW` function. It checks the window's current visibility with `IsWindowVisible`, then calls `ShowWindow` with either `SW_HIDE` or `SW_SHOW`.

The process then exits. Because the current visibility is checked each time the executable starts, no persistent process or saved toggle state is needed.

## Contributing

Bug reports and focused improvements are welcome. Before opening a pull request, please:

1. Describe the behavior you are changing.
2. Keep the application minimal and dependency-free where practical.
3. Build the release target with `cargo build --release`.
4. Include clear steps to reproduce any reported issue.

## License

Sikim Taskbar is free and open-source software licensed under the **GNU General Public License v3.0**. You may use, study, modify, and redistribute it under the terms of that license.

See [LICENSE](LICENSE) for the complete license text.

---

<div align="center">

**Sikim Taskbar** · Built with Rust

*One executable. One purpose.*

</div>
