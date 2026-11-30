# Third-party components

Riceport is an independent fork of Illogical Windows. The following inventory identifies its foundations and major bundled components. For exact source revisions see [sources.lock](sources.lock), [tools/deps.lock](tools/deps.lock) and the [build workflow](.github/workflows/build.yml). Package contents vary by architecture and release; consult the license and source notices in the actual release archive. This is not a complete transitive dependency inventory.

| Component | License | Source | Used for |
|---|---|---|---|
| Illogical Windows (ii-windows): setup and packaging | GPL-3.0 | https://github.com/nunreasonable/ii-windows | This repo is forked from it |
| Quickshell for Windows | LGPL-3.0 | https://github.com/nunreasonable/quickshell (branch `windows`), https://github.com/nunreasonable/quickshell-windows | The Windows backend in [riceport/quickshell](https://github.com/riceport/quickshell) |
| Quickshell | LGPL-3.0 | https://git.outfoxxed.me/quickshell/quickshell, mirrored at https://github.com/quickshell-mirror/quickshell | The toolkit [riceport/quickshell](https://github.com/riceport/quickshell) is built on |
| ii for Windows | GPL-3.0 | https://github.com/nunreasonable/dots-hyprland (branch `ii-windows`) | The Windows port of ii that [riceport/dots](https://github.com/riceport/dots) is built on |
| illogical-impulse (ii) | GPL-3.0 | https://github.com/end-4/dots-hyprland | The shell in [riceport/dots](https://github.com/riceport/dots) |
| end4-pC | GPL-3.0 | https://github.com/pctrade/end4-pC | The end4-pC environment and the features it adds to ii |
| rounded-polygon-qmljs | Apache-2.0 | https://github.com/end-4/rounded-polygon-qmljs | Shapes in ii (git submodule of [riceport/dots](https://github.com/riceport/dots)) |
| Custom Window Corner Radius (DWM clipping reference) | GPL-3.0 | https://github.com/ramensoftware/windhawk-mods/blob/main/mods/custom-window-corner-radius.wh.cpp | Symbol discovery and clipping approach in the Riceport native DWM clip module; no Windhawk runtime dependency |
| MinHook | BSD-2-Clause | https://github.com/TsudaKageyu/minhook | Native uDWM function interception in `qs-dwm-clip.dll` and window parking |

## Distributed dependencies

| Component | License / terms | Source |
| --- | --- | --- |
| Qt 6 | LGPL-3.0 and applicable module licenses | https://download.qt.io/archive/qt/ |
| matugen | GPL-2.0 | https://github.com/InioX/matugen |
| VirtualDesktopAccessor | MIT | https://github.com/Ciantic/VirtualDesktopAccessor |
| CLI11 | BSD-3-Clause | https://github.com/CLIUtils/CLI11 |
| cpptrace | MIT | https://github.com/jeremy-rifkin/cpptrace |
| SongRec | GPL-3.0-or-later | https://github.com/marin-m/SongRec; Windows front end in tools/songrec |
| MicroTeX | MIT; resource licenses vary | https://github.com/NanoMichael/MicroTeX |
| tinyxml2 | zlib | https://github.com/leethomason/tinyxml2 |
| Tauri | MIT / Apache-2.0 | https://github.com/tauri-apps/tauri |
| Visual C++ runtime | Microsoft redistributable terms | https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist |
| Material Symbols | Apache-2.0 | https://github.com/google/material-design-icons |
| Nerd Fonts | MIT tooling; font-specific terms | https://github.com/ryanoasis/nerd-fonts |
| Google Sans Flex, Readex Pro, Space Grotesk, Literata, Atkinson Hyperlegible Next, Bricolage Grotesque, Dela Gothic One, Zen Kaku Gothic New, M PLUS Rounded 1c, Archivo, JetBrains Mono, Rubik | SIL Open Font License | Original font projects and https://github.com/google/fonts; pinned downloads in tools/deps.lock where applicable |
| Departure Mono | SIL Open Font License | https://github.com/rektdeckard/departure-mono |
| DSEG | SIL Open Font License | https://github.com/keshikan/DSEG |
| Adwaita icons | CC-BY-SA 3.0 / LGPL-3.0 | https://gitlab.gnome.org/GNOME/adwaita-icon-theme |

Some bundled fonts are modified at packaging time with fontTools (axis pinning or character subsetting). See tools/deploy-ii.sh for the actual operations. Preserve the accompanying font notices and licenses when redistributing.

Upstream visual work also credits BillyNabil's [NabyScape](https://github.com/BillyNabil/nabyscape) and Blapples' [SekaiPop](https://github.com/Blapples/SekaiPop). These are historical design references inherited from Illogical Windows, not claims that Riceport distributes either entire project.

Optional tools installed separately through winget have their own licenses and terms. The installer dependency graph is recorded in installer/Cargo.lock. Existing copyright notices and license texts remain authoritative.
