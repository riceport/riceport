# Riceport showcase — launch media

The README has reserved media positions. The existing desktop-preview.webp is a genuine frame from a November 22 development recording, not evidence of the current compositor implementation. Replace it with footage of the exact 1.0.0 build before promoting that build as the one shown.

## Capture list

| Asset | Scene | Suggested duration |
| --- | --- | --- |
| desktop-preview.webp | Windows desktop with two or three tiled and floating apps showing the window manager | Still, hero image |
| desktop-clean.webp | Clean desktop showing the current bar, dock and wallpaper | Still |
| end4-pc.webp | The other desktop environment at the same resolution | Still |
| window-motion.gif | Optional real excerpt of window tiling and animated movement | 6–8 s |
| launch-poster.webp | Optional still from the launch trailer, linked to the finished video | Still |
| setup-options.webp | Real Riceport 1.0.0 installer environment-selection screen, captured in the Windows 11 test VM | Still, already available |

## Launch trailer

45 seconds, one continuous edit assembled from genuine captures, no simulated UI. Show window motion immediately, reveal Windows 11 in the first five seconds, demonstrate dynamic tiling and actual window transforms, then workspaces and the two shell environments. End with the Riceport mark, the claim and the repository URL.

Record the current build in 1920×1080 or native monitor resolution at 60 fps or higher if supported. Preserve the full-speed motion in the source files. A 60 fps capture does not establish 144 Hz operation; keep high-refresh claims separate from footage unless measured. Use MP4 for the trailer and short optimized GIFs or animated WebP for README previews. Keep large videos outside the Git repository, for example on a release or a public video host.

Use a clean test desktop with sample apps and neutral demo contents. Remove account names, machine identifiers, private notifications, chat messages, browser history and any secrets. Check wallpaper and music permissions before publishing. Do not record through or disable antivirus protections to obtain footage.

## Integration

Store the reviewed README assets under assets/showcase/. Replace the early desktop preview, uncomment the relevant SHOWCASE slots, and add real media links once the clips exist. Verify each image in GitHub's rendered README. Do not advertise a feature as available in a public release unless the release contains it.

For each recording, keep the build commit, Windows build, capture date and refresh rate in the production notes. Keep the trailer and promotional screenshots consistent with the distributed version.
