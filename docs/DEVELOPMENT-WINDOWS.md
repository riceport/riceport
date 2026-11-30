# Riceport development workspace (Windows x64)

This workspace is separate from the installed Riceport desktop. It does not change Windows settings, start the shell, install a release or publish binaries.

## Start on either machine

Install Git, Visual Studio 2022 Build Tools (Desktop development with C++, Windows SDK, CMake and Ninja), Python 3.12 and Rustup if missing. The existing Qt SDK and CLI11 are reused when detected.

```powershell
git clone -b sync/2026-11-30 https://github.com/riceport/riceport.git Riceport-dev
cd Riceport-dev
.\tools\dev\dev.ps1 setup -InstallDependencies
.\tools\dev\dev.ps1 status
```

The root holds the installer, documentation and tooling; `quickshell/` and `ii/` are separate Git checkouts pinned to `sources.lock`. Build output and downloaded SDKs are ignored by Git. The three repositories share the development branch name, not a common commit history.

If PowerShell prevents executing scripts, inspect the script and follow your organisation's normal script-signing or execution policy process. No security settings need to be disabled.

## Daily development

```powershell
.\tools\dev\dev.ps1 sync
.\tools\dev\dev.ps1 configure
.\tools\dev\dev.ps1 build -Jobs 4
.\tools\dev\dev.ps1 installer
.\tools\dev\dev.ps1 test-installer
```

Use `-Compiler clang` if the Clang tools are installed (CI uses Clang; the existing desktop build uses MSVC). A separate CMake cache is used per compiler. Override SDK locations with `-QtSdk` / `-Cli11` or the per-machine environment variables `RICEPORT_QT_SDK` / `RICEPORT_CLI11`. Qt is pinned to 6.11.2, CLI11 to v2.5.0 and installer Rust to 1.97.1, matching the release workflow.

The build command compiles Quickshell; it does not assemble or install the full runtime package. Full packaging remains in the existing GitHub Actions workflow and packaging scripts. Do not execute or distribute an unreviewed build.

## Switching machines

1. Review and commit changes separately in each repository. Never commit secrets, local settings or private research to these public repositories.
2. Run `.\tools\dev\dev.ps1 publish`. It pushes only committed changes to the shared `sync/*` branch, records the two source commits in `sources.lock`, and pushes the root repository. It does not publish a release, tag or merge to main.
3. On the other machine run `.\tools\dev\dev.ps1 sync`. Both commands refuse dirty worktrees, unexpected branches and non-fast-forward updates. If a push is rejected or a conflict occurs, resolve it manually before continuing. The three pushes are not an atomic transaction.

Keep personal settings, account tokens, screenshots with private data, crash logs, installed binaries and local SDKs out of public Git history. Private research can live in a separate private repository after review; no private repository is required for this environment.

The initial snapshot is work in progress, not a tested release. The laptop and desktop must each be tested independently.
