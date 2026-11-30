# Riceport 1.0.0 — Windows 11

Riceport brings Linux-inspired Quickshell desktop environments and Hyprland-style window management to Windows 11. This release includes the **illogical-impulse** and **end4-pC** environments, a native Windows Quickshell backend, configurable tiling and workspaces, and one installer for the desktop shell and its integrations.

## Install

1. Download **`riceport-setup.exe`** from the assets below and run it on **Windows 11**
2. Choose a desktop environment and follow Setup. With an Internet connection, Setup retrieves the package for the machine's architecture and verifies its SHA-256 checksum
3. Use Riceport Setup again to update, repair, change the environment or uninstall

The release also contains packages for **Windows 11 x64** (`riceport-1.0.0.zip`) and **Windows 11 ARM64** (`riceport-1.0.0-arm64.zip`), each with a matching `.sha256` file. For an offline installation, put the matching ZIP and checksum file alongside Setup. The installer itself is an x64 executable and runs on Windows 11 ARM64 through x64 emulation

## Highlights

- Dwindle, master and scrolling window layouts, floating windows and special workspaces
- Native Windows integration for window management, keyboard shortcuts, the taskbar and multiple desktop environments
- Windows-native Quickshell shell with bars, panels, launcher, media controls, notifications and settings
- Installer with SHA-256 verification, repair, upgrade and rollback handling, and uninstall cleanup for shared files that Windows temporarily keeps open
- Both illogical-impulse and end4-pC desktop configurations, based on their upstream projects

## Important limitations

Riceport is **experimental native desktop software**, even at version 1.0.0. Some behaviors depend on undocumented Windows components and may differ between Windows 11 builds. Windows 10 is not a supported target. Back up important settings before installing, and use a system where unexpected desktop changes can be recovered

The binaries are currently **unsigned**. A development build of `qsw.exe` was flagged by Microsoft Defender on November 30, 2026; the cause has not yet been established. Do not disable or bypass security protections to install Riceport. The source code, build workflow and third-party attributions are public for review

During uninstall, Windows may keep shared hook or font files loaded until the next sign-in. Setup can schedule their cleanup without removing personal settings unless you explicitly select that option

## Links

- [Project, installation guide and screenshots](https://github.com/riceport/riceport)
- [Quickshell backend](https://github.com/riceport/quickshell) · [desktop environments](https://github.com/riceport/dots)
- [Report an issue](https://github.com/riceport/riceport/issues) · [credits and licenses](https://github.com/riceport/riceport/blob/main/THIRD-PARTY.md)

Riceport is an independent fork and is not affiliated with or supported by its upstream projects, Microsoft, Hyprland or Windhawk
