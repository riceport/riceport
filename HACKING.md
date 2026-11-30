# Developing Riceport

Riceport brings Linux desktop environments to Windows 11, using a native Windows backend for Quickshell and window-management behavior modeled on Hyprland. It began as a fork of [Illogical Windows](https://github.com/nunreasonable/ii-windows).

## Repositories

| Repository | Scope |
| --- | --- |
| [riceport/riceport](https://github.com/riceport/riceport) | Rust/Tauri installer, packaging, releases, CI and documentation |
| [riceport/quickshell](https://github.com/riceport/quickshell) | C++/Qt runtime, native Windows services, window management and composition |
| [riceport/dots](https://github.com/riceport/dots) | QML environments, settings, widgets, services and defaults |

`sources.lock` pins the exact commits used by the distribution build. Do not assume the default branch contains every change in a release. Coordinate cross-repository changes and update the lock only after the referenced commits are available remotely.

## QML development

Install Riceport on a test system. The deployed QML lives in `%LOCALAPPDATA%\Riceport\shell`; editable settings live under `rices`, `global.json` and `user` in the same root. Work from a source clone and deploy to a disposable installation rather than keeping your only copy in the installed shell. Update and Repair can replace deployed files.

Runtime logs are under `%LOCALAPPDATA%\Riceport\logs\by-id`. Settings → About → Report a problem creates a report locally; inspect it before sharing.

## Building

The [Build workflow](.github/workflows/build.yml) is the authoritative reference for toolchain versions, native x64/ARM64 builds, packaging and automated checks.

For a reproducible package, fork the distribution repository, update the relevant `sources.lock` entry to your accessible commit, and run the Build workflow. Use the resulting matching ZIP and `riceport-setup.exe` together for local testing. For manual package selection, run:

```powershell
.\riceport-setup.exe --package "C:\path\to\riceport-VERSION.zip"
```

For native Quickshell development on Windows, use Visual Studio C++/Clang, Qt, CMake, Ninja and CLI11 as configured in the workflow. The Windows backend lives in `src/windows/`; compatibility QML modules live in `shims/`. Build each worktree in a separate build directory.

Build the installer from a native x64 Rust/MSVC environment:

```powershell
cd installer
cargo build --release --locked --target x86_64-pc-windows-msvc -p riceport-setup
cargo test --locked -p iiw-setup-core
node --test ui-tests/request-coordinator.test.js
```

## Validation

- Test on Windows 11, with the exact Windows build and architecture recorded. Windows 10 compatibility is not a supported release target.
- For shell changes, check both illogical-impulse and end4-pC where relevant.
- For window management, check layouts, workspace switching, floating windows, fullscreen, focus, multi-monitor/DPI behavior and interrupted animations as applicable.
- For installer changes, use a disposable VM and verify fresh install, update, repair, uninstall and reinstall. Preserve user data unless deletion was selected.
- Keep security protections enabled. Record any detection and the exact binary hash; do not treat a detection as a proven false positive.
- Do not run destructive smoke tests against someone's daily desktop.

## Code and pull requests

Match the existing conventions, preserve public QML interfaces where practical, and route Windows-specific functionality through the Windows backend. Keep blocking WinRT work off the Qt GUI thread; marshal results back to Qt. Localize user-facing text with the existing translation system.

Open focused PRs with a description, affected repositories, test evidence, limitations and any new dependencies. Preserve licenses and notices, and document substantial AI-assisted contributions. For large changes, discuss the approach first in [issues](https://github.com/riceport/riceport/issues).

## License

Contributions use the receiving repository's license: GPL-3.0 for the distribution and dots, LGPL-3.0 for Quickshell. See [FORKING.md](FORKING.md) and [THIRD-PARTY.md](THIRD-PARTY.md).

The original porting work is credited to [nunreasonable](https://github.com/nunreasonable). Historical upstream notes are retained in [docs/PORTING.md](docs/PORTING.md) and [docs/HANDOFF.md](docs/HANDOFF.md).
