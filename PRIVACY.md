# Privacy

Riceport does not intentionally collect analytics or send usage telemetry to its maintainers. Settings, notes, to-dos, local AI chat history and logs are stored under `%LOCALAPPDATA%\Riceport` (including `rices`, `global.json`, `user`, `state` and `logs`). API credentials use Windows Credential Manager. Online features may transmit data as described below.

Some features talk to other services over the internet. This page documents known network-dependent features inherited from Illogical Windows and added by Riceport. It is not an exhaustive independent network audit. Each of those services has its own privacy policy.

## Automatic

These happen without you opening a feature.

- **Update check (ii).** Once at startup and then once a day, Riceport asks GitHub (`api.github.com`) for Riceport releases. The request carries no personal data beyond what any web request does (your IP address). Both the check and its notification can be turned off in Settings → About, with the "Check for updates automatically" and "Notify me when a new version is available" switches.
- **Update check (setup).** Every time you open `riceport-setup.exe`, it asks GitHub for the latest release. If its own copy is older, it downloads the newer setup from the GitHub release, checks it against the SHA-256 that GitHub publishes, and reopens with it. It doesn't do this when uninstalling.
- **App updates count.** At startup and every 2 hours, Riceport runs `winget upgrade` to count apps with updates. winget contacts its configured sources (Microsoft's by default). Turn it off in Settings → Services → App updates, with the "Count apps with available updates" switch.
- **Weather (off by default).** If you turn the weather widget on, Riceport asks `wttr.in` for the forecast of the city you typed, every 10 minutes by default.

- **Native window components:** when Windows debug symbols are needed for native desktop integration, Riceport can request matching public symbols from the Microsoft symbol server (`msdl.microsoft.com`). The request identifies the required symbol file and exposes ordinary connection metadata to Microsoft.

## Only when you use a feature

- **AI chat:** your messages, the system prompt and any file you attach go to the provider you pick:
  - Google Gemini (`generativelanguage.googleapis.com`);
  - OpenRouter (`openrouter.ai`);
  - Mistral (`api.mistral.ai`);
  - a local Ollama or vLLM server, which stays on your PC.

  The system prompt includes the date, your desktop and the active window's app name. API keys are kept in Windows Credential Manager and sent only to their provider.
- **AI usage tab** (Cheatsheet): while this tab is open, Riceport reads the sign-in token that Claude Code or Codex already saved on your PC and sends it only to that tool's company (`api.anthropic.com` or `chatgpt.com`) to show your plan usage. It does this every 60 seconds while the tab is open. Without those tools nothing is sent.
- **Translator** (sidebar, off by default) and **screen translator:** the text to translate goes to Google Translate (`translate.googleapis.com`). The text recognition for the screen translator runs on your PC.
- **Music recognition:** while it's listening, a short audio fingerprint of what is playing goes to Shazam through the bundled SongRec.
- **Lyrics:** the title, artist and length of the song that is playing go to `lrclib.net` while the lyrics are on screen.
- **Image search** from the screenshot tool: the region you selected is uploaded to `uguu.se` (an anonymous file host), and your browser opens Google Lens with that link.
- **Web search:** your browser opens your search engine (Google by default) with what you typed.
- **Wallpapers and images:** your search terms go to the service you browse:
  - Wallhaven;
  - Unsplash or Pexels, with your API key;
  - Konachan or osu! (random wallpaper buttons);
  - the curated lists on GitHub;
  - the booru sidebar (yande.re, Konachan, Zerochan, Danbooru, Gelbooru, waifu.im, alcy.cc). For Zerochan, your configured username is sent if you set one.
- **Favicons:** when a search result or an AI answer shows a link, its domain is sent to Google's favicon service (`www.google.com/s2/favicons`) to get the icon.
- **Community presets:** Settings → Profile reads the preset list from GitHub. Publishing a preset uses your GitHub sign-in and creates a pull request with the files you chose.
- **Web apps:** when you add a website as an app, Riceport loads that site and its icon.
- **Auto EQ** (off by default, needs your own Last.fm key): the artist and title of the song playing in Spotify or YouTube go to Last.fm on each track change, to pick a genre preset.
- **Updating from the notification:** the new setup is downloaded from the GitHub release.
- **Setup options:**
  - the setup downloads the release from GitHub;
  - it can install the terminal tools, PowerShell 7 and FFmpeg with winget;
  - if necessary, setup can obtain App Installer/winget from Microsoft; Windows 10 is not a supported Riceport release target.

- **Community:** the Discord card opens an external Discord invite in your browser. Discord handles any subsequent sign-in, membership and usage under its own policies.

## Report a problem

Settings → About → "Report a problem" creates a local ZIP in `Documents\Riceport\reports` (or the temporary directory if that location is unavailable). The report may contain logs, system details and, if requested, crash dumps. The tool attempts to scrub user-identifying paths, but review the archive before sharing it. You decide whether to upload it.

## Questions

Open an issue at https://github.com/riceport/riceport/issues.
