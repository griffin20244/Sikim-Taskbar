# Sikim Taskbar

**One executable. One purpose.**

Sikim Taskbar is a lightweight, open-source Windows utility that toggles the visibility of the primary taskbar. Run it once to hide the taskbar, then run it again to show it.

Written in Rust using the native Win32 API.

## Features

- Toggles the primary Windows taskbar.
- No graphical interface or console window.
- No background process.
- No third-party Rust dependencies.
- Optimized for a small executable.
- Licensed under GNU GPL-3.0.

## Download

Download the latest version from the [GitHub Releases](https://github.com/griffin20244/Sikim-Taskbar/releases/latest) page.

**Compatibility:** 64-bit (x64) Windows 10 and Windows 11.

## Usage

1. Download `sikim-taskbar.exe`.
2. Run it to hide the primary taskbar.
3. Run it again to show the taskbar.

No installation or configuration is required.

## Build from source

### Requirements

- Windows with the Microsoft Visual C++ (MSVC) build tools.
- [Rust](https://www.rust-lang.org/tools/install) and Cargo.
- The x86-64 Windows target.

### Build

```powershell
git clone https://github.com/griffin20244/Sikim-Taskbar.git
cd Sikim-Taskbar
cargo build --release
```

The executable will be available at:

```text
target\release\sikim-taskbar.exe
```

## How it works

Sikim Taskbar locates the primary taskbar window using the Win32 `FindWindowW` function and the `Shell_TrayWnd` window class. It checks the current visibility with `IsWindowVisible`, then calls `ShowWindow` with either `SW_HIDE` or `SW_SHOW`.

The program exits immediately after requesting the visibility change.

## License

Sikim Taskbar is licensed under the **GNU General Public License v3.0**. See [LICENSE](LICENSE) for details.
