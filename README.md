<p align="center">
  <img src="assets/riceport-tile.svg" alt="Riceport logo" width="112">
</p>

<h1 align="center">Riceport</h1>

<p align="center">
  <strong>Everything you love about Linux desktops. And yes, we mean everything.</strong>
</p>

<p align="center">Linux rices, faithfully ported to Windows 11.</p>

<p align="center">
  <a href="https://github.com/riceport/riceport/releases"><img src="https://img.shields.io/badge/Download-Riceport-F2BCD8?style=for-the-badge&logo=windows&labelColor=5635B5" alt="Download Riceport"></a>
  <a href="https://github.com/riceport/riceport/stargazers"><img src="https://img.shields.io/github/stars/riceport/riceport?style=for-the-badge&logo=github&color=F2BCD8&labelColor=5635B5" alt="GitHub stars"></a>
  <a href="https://discord.gg/xzzdX2DJQR"><img src="https://img.shields.io/badge/Join-the_community-F2BCD8?style=for-the-badge&labelColor=5635B5" alt="Join the Riceport community"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-GPL--3.0-F2BCD8?style=for-the-badge&labelColor=5635B5" alt="GPL-3.0"></a>
</p>

<p align="center">
  <a href="#the-desktop">Explore</a> ·
  <a href="#installation">Install</a> ·
  <a href="#security--transparency">Security</a> ·
  <a href="#credits">Credits</a>
</p>

<p align="center">
  <img src="assets/showcase/desktop-preview.webp" alt="Early development capture of the Quickshell desktop running on Windows" width="100%">
  <br>
  <sub>Early development preview, November 22, 2026. Recorded before the latest compositor changes.</sub>
</p>

<!-- SHOWCASE: replace the early preview with a current desktop capture and link the finished launch video here. See docs/SHOWCASE.md. -->

## Not just the look

