<div align="center">
    <picture>
        <source media="(prefers-color-scheme: dark)" srcset="assets/riceport-mark-white.svg">
        <img src="assets/riceport-mark-black.svg" alt="Riceport" width="180">
    </picture>
    <h1>Riceport</h1>
    <h3>【 Linux rices, faithfully ported to Windows 10 and 11 】</h3>
</div>

<div align="center">

![](https://img.shields.io/github/last-commit/riceport/quickshell?style=for-the-badge&logo=git&label=quickshell&color=8ad7eb&logoColor=D9E0EE&labelColor=1E202B)
![](https://img.shields.io/github/last-commit/riceport/dots?style=for-the-badge&logo=git&label=dots&color=86dbd7&logoColor=D9E0EE&labelColor=1E202B)
![](https://img.shields.io/github/stars/riceport/riceport?style=for-the-badge&logo=github&color=86dbce&logoColor=D9E0EE&labelColor=1E202B)

</div>

<div align="center">
    <h2>• overview •</h2>
</div>

**Riceport** brings complete Linux desktop setups ("rices") built with [Quickshell](https://quickshell.outfoxxed.me) to Windows, and aims to make them **behave** like they do on Linux, not just look like them. The first environment is end-4's [illogical-impulse](https://github.com/end-4/dots-hyprland) on Hyprland, together with pctrade's [end4-pC](https://github.com/pctrade/end4-pC). More environments are planned.

Riceport is a fork of nunreasonable's [Illogical Windows](https://github.com/nunreasonable/ii-windows) (ii-windows), the Windows port of illogical-impulse. Its Windows backend for Quickshell, its port of ii and its setup are the base everything here is built on.

> [!WARNING]
> Riceport is in early development and there's **no release yet**: the setup is being reworked.
> It's an **unofficial** project. It isn't made or supported by end-4, pctrade, the Quickshell developers
> or Illogical Windows, so please don't take Riceport problems to their repos: open an issue here instead.

<div align="center">
    <h2>• a port, not an adaptation •</h2>
</div>

The goal is near-complete behavioral parity with the original Hyprland/end-4 experience: when something works one way on Hyprland, it should work the same way here. When in doubt, the original is the reference.

<details>
  <summary>Window management</summary>

  - Dwindle, master and scrolling layouts, animated the way Hyprland animates them when windows open, close and move, floating windows included
  - Floating windows stay above tiled ones and under the bar and the dock, and behind the special workspace while it's shown, like on Hyprland
  - Windows that can't shrink to their tile (their minimum size is larger) float centered on the screen instead of fighting the layout
  - `focus_on_activate`: a window that asks to be activated, like a browser when a link is opened from another app, gets the focus
  - A horizontal three-finger swipe scrolls the scrolling layout
  - Super+drag moves windows, the shell's own windows included

</details>

<details>
  <summary>Environments</summary>

  - illogical-impulse and end4-pC are separate environments: each keeps its own settings, bar, panels and wallpaper
  - Switching environments is covered by a full-screen curtain, so the switch is never seen halfway
  - Settings has an environment rail and a Global page for what all environments share

</details>

<details>
  <summary>end4-pC on Windows</summary>

  - An omni-search in the launcher: files, browser history (Zen and Firefox), direct URLs and AI shortcuts
  - The dock magnifier, the redesigned left sidebar, the translator and the launcher's open and close animation
  - The settings dashboard with a home page that shows the system (CPU, GPU, OS) and its catalog of settings, with a group for Windows

</details>

<div align="center">
    <h2>• repositories •</h2>
</div>

| Repository | What it is | Based on |
|---|---|---|
| [riceport/riceport](https://github.com/riceport/riceport) | This repo: the setup, packaging and project page | [nunreasonable/ii-windows](https://github.com/nunreasonable/ii-windows) |
| [riceport/quickshell](https://github.com/riceport/quickshell) | Quickshell with a native Windows backend and Riceport's window management | [nunreasonable/quickshell](https://github.com/nunreasonable/quickshell), from [Quickshell](https://git.outfoxxed.me/quickshell/quickshell) |
| [riceport/dots](https://github.com/riceport/dots) | The shell itself: illogical-impulse and end4-pC for Windows | [nunreasonable/dots-hyprland](https://github.com/nunreasonable/dots-hyprland/tree/ii-windows), from [end-4/dots-hyprland](https://github.com/end-4/dots-hyprland) |

<div align="center">
    <h2>• credits •</h2>
</div>

 - [@end-4](https://github.com/end-4) for illogical-impulse and [dots-hyprland](https://github.com/end-4/dots-hyprland): the shell is theirs. If you like it, [support them](https://github.com/sponsors/end-4) and give the original a star
 - [@nunreasonable](https://github.com/nunreasonable) for [Illogical Windows](https://github.com/nunreasonable/ii-windows) and [Quickshell for Windows](https://github.com/nunreasonable/quickshell-windows): the Windows backend, the port of ii and the setup Riceport is forked from
 - [@pctrade](https://github.com/pctrade) for [end4-pC](https://github.com/pctrade/end4-pC)
 - [@outfoxxed](https://github.com/outfoxxed) and the contributors of [Quickshell](https://quickshell.outfoxxed.me), the toolkit underneath it all
 - Everyone thanked in [dots-hyprland's README](https://github.com/end-4/dots-hyprland#readme) and in [Illogical Windows' README](https://github.com/nunreasonable/ii-windows#readme)
 - Every other component is listed in [THIRD-PARTY.md](THIRD-PARTY.md)

<div align="center">
    <h2>• license •</h2>
</div>

- This repo is GPL-3.0, like Illogical Windows and illogical-impulse. See [LICENSE](LICENSE)
- [riceport/quickshell](https://github.com/riceport/quickshell) keeps Quickshell's LGPL-3.0 and [riceport/dots](https://github.com/riceport/dots) keeps illogical-impulse's GPL-3.0
- Forks and copies are welcome under the same licenses
