# Winlane

Switch windows, launch apps, and handle everyday Mac tasks from your keyboard.

Winlane is a native macOS launcher that lives in the menu bar. Hold **Command** and press **Tab** to switch to any window — minimized ones included — or press **Control + I** to search apps, files, clipboard history, saved links, snippets, projects, your calendar, and more.

- **Windows and apps** — every window is its own row, apps that are not running are still searchable, and alias letters jump straight to a window.
- **Everyday tools** — files, projects, Chrome history, clipboard history, snippets, Quicklinks, emoji, meetings, git branches, Bluetooth, and system actions.
- **Your keys** — search and switch shortcuts, app shortcuts, alias letters, and key remaps, all in one place.

| Light mode | Dark mode |
| --- | --- |
| ![Winlane search in light mode](docs/images/window-search-light.png) | ![Winlane search in dark mode](docs/images/window-search-dark.png) |

### One app instead of several apps

Winlane started as a replacement for the utilities that had piled up on one Mac. If you use any of these, Winlane covers the part of them that matters day to day:

| Instead of | Winlane |
| --- | --- |
| **Contexts** | Window switching with aliases, minimized windows, and a panel per display. |
| **Raycast** | Searching apps, files, clipboard history, snippets, Quicklinks, recent VS Code projects, Chrome history, and emoji. |
| **Caffeine** | `keep-awake`, for 30 or 60 minutes or until you turn it off. |
| **Scroll Reverser** | **Settings → Mouse Scrolling**, with mouse and trackpad directions set separately. |
| **ShowyEdge** | The input-source indicator, in the shape and color you pick. |
| **InputSourcePro** | **Settings → Input Rules**, a default or last-used input source per app. |
| **Karabiner-Elements** | **Settings → Shortcuts → Key remaps**, for plain key remaps; layers and chords are not supported. |

