<p align="center">
  <img src="assets/riceport-tile.svg" alt="Riceport" width="140">
</p>

<h1 align="center">Riceport</h1>

<p align="center"><b>Linux rices, faithfully ported for Windows 11.</b></p>

<p align="center">
  <img src="https://img.shields.io/github/stars/riceport/riceport?style=flat-square&logo=github&label=stars&color=F2BCD8&labelColor=5635B5" alt="Stars">
  <img src="https://img.shields.io/github/last-commit/riceport/quickshell?style=flat-square&label=quickshell&color=F2BCD8&labelColor=5635B5" alt="Last commit to quickshell">
  <img src="https://img.shields.io/github/last-commit/riceport/dots?style=flat-square&label=dots&color=F2BCD8&labelColor=5635B5" alt="Last commit to dots">
  <img src="https://img.shields.io/badge/license-GPL--3.0-F2BCD8?style=flat-square&labelColor=5635B5" alt="GPL-3.0">
</p>

---

> [!IMPORTANT]
> **Windows 11 only.**

Most Windows "rices" copy how a Linux desktop **looks**. Riceport brings the desktop itself: the same [Quickshell](https://quickshell.outfoxxed.me) shell that runs on Linux, running natively on Windows, with a window manager that behaves like Hyprland's.

The first environment is end-4's [illogical-impulse](https://github.com/end-4/dots-hyprland), together with pctrade's [end4-pC](https://github.com/pctrade/end4-pC). More are on the way.

> [!IMPORTANT]
> **First public x64 beta: 0.1.0-beta.2.** Download [riceport-setup.exe from GitHub Releases](https://github.com/riceport/riceport/releases/tag/v0.1.0-beta.2) to install from one executable on Windows 11 x64 with an Internet connection. The installer downloads and verifies the remaining files. ARM64 is not included in this beta. This is experimental software that modifies window and desktop behavior; see the beta notes before installing

## Why Riceport

**It's a port, not an adaptation.** The goal is behavioral parity with the original Hyprland/end-4 experience: when something works one way on Hyprland, it works the same way here. When in doubt, the original is the reference.

### Window management that behaves like Hyprland

- **Dwindle, master and scrolling layouts**, animated the way Hyprland animates them when windows open, close and move, floating windows included
- **Floating windows where Hyprland keeps them**: above tiled windows, under the bar and the dock, and behind the special workspace while it's shown
- **No fights with stubborn windows**: a window that can't shrink to its tile floats, centered, instead of pushing the layout around
- **`focus_on_activate`**: a window that asks for attention, like a browser opening a link, gets the focus
- **Trackpad and mouse**: a horizontal three-finger swipe scrolls the scrolling layout, and Super+drag moves any window, the shell's own included

### Environments

- **illogical-impulse and end4-pC** live side by side, each with its own settings, bar, panels and wallpaper
- **Switching is seamless**: a full-screen curtain covers the change, so you never see it halfway
- **One settings app** with an environment rail and a Global page for what every environment shares

### More of end4-pC on Windows

- **Omni-search** in the launcher: files, browser history (Zen and Firefox), direct URLs and AI shortcuts
- The **dock magnifier**, the redesigned **left sidebar**, the **translator** and the launcher's open and close animation
- The **settings dashboard**, with a home page that shows your system and a group of Windows settings

## Roadmap

- [x] A new setup with its own look
- [x] First public beta
- [ ] First stable release
- [ ] More environments, starting with Caelestia

## Repositories

| Repository | Contents |
|---|---|
| [riceport/riceport](https://github.com/riceport/riceport) | Project page, setup and packaging |
| [riceport/quickshell](https://github.com/riceport/quickshell) | Quickshell with a native Windows backend and Riceport's window manager |
| [riceport/dots](https://github.com/riceport/dots) | The shell: illogical-impulse and end4-pC for Windows |

## Problems and ideas

Riceport is an **unofficial** project, not made or supported by end-4, pctrade, the Quickshell developers or Illogical Windows. Please bring Riceport problems [here](https://github.com/riceport/riceport/issues), not to their repos.

## Credits

Riceport stands on the work of:

- [**end-4**](https://github.com/end-4), for illogical-impulse and [dots-hyprland](https://github.com/end-4/dots-hyprland). The shell is theirs: if you like it, [support them](https://github.com/sponsors/end-4) and star the original
- [**nunreasonable**](https://github.com/nunreasonable), for [Illogical Windows](https://github.com/nunreasonable/ii-windows) and [Quickshell for Windows](https://github.com/nunreasonable/quickshell-windows). Riceport is a fork of Illogical Windows: its Windows backend, its port of ii and its setup are the base everything here is built on
- [**pctrade**](https://github.com/pctrade), for [end4-pC](https://github.com/pctrade/end4-pC)
- [**outfoxxed**](https://github.com/outfoxxed) and the contributors of [Quickshell](https://quickshell.outfoxxed.me), the toolkit underneath it all
- Everyone thanked in the READMEs of [dots-hyprland](https://github.com/end-4/dots-hyprland#readme) and [Illogical Windows](https://github.com/nunreasonable/ii-windows#readme)

Every other component is listed in [THIRD-PARTY.md](THIRD-PARTY.md).

## License

This repo is [GPL-3.0](LICENSE), like Illogical Windows and illogical-impulse. [riceport/quickshell](https://github.com/riceport/quickshell) keeps Quickshell's LGPL-3.0 and [riceport/dots](https://github.com/riceport/dots) keeps illogical-impulse's GPL-3.0. Forks and copies are welcome under the same licenses.
