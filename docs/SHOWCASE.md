# Riceport showcase — launch media

The README has reserved media positions. The existing desktop-preview.webp is a genuine frame from a November 22 development recording, not evidence of the current compositor implementation. Replace it with fresh footage before the launch campaign.

## Capture list

| Asset | Scene | Suggested duration |
| --- | --- | --- |
| desktop-preview.webp | Clean desktop, visible dock and bar, one or two well-chosen windows | Still |
| window-motion.gif | Open, close, resize, tile, drag and restore ordinary Windows applications | 6–10 s |
| illogical-impulse.webp | Full desktop with the illogical-impulse environment | Still |
| end4-pc.webp | Same composition, end4-pC environment | Still |
| workspaces.gif | Switch workspaces, open and close special workspace, show blur/acrylic | 5–8 s |
| panels.webp | Launcher, sidebar or system controls with a clean desktop | Still |
| settings.webp | Current Riceport settings, not the upstream installer | Still |
| launch-poster.webp | A still from the launch trailer, linked to the published video | Still |

## Launch trailer

45–60 seconds. Real captures, no simulated UI. Start with immediate movement, reveal Windows 11 in the first five seconds, show dynamic tiling and actual window transforms, then workspaces and shell environments. End with the Riceport mark, the claim and the repository URL.

Record the current build in 1920×1080 or native monitor resolution at 60 fps or higher if supported. Preserve the full-speed motion in the source files. A 60 fps capture does not establish 144 Hz operation; keep high-refresh claims separate from footage unless measured. Use MP4 for the trailer and short optimized GIFs or animated WebP for README previews. Keep large videos outside the Git repository, for example on a release or a public video host.

Use a clean test desktop with sample apps and neutral demo contents. Remove account names, machine identifiers, private notifications, chat messages, browser history and any secrets. Check wallpaper and music permissions before publishing. Do not record through or disable antivirus protections to obtain footage.

## Integration

Store the reviewed README assets under assets/showcase/. Replace the early desktop preview, uncomment the relevant SHOWCASE slots, and add real media links once the clips exist. Verify each image in GitHub's rendered README. Do not advertise a feature as available in a public release unless the release contains it.

For each recording, keep the build commit, Windows build, capture date and refresh rate in the production notes. Keep the trailer and promotional screenshots consistent with the distributed version.
