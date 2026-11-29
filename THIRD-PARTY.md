# Third-party components

Riceport is built from the open-source projects below. There's no release package yet: when the setup ships, this list will also cover everything it bundles (Qt, matugen, fonts and the rest), with versions and sources, and the package will carry their license texts.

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
