# Sikim Taskbar

**One executable. One purpose.**

Sikim Taskbar is a tiny, open-source Windows utility that toggles the visibility of the primary taskbar. Launch it once to hide the taskbar; launch it again to show it.

It is written in Rust and uses the native Win32 API. There is no graphical interface, no background process, and no third-party Rust dependency.

[![Legacy Windows Build](https://github.com/griffin20244/Sikim-Taskbar/actions/workflows/legacy-build.yml/badge.svg)](https://github.com/griffin20244/Sikim-Taskbar/actions/workflows/legacy-build.yml)

## Features

- **One simple function:** toggles the primary Windows taskbar between visible and hidden.
- **No GUI or console window:** release builds use the Windows GUI subsystem.
- **No background process:** the program exits immediately after requesting the visibility change.
- **Native Win32 API:** uses Windows API calls directly.
- **No third-party Rust dependencies:** keeps the project small and straightforward.
- **Optimized release builds:** configured for a compact executable.
- **Open source:** licensed under GNU GPL-3.0.

## Downloads

Choose the executable that matches your version of Windows. Both builds are for **64-bit (x64) Windows**.

| Build | Intended Windows versions | Download |
|---|---|---|
| Standard | Windows 10 and Windows 11 | [Latest Release](https://github.com/griffin20244/Sikim-Taskbar/releases/latest) |
| Legacy | Windows 7 and Windows 8.1 | [Latest Actions artifact](https://github.com/griffin20244/Sikim-Taskbar/actions/runs/51810919102/artifacts/17858261573) |

The Legacy build is compiled with Rust 1.77.2 as a separate compatibility build. It has compiled successfully in GitHub Actions, but it has **not yet been verified on physical or virtual Windows 7 / 8.1 installations**. Compatibility is therefore not guaranteed until it has been tested on those operating systems.

The Actions artifact is temporary and is retained for 30 days. Future published GitHub Releases are configured to attach the Legacy executable automatically. You can also run the workflow manually and provide an existing release tag to attach the build to that release.

## Usage

1. Download the appropriate executable from the links above.
2. Run the executable. If the primary taskbar is visible, Sikim Taskbar asks Windows to hide it.
3. Run the executable again to show the taskbar.

You can keep the executable in any convenient location, such as your Desktop or a shortcuts folder.

> **Taskbar scope:** Sikim Taskbar currently targets the primary taskbar window (`Shell_TrayWnd`). Secondary taskbars and multi-monitor behavior may vary depending on the Windows shell configuration.

## Compatibility

- **Architecture:** x86-64 (x64).
- **Standard build:** intended for Windows 10 and Windows 11.
- **Legacy build:** compiled separately with Rust 1.77.2 for Windows 7 / 8.1 compatibility; native runtime testing is still pending.
- **Runtime:** no separate Rust runtime installation is required to run the compiled executable.

## Build from source

### Requirements

- Windows with the Microsoft Visual C++ (MSVC) build tools.
- [Rust](https://www.rust-lang.org/tools/install) and Cargo.
- A 64-bit Windows target.

### Clone the repository

```powershell
git clone https://github.com/griffin20244/Sikim-Taskbar.git
cd Sikim-Taskbar
```

### Standard build

Use the stable Rust toolchain:

```powershell
cargo build --release
```

The executable is created at:

```text
target\release\sikim-taskbar.exe
```

### Legacy build

The Legacy build uses Rust 1.77.2 and statically links the C runtime:

```powershell
rustup toolchain install 1.77.2
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo +1.77.2 build --release --target x86_64-pc-windows-msvc
```

The executable is created at:

```text
target\x86_64-pc-windows-msvc\release\sikim-taskbar.exe
```

The GitHub Actions workflow performs this Legacy build automatically. See [Legacy Windows Build](https://github.com/griffin20244/Sikim-Taskbar/actions/workflows/legacy-build.yml).

## How it works

Sikim Taskbar locates the primary taskbar window using the Win32 `FindWindowW` function and the `Shell_TrayWnd` window class. It checks the current visibility with `IsWindowVisible`, then calls `ShowWindow` with either `SW_HIDE` or `SW_SHOW`.

The process exits after making the request. Because visibility is checked each time the executable starts, no persistent process or saved toggle state is required.

## Project structure

```text
Sikim-Taskbar/
├── .github/
│   └── workflows/
│       └── legacy-build.yml
├── src/
│   └── main.rs
├── Cargo.toml
├── LICENSE
└── README.md
```

## Contributing

Contributions and bug reports are welcome. Please keep changes focused on the utility's core purpose and include clear reproduction steps for reported issues.

Before submitting a pull request, build the relevant target and describe which Windows version and architecture you used for testing. For Legacy compatibility changes, please include Windows 7 / 8.1 test results when available.

## License

Sikim Taskbar is free and open-source software licensed under the **GNU General Public License v3.0**. You may use, study, modify, and redistribute it under the terms of that license.

See [LICENSE](LICENSE) for the complete license text.

---

<div align="center">

**Sikim Taskbar** · Built with Rust

*One executable. One purpose.*

</div>
