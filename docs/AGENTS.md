# Working on Riceport

Read [HACKING.md](../HACKING.md) for the current repository map, build and test workflow. Riceport is an independent fork of Illogical Windows, with two desktop environments and a native Windows runtime. The window manager currently lives in the Quickshell fork; do not assume it has already been extracted.

## Workspace and coordination

- Identify the actual checkout, branch, dirty files and current release lock before editing. The packaging repository calls its source checkouts `quickshell/` and `ii/`; local development paths may differ.
- Use isolated branches/worktrees when concurrent agents are active. Never overwrite another agent's uncommitted changes or stage unrelated files.
- Keep builds isolated and test the exact revision intended for distribution. Do not push, merge, publish or change the user's environment beyond the authorized task.
- Follow the checked-in CI workflow for versions and build flags. Preserve public QML APIs, translation conventions, licenses and notices.
- For Qt/WinRT integration, use an appropriate worker apartment for blocking WinRT work and post results to the Qt thread. Keep GUI work responsive.

## Testing

Use disposable Windows 11 environments for installation lifecycle tests. For interactive tests, confirm the desktop is not in use. Stop only processes belonging to the test, avoid unrelated display or system setting changes, and restore test state. Keep security protections enabled.

Report the changed files, commits, verification performed, failures and remaining limitations. Do not suppress failed checks merely to make CI green.

Riceport uses AI agents extensively. Maintain explicit attribution to upstream projects and disclose substantial AI-assisted work. For upstream contributions, follow the receiving project's contribution guidelines. The original porting notes remain in [PORTING.md](PORTING.md) and [HANDOFF.md](HANDOFF.md); those are historical references, not current operational instructions.
