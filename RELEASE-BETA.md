# Riceport 0.1.0-beta.2 — First public beta (Windows x64)

The first experimental release of Riceport for **Windows 11 x64**. Native ARM64 packaging is not included in this release. This beta includes a native Quickshell-based shell, the illogical-impulse and end4-pC environments, window tiling and animation, and experimental Windows desktop integration

**Install:** Download riceport-setup.exe from this release and run it on Windows 11 x64. With an Internet connection, the installer downloads the x64 package from this GitHub release and verifies its SHA-256 checksum. No manual download of the ZIP or cloning of the repositories is required

For an offline installation, download riceport-0.1.0-beta.2.zip and the matching .sha256 alongside riceport-setup.exe

**Beta warnings:** The x64 build passed compilation, package verification and the QML/startup checks, but the CI smoke test still reported two issues: higher-than-target GUI thread wakeups and font files that remain mapped after exit. The uninstaller handles shared file locks by scheduling deferred cleanup. Riceport modifies desktop and window behavior, uses Windows hooks, and includes experimental interaction with Desktop Window Manager (DWM). It may request administrator permission for elevated components. The binaries are not code-signed and may trigger Windows security warnings

**Uninstall:** Use the Riceport setup to uninstall. Windows may keep shared hook DLLs or font files loaded until the next sign-out, in which case cleanup is deferred until the next sign-in. Test on a system where unexpected desktop changes can be recovered

Please report reproducible bugs at https://github.com/riceport/riceport/issues. This is a beta, not a stability guarantee