Each of them was a login item, a permission prompt, or a background daemon of its own; Winlane replaces them with one app and one Accessibility permission. The long version is in [Winlane: my Mac toolbox](https://catcoding.me/p/winlane/) (Chinese).

[Install](#install) · [Get started](#get-started) · [Everyday tools](#everyday-tools) · [Customize](#customize) · [Privacy](#privacy-and-permissions)

## Install

Requires **macOS 14 or later**. Builds are available for Apple Silicon and Intel Macs.

1. Download a DMG or ZIP from [GitHub Releases](https://github.com/chenyukang/winlane/releases/latest). Choose **arm64** for Apple Silicon or **x86_64** for Intel.
2. Move **Winlane.app** to **Applications** and open it.
3. Allow Winlane in **System Settings → Privacy & Security → Accessibility** so it can find and switch windows. On macOS 27, this permission is called **Device Control and Data Access**.
4. Press **Control + I** to open search, or hold **Command** and press **Tab** to switch windows.

If macOS blocks a release marked **not notarized**, verify that you downloaded it from this repository, then use **System Settings → Privacy & Security → Open Anyway**. The release page includes its signing status and checksums.

Release builds check for updates daily and ask before downloading and installing. You can also choose **Check for Updates…** from the menu bar, or turn off automatic checks in **Settings → General**. When installing an update manually, quit Winlane first and replace the app in the same location.

## Get started

### Switch between windows

Hold **Command** and press **Tab**. Keep holding Command while you select a window, then release it to switch.

| While holding Command | Action |
| --- | --- |
| **Tab** | Select the next window. |
| **Shift + Tab** | Select the previous window. |
| **A window's alias letters** | Jump directly to that window. |
| **Space** | Enter search mode. |
| **Esc** | Cancel. |

Each row is a window, so different projects or documents in the same app appear separately. With the default Recent sorting, the current window comes first and the previous window is initially selected.

Minimized windows are listed too, marked **· Minimized**: selecting one restores and focuses it, including from a full-screen app. Turn this off in **Settings → Windows → Include minimized windows**; the app itself still appears as a launch row so you can reopen it.

On multiple displays, the picker appears on every screen with a shared selection by default. In **Settings → Appearance → Display**, choose **Active display** to show search and window switching panels only on the screen under the pointer when they open. If the pointer is outside all screens, Winlane uses the focused window of the foreground app, then the main display. The panel stays on its chosen screen until reopened or that screen disconnects.

The list keeps itself current: another app coming forward, an app quitting, and a destroyed window all remove closed rows, and an open panel re-checks every few seconds. If you select a window that closed before a refresh landed, its row is removed and Winlane says so instead of asking you to refresh by hand.

The short letter labels beside windows are their **aliases**. For example, hold Command, type `g`, then release Command to switch to the window labeled `g`. Winlane assigns aliases automatically; you can set your own in Settings.

A quick **Command + Tab** switches back without showing the panel. Holding the shortcut shows it after a short delay, adjustable in **Settings → Windows**. Search opens without that delay.

### Search for what you need

Press **Control + I**, type, then use the arrow keys and **Enter** to open a result. Search finds:

- **Windows** by app name, window title, or alias.
- **Installed apps**, including apps that are not running.
- **Quicklinks** you have saved.
- **Commands**, such as `projects`, `clipboard`, or `keep-awake`.

Search tolerates common typos, such as `chorme` for Chrome. An exact window alias puts that window first. An empty search shows your windows; snippets and clipboard entries appear only after you enter their commands.

Press **Esc** or the search shortcut again to dismiss the panel. In command lists, Esc also closes the panel. Backspace only deletes text; pressing it in an empty field keeps you in the command. Use the back button to return to the main search.

These are the default shortcuts. Change them or add more in **Settings → Shortcuts**.

## Everyday tools

To use a tool, open search, type its command name, and press **Enter**. You can also give a command its own shortcut in **Settings → Shortcuts → Command shortcuts**.

### Find files

Run **`files`** to search file and folder names, including fuzzy abbreviations, or browse a path such as `~/Downloads/`. Press **Tab** to complete the selected path and continue inside a folder. Results show the name and parent folder. The panel opens with cached results while searching in the background; an empty query shows files recently opened through Winlane.

Enter a wildcard such as `~/Downloads/*.pdf` to search that folder and its subfolders, or a regular expression such as `^report.*\.pdf$`. Patterns work automatically; literal name matches rank first. Press **Control + T** to see actions and their shortcuts for the selected item.

Press **Enter** to browse into a folder or open a file, **Control + Enter** to open a folder in Finder, and **Control + Backspace** to return to the parent path. **Command + Enter** reveals the selection in Finder; **Command + Y** previews it. **Command + C** copies the file; **Command + Shift + C** copies its path. Configure search folders and clear recent items in **Settings → Files**. [File search guide](docs/files.md).

### Reopen a project

Run **`projects`** to find recent local VS Code folders and workspaces. Search by name or path, then press **Enter** to open the project and bring its window forward. VS Code launches if needed; existing windows keep their normal or full-screen layout.

The list opens with cached projects while history refreshes in the background. Winlane remembers up to 500 recent projects and shows the 25 most recent. **Command + R** forces a refresh.

Currently supports local projects in the stable VS Code app. [Project support and details](docs/projects.md).

### Switch a project branch

Run **`branch`** — or **`git branch`** or **`checkout`** — to list the local branches of the VS Code project you were working in, then press **Enter** to switch with `git switch`.

The current branch is marked with `*`, and branches checked out in another worktree are labeled. If the working tree has uncommitted changes or another worktree holds the branch, Git's own message is shown unchanged: Winlane never commits, stashes, or discards anything for you. [Branch switching](docs/git-branch.md).

### Open a website or search Google

Run **`open-url`** to search your Chrome history by domain, page title, or URL. Domain matches come first.

- **Enter** opens the first matching result, or another result you select.
- **Control + Enter** uses your typed text directly: open an address or search Google.
- With no matching result, **Enter** also opens your typed address or searches Google.

Pages open in a new Chrome tab. Cached results remain usable while history refreshes. **Command + R** reloads history. [Supported Chrome profiles and access settings](docs/open-url.md).

### Open your saved links

Add websites, files, folders, or app links in **Settings → Quicklinks**. Find them by name in the main search, or run **`quicklink`** to browse only saved links.

Turn a repeated search into a template, such as `https://example.com/search?q={Query}`. Winlane lets you fill in the value inside the search panel. Clipboard and date placeholders are also supported.

Already using Raycast? Export your Quicklinks there, then choose **Import Raycast JSON…** in Winlane's Quicklinks settings. [Templates, shortcuts, and import instructions](docs/quicklinks.md).

### Paste reusable text

Create snippets in **Settings → Snippets**, then run **`snippet`** to find and paste one into the app you were using before Winlane opened.

Use **Insert Placeholder** to add clipboard text, dates, custom fields, or `{cursor}`, which chooses where the caret lands after pasting. Fields can be single-line text, multiline text, or dropdowns, with defaults and required values. For example:

```text
Hi {argument name="Name"},

Here are the notes from {date format="yyyy-MM-dd"}:

{clipboard}
```

If a snippet needs input, fill in its fields and review the preview before pasting. Snippets use plain text. [Placeholder reference and examples](docs/snippets.md).

### Insert an emoji

Run **`emoji`**, search by an English or Chinese name such as `rocket` or `火箭`,
then press **Enter** or click an emoji to paste it into your previous app. The
chooser opens with common emoji and shows up to 100 matches; type more to narrow
the list. **Esc** closes it. You can assign a shortcut in Settings.

The emoji catalog is built into Winlane and works offline. Appearance depends on
the emoji supported by your macOS version.

### Find something you copied

Run **`clipboard`** to search copied text, links, and images. **Enter** pastes the selected entry into your previous app; **Command + C** copies it without pasting. **Command + Backspace** removes an entry from history.

Using an entry moves it to the top of the list, so the things you paste often stay within reach. Recording is on by default, keeping up to **200 entries for 7 days** on this Mac across restarts. Change retention, pause recording, turn off disk storage, or clear history in **Settings → Clipboard**.

Screenshots copied to the clipboard are included. Screenshots saved only as files are not. [Clipboard controls and privacy](docs/clipboard.md).

### See today's meetings

Run **`meeting`** — or **`calendar`** — to list today's events from the macOS Calendar. Each row shows the start time, a countdown such as **Starting in 20 minutes**, the title, and the detected join link or location. **Enter** opens the link in your browser.

The whole day is sorted by start time: finished meetings are marked **Completed**, an ongoing one **In progress**. Press **`>`** for the next day and **`<`** for the previous one, **Command + R** to refresh, and **Esc** to return to search. Winlane reads events through EventKit — it asks for Calendar access on first use and only ever displays events. [Meetings](docs/meeting.md).

### Check the date and time

Run **`date`** — or **`time`** — to show the current local date and time as a result, formatted like `2026-9-23 18:06:55`. The row keeps updating as you type, and selecting it copies the shown timestamp without pasting into another app.

### Control your Mac

| Command | What it does |
| --- | --- |
| [`keep-awake`](docs/keep-awake.md) | Prevent idle sleep for 30 minutes, 60 minutes, or until turned off. Choose whether the display stays on. |
| [`bluetooth`](docs/bluetooth.md) | List paired devices, with headphones and speakers first. Select a device and press Enter to connect or disconnect. |
| `screenshot` | Drag to select an area and copy its image to the clipboard. Esc cancels. |
| `toggle-appearance` | Switch macOS between light and dark mode. |
| `show-menu` | Reveal the macOS menu bar by moving the pointer to the screen's top edge, preserving auto-hide settings. |
| `mission-control` | Open Mission Control to choose a window or desktop. |
| `lock-screen` | Lock your Mac. |
| `sleep` | Put your Mac to sleep. |

While Keep Awake is active, a coffee badge shows its mode and remaining time. Reopening the command selects the active option without restarting its timer. Winlane releases the sleep prevention request on quit and restores the active mode on launch, keeping the original deadline. Enable **Settings → General → Launch at login** to resume automatically after a restart. Choose **Turn off Keep Awake** to clear the saved session. It prevents idle sleep, but does not override closing the lid or manually putting your Mac to sleep.

[More about built-in commands](docs/commands.md).

## Customize

Open **Settings** from the menu bar, or press **Command + ,** while using Winlane. Valid changes save automatically.

### Shortcuts, aliases, and key remaps

- **Search and switching:** change the defaults in **Settings → Shortcuts**. Use **Add Search Shortcut** for additional ways to open search; up to eight are supported. To use **Command + Space**, first reassign Spotlight or any other app using that shortcut.
- **Commands:** assign a shortcut under **Command shortcuts** to open a list such as `projects` directly. Action commands such as `lock-screen` run immediately.
- **Apps:** use **App Shortcuts** to open or activate an app without the picker.
- **Quicklinks:** select a saved link in **Settings → Quicklinks** and set its **Global shortcut**.
- **Aliases:** in **Settings → Aliases**, assign one or two lowercase letters to an app. Add an optional window-title keyword to target a particular project or document. Custom aliases stay reserved even when their target is closed.
- **Key remaps:** rewrite one key combination into another for every application, the way a keyboard remapper does. **Settings → Shortcuts → Key remaps** lists the rules, each with its own switch and an **Enable key remaps** master switch. Already using Karabiner-Elements? `python3 scripts/migrate-karabiner.py` converts plain remap rules, including their per-application exclusions. [Key remaps and migration](docs/key-remaps.md).

Shortcut conflicts show the existing binding so you can choose another combination. A conflicting edit leaves your previous valid shortcut active. A combination you gave Winlane is never taken over by a key remap, so a migrated rule cannot shadow an app shortcut you set up here.

### Appearance

Choose **Normal** or **Compact** density, system/light/dark appearance, background opacity, and optional usage hints in **Settings → Appearance**. Normal is the default. Turn on **Solid background** to replace the frosted glass material with a flat tint: it uses noticeably less graphics memory, at the cost of the blur.

### Window lists and timing

Use **Settings → Windows** to change sorting, switcher delay, whether minimized windows are listed, and which apps are excluded from results.

### Input sources and indicators

**Settings → Input Rules** lets you choose a default input source for each app, or restore the source last used in that app. Apps without an override follow your global rule.

Winlane has its own rule, set to **English** by default, shared by search, command inputs, and editors. To manage other apps, enable **automatic switching for other apps**, then add their rules. You can still switch sources manually while typing. [Input rules guide](docs/input-rules.md).

**Settings → Indicator** puts the current state on screen:

- **Input source** — a bar, name badge, circle, or rounded rectangle, with its color, size, position, and offsets. Hide it for selected sources and choose which displays show it. [Indicator options](docs/input-indicator.md).
- **Time** — enable **Always show the current time** for a small clock badge, refreshed every second and configurable the same way.
- **Keep Awake** — choose the displays, position, and X/Y offsets for the coffee badge. It appears only during an active [Keep Awake session](docs/keep-awake.md).

All three indicators follow displays and Spaces, stay visible over full-screen apps, and let clicks pass through. Move the pointer over an indicator to hide it temporarily. It reappears when the pointer moves away. The coffee badge moves aside to avoid the other indicators when space allows.

### Mouse and trackpad scrolling

Enable **Settings → Mouse Scrolling** to set mouse and trackpad directions independently, including separate vertical and horizontal reversal. You can also adjust the step size of a discrete mouse wheel.

Custom scrolling starts disabled. Quit other scroll modifiers before enabling it to avoid applying the same change twice. [Scrolling settings](docs/scrolling.md).

### Auto AppClose

In **Settings → Auto AppClose**, add an app and set a limit: **Keep windows** to cap how many it holds, **Idle (minutes)** to close a window that has gone unused for that long, or both. Visual Studio Code set to **3** keeps its three most recent windows, and Finder set to an idle time of **240** closes its windows four hours after you last used them. A single **Enable Auto AppClose** switch controls all rules and starts off; turning it off keeps your rules.

The check interval is configurable and defaults to **10 seconds**. Winlane preserves the active window and gives newly discovered windows a grace period of **twice the interval**. It uses each app's normal close button and pauses automatic closing for that app if a window remains open or needs a save decision. [Auto AppClose behavior and logs](docs/auto-appclose.md).

### Language, startup, and logs

**Settings → General** holds the rest: the interface language (System, 中文, or English), **Launch at login**, automatic update checks, and logging. Set the log level to **Debug** when you are diagnosing something, and use **Open Logs Folder** or change the log file path.

## Privacy and permissions

Winlane keeps settings, aliases, snippets, Quicklinks, and clipboard history on your Mac. Window and app searches run locally. Web searches and links open in your browser or the app you choose.

- **Window access:** Accessibility permission lets Winlane read and focus windows, handle shortcuts, and rewrite keys for key remaps. Winlane does not log your keystrokes or take screenshots automatically.
- **Clipboard history:** saved text and images are **not encrypted**. Winlane skips standard sensitive-content markers and common password managers, but cannot recognize every secret. Pause recording before copying anything you do not want retained.
- **Input rules and projects:** remembered input sources and the recent-project cache are stored locally. Filled-in snippet arguments are not saved as form history; the pasted text remains on your clipboard.
- **Files:** filename search uses Spotlight. The last 25 paths opened through Winlane are stored locally and can be cleared in Settings → Files. No file contents or search queries are saved.
- **Chrome history:** read locally when you use `open-url`, with no separate permanent history library. macOS may require Full Disk Access; Winlane shows an access-settings action if needed.
- **Calendar:** read locally when you use `meeting`, and only displayed. Winlane never creates, edits, or deletes calendar data.
- **Bluetooth:** macOS requests Bluetooth permission when you use the device command.
- **Updates:** update checks contact GitHub for release information and downloads. They do not include window titles or search terms.

See [clipboard storage and retention](docs/clipboard.md#retention-and-privacy) for details and controls.

## Troubleshooting

- **Windows are missing or will not switch:** confirm permission for the installed Winlane app in System Settings, then reopen the picker. Press **Command + R** to refresh.
- **A newly installed app is missing:** type its name in search and press **Command + R** to refresh the app list.
- **A shortcut does nothing:** check Spotlight, other launchers, and keyboard remappers for competing bindings.
- **A key remap does nothing:** the combination may belong to a Winlane shortcut, which keeps priority, or the tap may be paused while macOS is in secure input — password fields and Terminal's Secure Keyboard Entry. Quit Karabiner-Elements or another remapper while testing, or it will handle the key first.
- **Chrome history cannot be read:** follow the access-settings action in `open-url`. If you grant Full Disk Access, restart Winlane and try again.
- **Meetings are empty:** grant Calendar access when Winlane asks, then open `meeting` again.
- **An input rule does not affect another app:** enable automatic switching for other apps in **Input Rules**, then switch away from and back to that app.
- **Collect diagnostics:** choose **Debug** in **Settings → General → Logging**, then use **Open Logs Folder**. You can change the log file path here. Logs stay on this Mac; return to **Info** when finished.

For help or feature requests, choose **Feedback…** from the menu bar or [open an issue](https://github.com/chenyukang/winlane/issues). Include your macOS version, Winlane version, and steps to reproduce the problem.

## Build and contribute

Winlane is built with Rust and native AppKit controls. To build it yourself, follow the [development guide](docs/development.md) for prerequisites, signing, installation, and tests.

See [code structure](docs/architecture.md) to find the relevant modules, and [release packaging](docs/releasing.md) for distribution details.