Most Windows rices recreate the appearance of a Linux desktop. Riceport aims to bring the desktop itself: a native Windows port of [Quickshell](https://quickshell.outfoxxed.me), with window management modeled on [Hyprland](https://hypr.land/).

**It's a port, not an adaptation.** The original environment is the reference for appearance, interactions and behavior. Where parity is not yet achieved, there is still work to do.

## The desktop

### Window management that feels like Hyprland

Dwindle, master and scrolling layouts. Windows that animate as they open, close, move and resize. Floating windows, special workspaces, fullscreen and maximized states, and keyboard-driven navigation.

Riceport also aims to reproduce less visible behavior: focus rules, stacking order, minimum window sizes and interactions between floating and tiled windows.

<!-- SHOWCASE: add the current compositor motion preview here (assets/showcase/window-motion.gif). -->

| Layouts | Workspaces | Composition |
| --- | --- | --- |
| Dwindle, master, scrolling | Special workspace, keyboard navigation, floating windows | Custom borders, clipping and window transformations |
| Super + drag and trackpad gestures | Maximized and fullscreen modes | Animated layout and state changes |

### Real desktop environments

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>illogical-impulse</h3>
      <p>End-4's Quickshell desktop, with its bar, launcher, panels, dock and visual language.</p>
      <a href="https://github.com/end-4/dots-hyprland">Original project</a>
    </td>
    <td width="50%" valign="top">
      <h3>end4-pC</h3>
      <p>Pctrade's take on illogical-impulse, including its redesigned sidebar, launcher, dock magnifier and additional utilities.</p>
      <a href="https://github.com/pctrade/end4-pC">Original project</a>
    </td>
  </tr>
</table>

Both environments run side by side, with their own settings, panels and wallpaper. Switch between them from one settings application, with a shared Global page.

<!-- SHOWCASE: insert matching screenshots of both environments here (assets/showcase/illogical-impulse.webp and assets/showcase/end4-pc.webp). -->

### More than a window manager

- A launcher with app and file search, browser history integration, direct URLs and optional AI shortcuts
- Desktop panels, notifications, media controls, system controls and a customizable dock
- Screenshot utilities, image search, text recognition and translation
- A unified settings experience, including keyboard shortcuts and environment-specific options

<!-- SHOWCASE: add current settings, launcher and panels screenshots here. -->

## Installation

**Windows 11 only.** Riceport 1.0.0 is packaged for x64 and ARM64. Native desktop integration depends on Windows internals and may behave differently between Windows builds.

1. Open [GitHub Releases](https://github.com/riceport/riceport/releases) and read the notes for the version you are installing
2. Download `riceport-setup.exe`
3. Run Setup and choose an environment. Setup downloads the compatible package and verifies its SHA-256 checksum. For offline installation, place the matching package ZIP and `.sha256` file next to the setup executable

<p align="center">
  <img src="assets/showcase/setup-options.webp" alt="Riceport Setup 1.0.0 showing illogical-impulse and end4-pC" width="780">
  <br>
  <sub>Riceport Setup 1.0.0, captured on a Windows 11 test machine</sub>
</p>

> [!IMPORTANT]
> Riceport 1.0.0 is currently unsigned. Windows may display a SmartScreen warning ("Windows protected your PC") or block execution through Smart App Control. Read the [security information](#security--transparency) before installing. Keep Windows security protections enabled.
>
> Riceport modifies native desktop behavior and may request administrator permission for its elevated components. Back up important settings before installing.

Use Riceport Setup to uninstall. Some shared files may remain loaded until sign-out or restart; the uninstaller schedules cleanup where required.

## Under the hood

Riceport is built on a native Windows backend for Quickshell, originally developed by [nunreasonable](https://github.com/nunreasonable) for Illogical Windows.

To reproduce behavior that ordinary window-management APIs cannot express, Riceport also uses native Windows hooks and experimental modifications to Desktop Window Manager (DWM), including code injection into the compositor. These techniques enable custom window clipping and composition effects.

The native DWM clipping approach draws on [Windhawk](https://windhawk.net/) and its [Custom Window Corner Radius mod](https://github.com/ramensoftware/windhawk-mods/blob/main/mods/custom-window-corner-radius.wh.cpp), as documented in [THIRD-PARTY.md](THIRD-PARTY.md). The native clipping module does not require the Windhawk runtime. Riceport is an independent project, not affiliated with Windhawk or Microsoft.

The intended behavior is defined by the original Linux environment; the implementation is native to Windows. Compatibility with undocumented Windows internals can vary between OS builds, and some configurations may behave differently.

## Security & transparency

Riceport makes deeper system-level changes than a conventional desktop theme. We want those changes to be understandable and independently reviewable.

| What to know | Where to verify |
| --- | --- |
| Native shell and window manager | [riceport/quickshell](https://github.com/riceport/quickshell) |
| Shell configuration and environments | [riceport/dots](https://github.com/riceport/dots) |
| Installer and packaging | [installer/](installer/) · [tools/](tools/) |
| Public build automation | [GitHub Actions](https://github.com/riceport/riceport/actions) · [workflow source](.github/workflows/build.yml) |
| Third-party code and licenses | [THIRD-PARTY.md](THIRD-PARTY.md) |
| External services and privacy | [PRIVACY.md](PRIVACY.md) (known network-dependent features; not an exhaustive independent audit) |

Setup may request administrator permission for elevated components. Riceport can use a scheduled task for automatic startup. Release package checksums verify file integrity, but they are not a substitute for code signing or independent security review.

### Windows security warnings

Riceport 1.0.0 is distributed without a code-signing certificate. Depending on your Windows configuration, you may encounter:

| Windows protection | What it means |
| --- | --- |
| Microsoft Defender SmartScreen | An unfamiliar download or publisher may trigger a reputation-based warning. This is not, by itself, a malware verdict or proof of safety. |
| User Account Control (UAC) | Setup may request administrator privileges for native window integration; unsigned executables may show an unknown publisher. |
| Smart App Control | Windows 11 may block execution of unsigned or insufficiently trusted binaries. |
| Microsoft Defender Antivirus | A named threat detection or quarantine is distinct from a reputation warning and requires investigation. |

See [Microsoft's explanation of SmartScreen reputation](https://learn.microsoft.com/windows/apps/package-and-deploy/smartscreen-reputation).

> [!WARNING]
> On November 30, 2026, Microsoft Defender detected a development build of `qsw.exe` as `Trojan:Win32/Bearfoos.A!ml`. The cause has not yet been established. This is not a confirmed false positive, nor does it establish the detection status of every published binary. A stable version number does not imply a security audit.

### Verifying your download

Download only from the [official release](https://github.com/riceport/riceport/releases/tag/v1.0.0). GitHub publishes SHA-256 digests for the release assets, and the package ZIPs have accompanying checksum files. To check the installer in PowerShell, run:

```powershell
Get-FileHash .\riceport-setup.exe -Algorithm SHA256
```

The published installer SHA-256 for **v1.0.0** is:

```text
4641a023b96b4c3bb6e8978f564799ee66a858b214958d83b4990aad1650f0dc
```

A matching hash confirms that the downloaded file matches the published asset, not that it is free of vulnerabilities or malware. If Windows detects a threat or blocks execution, do not disable protections or add exclusions to install Riceport. Report the affected version, filename, SHA-256 and exact warning through the project's issue tracker. Suspected incorrect detections can also be submitted to [Microsoft Security Intelligence](https://www.microsoft.com/en-us/wdsi/filesubmission) for analysis.

Code signing and release-specific security reports are planned, not currently guaranteed. Download only from the official [Riceport releases](https://github.com/riceport/riceport/releases). Report security concerns through [GitHub issues](https://github.com/riceport/riceport/issues); do not attach sensitive information publicly.

## Project status

- [x] Native Windows Quickshell backend
- [x] illogical-impulse and end4-pC environments
- [x] First public beta and Riceport Setup
- [ ] Complete behavioral parity with Hyprland and the original environments
- [x] Riceport 1.0.0 stable release
- [ ] Release signing and further compatibility validation
- [ ] More environments, starting with Caelestia

## Repositories

| Repository | Purpose |
| --- | --- |
| [riceport/riceport](https://github.com/riceport/riceport) | Project, installer and packaging |
| [riceport/quickshell](https://github.com/riceport/quickshell) | Native Windows backend, window management and composition |
| [riceport/dots](https://github.com/riceport/dots) | Desktop environments and shell configuration |

Please report Riceport-specific bugs and suggestions [here](https://github.com/riceport/riceport/issues), rather than in the upstream repositories.

## Credits

Riceport would not exist without the people who built its foundations.

- [**nunreasonable**](https://github.com/nunreasonable) — [Illogical Windows](https://github.com/nunreasonable/ii-windows), the original Windows backend, Windows port of illogical-impulse, and setup. Riceport is a fork of this project.
- [**end-4**](https://github.com/end-4) — [illogical-impulse](https://github.com/end-4/dots-hyprland) and the original shell. [Support end-4](https://github.com/sponsors/end-4).
- [**pctrade**](https://github.com/pctrade) — [end4-pC](https://github.com/pctrade/end4-pC).
- [**outfoxxed**](https://github.com/outfoxxed) and the Quickshell contributors — [Quickshell](https://quickshell.outfoxxed.me).
- [**Hyprland**](https://github.com/hyprwm/Hyprland) and its contributors — the reference for window-management behavior.
- [**m417z**](https://github.com/m417z) and the Windhawk contributors — Windows customization and the DWM clipping reference.
- Everyone credited by the upstream projects.

See [THIRD-PARTY.md](THIRD-PARTY.md) for component attribution and licensing.

Riceport is unofficial and is not made or supported by end-4, pctrade, nunreasonable, the Quickshell developers, Hyprland, Windhawk or Microsoft.

## License

This repository is [GPL-3.0](LICENSE). [riceport/quickshell](https://github.com/riceport/quickshell) retains Quickshell's LGPL-3.0 license, and [riceport/dots](https://github.com/riceport/dots) retains illogical-impulse's GPL-3.0 license. Forks and redistribution are welcome under the applicable licenses.

<p align="center">
  <img src="assets/riceport-tile.svg" alt="Riceport" width="48">
  <br>
  <sub>Linux desktops. Windows 11. One faithful port at a time.</sub>
</p>
