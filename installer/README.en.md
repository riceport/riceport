# Before you install Riceport

Riceport brings Linux desktop environments to Windows 11 through a native Windows port of Quickshell. It includes end-4's illogical-impulse and pctrade's end4-pC, with window management inspired by Hyprland. Riceport is an independent fork of Illogical Windows (ii-windows), not an official release of any upstream project.

## Compatibility and security

Riceport supports Windows 11. Setup selects a compatible package for your architecture from the published release. Availability of native ARM64 packages depends on the release; check its notes.

Riceport changes native desktop and window behavior. Its Windows integration includes hooks, a window helper and, where supported, native Desktop Window Manager (DWM) modifications. Setup can request administrator permission to install privileged components under `%ProgramFiles%\Riceport`. Without the helper, some behavior involving elevated windows is unavailable.

Release binaries may be unsigned. Windows security software may flag or block them. Do not ignore or disable security protections to install Riceport. Download only from the official releases, review the security information and report unexpected detections. Package SHA-256 verification checks integrity; it does not establish that a binary is safe.

## What gets installed

The main installation root is `%LOCALAPPDATA%\Riceport`.

| Path relative to that root | Contents |
| --- | --- |
| `app` | Native shell, Qt libraries, helpers, fonts, tools, setup, install manifest and setup log |
| `shell` | Deployed QML environments and assets; replaced during update or repair |
| `rices` | Per-environment settings and presets |
| `global.json` | Shared settings, including environment and layout selection |
| `user` | Shared user configuration, including custom keybindings |
| `state` | Persistent state, including notes, to-dos and generated colors |
| `cache` and `logs` | Cached data, temporary media and diagnostics |

Setup creates Start menu and Installed apps entries, and can configure a Riceport scheduled task for sign-in. It records the initial wallpaper, light/dark mode, accent color and taskbar auto-hide setting for restoration during uninstall.

The package includes Quickshell, Qt, matugen, VirtualDesktopAccessor, Microsoft Visual C++ redistributable libraries, SongRec, MicroTeX and fonts. Package contents vary by architecture. License files are included in the package.

## Installation options

Choose an environment and window layout. Setup can configure the PowerShell profile, fonts, terminal tools and optional dependencies such as PowerShell 7 or FFmpeg. Existing profiles are backed up before editing. Tools are installed through winget where applicable; setup may obtain App Installer if needed. System-wide installations can require administrator permission.

Setup may set Windows PowerShell's CurrentUser execution policy to RemoteSigned for profile loading, respecting Group Policy and recording the prior value. It checks access to Windows' Documents, Desktop, Pictures and Videos folders.

Setup downloads the compatible release package from Riceport's GitHub repository and verifies its published SHA-256 checksum. A matching local ZIP can be used instead, including by explicit selection with `--package`. Setup may check for a newer copy of itself before starting an operation; it does not self-update during uninstall.

## What Riceport changes while running

- **Window management and input:** global keyboard and mouse shortcuts, tiling, floating windows, window animations, workspace navigation, borders and clipping. Available controls vary with configuration and compatibility. Use the in-app shortcut cheatsheet rather than relying on upstream shortcut lists.
- **Taskbar and tray:** Riceport integrates with the Windows taskbar and notification area and can change taskbar visibility. Other desktop customization tools may conflict.
- **Desktop and appearance:** Riceport can render its own wallpaper and desktop widgets, generate colors from your wallpaper, and synchronize Windows appearance settings. Windows desktop files and icons remain yours.
- **Terminal:** optional theming uses a Windows Terminal fragment under `%LOCALAPPDATA%\Microsoft\Windows Terminal\Fragments\illogical-impulse`. PowerShell profile customization is tracked by setup.
- **Clipboard, files and notifications:** the shell can retain clipboard history, including large content in its cache; index local file names for search; and display Windows notifications. Use the relevant settings to control these features.
- **Media and display:** media controls and visualization can read playback information or audio output. Screen recording, screenshots and OCR use Windows capabilities. Changing brightness, audio, Bluetooth, Wi-Fi or power mode can modify normal Windows settings.

Some optional features communicate with external services, including AI chat providers, weather, translation, wallpaper search, music recognition, lyrics and image search. Image search may upload the selected screenshot to an external host. API credentials are stored in Windows Credential Manager. See the project's privacy document before using online features.

## Update, repair and uninstall

Update replaces program and deployed shell files while retaining user settings. Repair reinstalls the selected installed version and can reset settings, retaining backups. Keep important configuration and user-created files backed up.

Uninstall stops Riceport and removes its installed program files, startup entries and tracked integration. It attempts to restore recorded Windows appearance and profile settings. Settings and persistent user data are kept by default unless you choose the data-deletion option. Setup can remove tracked optional dependencies that it installed; review the uninstall options.

Some shared files may remain loaded until sign-out. In that case setup can schedule deferred cleanup at the next sign-in. Uninstall cannot undo every action taken through the desktop, including created virtual desktops, exported files, downloaded wallpapers, paired devices or changes to ordinary Windows system settings.

The setup log is in `%LOCALAPPDATA%\Riceport\app\setup.log`. The in-app problem report creates a local archive; review it before sharing.

## Source and licenses

- Riceport setup and packaging (GPL-3.0): https://github.com/riceport/riceport
- Riceport Quickshell (LGPL-3.0): https://github.com/riceport/quickshell
- Riceport Dots (GPL-3.0): https://github.com/riceport/dots
- Original Windows port: https://github.com/nunreasonable/ii-windows
- illogical-impulse: https://github.com/end-4/dots-hyprland
- end4-pC: https://github.com/pctrade/end4-pC

The release includes third-party notices and license texts. See https://github.com/riceport/riceport/blob/main/THIRD-PARTY.md for the component inventory and https://github.com/riceport/riceport/blob/main/PRIVACY.md for network and data handling.

Official releases: https://github.com/riceport/riceport/releases
