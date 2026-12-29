# Square for Windows

Run **Square-Setup.exe** on Windows 10 or 11 x64. Setup installs for the current user and includes the conversion engines. It needs internet if the WebView2 runtime is missing. The local build is unsigned. Quit the portable app in the system tray before starting the installed copy. If you enabled sign-in startup in the portable edition, toggle it off and on from the installed copy so Windows uses the new path. Both editions use the same local data.

## Party

Only **Party** requires a Lime Studio account. Use the same email, password and, if enabled, authenticator code as on the website. **Create Account** opens [Lime Studio signup](https://limestudio.cc/signup). **Forgot Password?** opens [Lime Studio sign-in](https://limestudio.cc/signin), where you can choose password recovery. You can also request a reset email directly in Square.

Square saves the Firebase session in its encrypted local store so you stay signed in across restarts. It does not save your password. **Log out** leaves any active room and removes the saved session. Hide Party under **Settings → Tabs**.

On your first visit, set a public display name and a unique, permanent Party username. Select your profile at the bottom of Party to change your display name, upload a JPG, WebP or PNG, remove your photo, or log out. Square crops pictures to a small square before uploading them. The default picture is a user icon.

In **Friends**, enter a friend's Party username. They can accept your request when they next open Party. Once accepted, select the friend to message or call them. Use the plus beside **Parties** to create a named group. In **Members**, the owner can add accepted friends and kick members. A party can have up to six people, and you can belong to multiple parties. Group membership continues when the owner goes offline.

Party saves profiles, friendships, groups and messages in Lime Studio's Firestore database. People signed into Lime Studio can look up Party profiles. Only current conversation members can read the message history through the app. A new member can see earlier messages. Removing someone cannot take back messages they already saw. Square loads the latest 50 messages and offers **Earlier messages** for older history. Wait for the sending indicator to clear before quitting. Chat requires internet access and does not provide end-to-end encryption.

**Call** starts voice with your microphone and opens the call. Everyone in it has a tile, with a green ring on whoever is speaking, plus muted, connecting and sharing states. Select a person to pin them and set how loud they are for you. The controls mute, deafen, share a screen or leave. **Chat** returns to messages while the call continues.

People in a call are also listed under the party or friend in the sidebar. Select them to look inside before joining, then **Join now**. Speaking status is only visible from inside a call: Square measures the sound on your PC and does not store or send it. Screen sharing includes video only. Everyone in the call can see the shared content, including people who join later. Switch chats or minimize without leaving the call. Closing to the tray disconnects you. You can be in one voice call at a time. Calls use PeerJS signaling and WebRTC, which can expose IP addresses to participants. An interrupted connection may stay visible briefly.

## Square Command

Press **Alt+Space**, or use the command button in the header if another program owns the shortcut. Change the global shortcut in **Settings → General → Square Command**. Click the shortcut and press Ctrl or Alt with a letter, digit, Space or F1–F11. Shift is optional. Esc cancels and the reset arrow restores Alt+Space. A conflict keeps your previous binding. Ctrl+K focuses the in-app version. Search games, pins, collections by member, clipboard previews, Start menu apps, and common user folders. Square refreshes every two minutes while the main interface is loaded. Desktop, Documents, Downloads, Pictures, Music and Videos each have a 9,000-entry limit and five directory levels. Code projects, websites, Minecraft worlds, installed programs and folders of program data appear as a folder without their contents. Hidden items, logs, unfinished downloads and links to directories are skipped. Pin other locations manually.

Every word you type has to match. Whole words and beginnings rank first, followed by initials such as `vsc` and small typos in app and game names. Games and apps rank above files, and things you open often move up. Add a type to narrow results, such as `budget xlsx`, `cat image` or `raft folder`. Accents are optional. Unusual file types need their full name, including the extension.

Use the arrows and Enter to run a result. Ctrl+P favorites it. For indexed files and folders, Ctrl+Shift+C copies the path, F2 renames, and Shift+Delete requests removal. Check the full path and confirmation carefully. These actions change the actual file. Removing a library entry from its card only removes the reference.

Try `volmue 50`, `brightness 80`, `mute`, `unmute`, `open downloads`, or `open settings`. Brightness uses supported displays and falls back to Windows Settings. Wi-Fi and Bluetooth open their settings pages. Emptying the Recycle Bin requires confirmation.

## File checks

Square checks common Windows executable, installer and script types before launching them directly. A local Windows signature check and the Internet zone marker help identify files that need attention. Square also warns for supported files in the default Downloads folder. Cancel is the default. Run Anyway requests a normal Windows launch. Delete is offered for eligible files in Downloads and requires a second confirmation. A trusted signature cannot guarantee safety. Shortcut destinations, game launcher activity and downloads outside Square may bypass this check.

**Download Guard** is on by default and works without a browser extension. While Square runs, including in the tray, it watches the top level of your Windows Downloads folder. When any browser finishes saving a program, installer, script, shortcut or disk image there, Square shows the file name and a local signature check with **Keep**, **Delete** (Recycle Bin) and **Show in folder**. Closing the prompt keeps the file. Select **Enable** or **Disable** in Settings → General. Enable Start with Windows to stay covered after a restart. It asks after the download finishes and cannot stop a browser from opening the file first. Files saved to other folders, archives and files without the Windows Internet marker are not checked. Release files from [github.com/Tonuxy](https://github.com/Tonuxy) are never questioned: Square compares the SHA-256 of a downloaded file with the list GitHub publishes, and requests that public list only when a download may have come from GitHub. It does not read browsing history or send file names or contents.

**Browser extension (optional).** The extension in `extension/` asks before a program starts downloading, including redirects and server-assigned names. Settings → General → Browser extension → **Set up** saves it to Square's app data folder and guides you through three steps in Edge, Chrome or Brave: open the extensions page, turn on Developer mode, choose Load unpacked and paste the copied path. Browsers require those steps for extensions outside their stores. Square shows **Connected** when it works. The extension follows Enable and Disable in Square, and Square does not ask again about a file you already approved. It keeps its last setting when Square is closed. It reads downloads only, not pages, and sends nothing over the network. InPrivate windows are not covered unless you allow it there. Remove it on the browser's extensions page.

## Workspace

- **System** shows CPU, GPU, VRAM, RAM and free space on fixed drives. Click column headings to sort app groups. RAM uses private working set where available. Helper grouping, sampling intervals, driver counters and the working set fallback can cause differences from Task Manager. Disk I/O includes transfers to other devices. The close button requests a normal window close after confirmation. It never forces termination. Save your work first.
- Change volume, wallpaper or primary display mode in System. Display mode changes revert after 15 seconds unless confirmed. Direct HDR depends on driver support, Windows version and policy. Open Windows Settings for Night light, sound devices and additional display controls.
- **Widgets** has a clock, a five-day forecast, a calendar that marks your Essentials plans, system gauges, the time with week number, and the game you are playing. Drag a widget by its name. It snaps to columns and other cards slide out of the way. Hover a widget for its buttons. Reset restores the grid. Drag outside the app or click Float on desktop for an independent window. Drag its title to reposition it. Reopening the widget restores its last saved position on connected screens. Drop on Desktop panel or click Dock to edge to reserve the right edge of the desktop. Windows adjusts maximized apps. Floating widgets can shift eligible overlapping app windows to the closest free side on the same display. Windows must fit without resizing. Closing the widget attempts to restore windows you have not moved. Desktop icons remain in place. Close the panel to release the space. Weather sends the city you enter to Open-Meteo and retrieves the forecast for its coordinates.
- **Essentials** includes tasks, notes, calendar events, paint, QR codes, color conversion, timer, stopwatch and calculator. Use plus and minus to adjust hours, minutes and seconds up to 24 hours. Keep Square running for the timer alert. Notes saves Markdown as you type. Select text and use the toolbar or Ctrl+B and Ctrl+I, then choose Preview. HTML, live links and remote images are disabled.
- **Paint** includes a brush, marker, eraser, lines, shapes, a color sampler, opacity, undo and redo. Save PNG exports a copy. The color mixer accepts RGB sliders or a six-digit hex value.
- **Settings → Tabs** manages sidebar visibility. **Appearance** controls the theme, accent and faded background. After six seconds minimized, Square can unload its main webview and release the search index. Returning from the taskbar or tray recreates the view and resumes the last section. Temporary tool state can reset. Open dialogs, a selected conversion or active windows may keep more memory in use. Clipboard capture and the command shortcut keep running.

## Using Square

- **Games** scans on startup, when you return after five minutes, and on F5. It reads Steam libraries, Epic Games manifests, Roblox versions, Minecraft, GOG registry entries and registered Store apps with game metadata. Some stores do not identify every title. Use **Add game** to choose an executable or a shortcut. Selecting an LNK preserves its original arguments, including custom Modrinth profiles. Drop a game onto Games or pick multiple files at once.
- Hover or focus a cover to **Play**. Right-click for favorites, collections, rename, a custom cover or removal. Removal only changes the library. Restore hidden detected games under Settings → General. Steam art comes from your local cache. Square also extracts local Windows icons.
- **Not installed** retains missing entries. For former Steam games and signed Xbox packages with a Store ID, Square asks the official catalogs about the product and your Windows market. It checks again on Install. Steam receives an install request and Xbox titles open the matching Microsoft Store product. The store handles licenses, region, account access, payment, confirmation and installation. Offline, unverified and manual items cannot initiate installs. Square never downloads or executes a third-party installer.
- **Pins** accepts files, folders, apps and shortcuts. Add them through **Add item** or drop them into the window. Adding a pin also favorites it. Use the star to choose what appears on **Home**. Recent items reflect launches requested through Square.
- **Home** shows the game you are playing at the top, with its background and the length of the current session. Square matches open windows with installed library games every five seconds while Home or the Playing widget is visible. It works for games started outside Square. The time comes from when Windows started the game. Open launchers do not count. Steam backgrounds come from the local cache. For Xbox and Store games, Square sends the Store product ID to Microsoft's catalog once and saves the background locally. Other games use their cover or icon.
- **Collections** accepts any combination of library items. Use the plus beside Collections, then right-click an item and choose Collections to toggle membership.
- **Clipboard** is opt-in. Enable history to capture subsequent text, images and file lists while Square is running. Select an entry to copy it again. Files are stored as paths and need to remain available. History is grouped by Windows boot, with a boot-time estimate as fallback. A Windows fast startup or resume may keep the same session. Load older copies in batches of 50. Search applies to loaded previews. Text previews show up to 4,096 UTF-16 units. Copy restores the saved contents.
- **Settings** controls automatic startup, closing to tray, start page, theme and accent. Startup adds one current-user Run value named SquareLauncher. Both startup and clipboard history default to off. Right-click the tray icon and choose **Quit Square** to exit.
- Ctrl+K focuses search. Ctrl+B toggles the sidebar. Alt+Left and Alt+Right navigate. Esc dismisses dialogs or clears search.

## Convert

Choose a file or drop it on Convert. Choose world accepts an unpacked Minecraft save containing level.dat. Each run creates a new folder under Downloads / Square conversions.

Keep the installed tools folder beside the executable. Conversion runs locally on demand using embedded Python 3.12 x64, FFmpeg and ffprobe for media, Node.js for TypeScript, and Chunker CLI with its own runtime for worlds.

- Images support PNG, JPEG and WebP. JPEG flattens transparency onto white.
- Video supports MP4, MOV, QT, M4V, AVI, GIF, WebM and MKV. Audio supports WAV, MP3, M4A, OGG, FLAC, AAC and Opus. Outputs are re-encoded. GIF has no audio.
- For Minecraft, close the game before converting. The worker copies the save into a temporary directory, runs Chunker on that copy, and exports a Bedrock .mcworld or a Java ZIP. Use a separate test installation to inspect results. Some entities, generated structures or unsupported blocks may be missing. Version options reflect the bundled Chunker release.
- Use a single Litematica region for SCHEM, legacy SCHEMATIC or structure NBT. Legacy export requires matching block IDs and excludes entities and block entity data. Sponge SCHEM input supports Litematica, legacy SCHEMATIC and NBT.
- JSON to CSV accepts an object or array of objects. Treat spreadsheet formulas in untrusted CSV files with caution. Markdown exports text, headings and lists to DOCX or PDF. TypeScript transpiles to ES2022 JavaScript without executing the input.
- Safetensors export creates a GGUF tensor archive. It does not convert architecture-specific weights or tokenizers, or guarantee compatibility with inference engines. Only supported tensor types and names of up to 64 bytes are accepted.

## Local data

Square uses `%LOCALAPPDATA%\app.square.launcher\square.db` and WebView2 profile files in its app data directory. Discovery is read-only. Opening files or games invokes Windows or the registered launcher, which may change its own data.

Library records, settings, art, clipboard previews and bodies are stored as Fern 1.0 binary envelopes. A random 32-byte key is wrapped with current-user Windows DPAPI. Database schema, row identifiers, sizes, clipboard timestamps and session numbers remain visible. Copies of the database alone are not a portable backup. An attacker running as the same Windows account could access the data. Treat copied passwords and tokens as sensitive. Square respects Windows clipboard history exclusion markers when present. Pause before copying secrets and clear old history in Settings. Clearing history does not clear the live Windows clipboard or other clipboard tools.

History retains the newest 1,000 entries within a 512 MiB payload budget. Limits include 48 MiB for a single text or image clipboard block, 64 MiB decoded image size, and 4,096 file paths. Changes during very rapid copying or locked clipboard access may be missed.

## Updates

Square checks the latest stable release of [Tonuxy/Square](https://github.com/Tonuxy/Square/releases) shortly after it starts and about every six hours, and shows a window when it is newer. Choose Download, Later or Skip this version. Settings → General → **Check for updates** checks at any time. Downloads open in your browser and nothing installs by itself.

To publish an update, create a GitHub release tagged with the version, such as `2.0.0`, and attach the setup file as `Square-v2.0.0-Setup.exe` or `Square-Setup.exe`. Drafts and prereleases are ignored.

## Building locally

Install Python 3.12, static FFmpeg and ffprobe on PATH, current Node.js, Rust stable x64 MSVC, Visual Studio C++ Build Tools, a Windows SDK and WebView2. Keep the original Fern C++ files in a private directory outside the project. The default is the sibling Fern directory. Use SQUARE_FERN_DIR to specify another location.

```powershell
npm.cmd ci
pwsh -File tools/setup.ps1
pwsh -File prepare-runtime.ps1
npm.cmd run check
npm.cmd run installer
cargo test --manifest-path src-tauri/Cargo.toml --release --locked
cargo test --manifest-path src-tauri/Cargo.toml --release public_catalogs -- --ignored
cargo clean --manifest-path src-tauri/Cargo.toml -p square --release
```

`npm.cmd run installer` updates both Square.exe and Square-Setup.exe. `npm.cmd run release` updates only Square.exe. Both work while Square is open, which keeps running the old build until you reopen it. Keep Square.exe and the tools directory together for Convert. Do not share source directories, compiler outputs, symbols, test builds or the SQLite database. The native bridge compiles the supplied engines directly and exposes no general encoder or decoder interface to the webview. A local binary cannot make its implementation impossible to reverse engineer.

The optional release workflow is intended for a private repository with a trusted Windows runner labeled square-private, private source access, and a code-signing certificate available to SignTool. It requires the SQUARE_SIGNING_THUMBPRINT secret and fails before publishing if signing or verification fails.
