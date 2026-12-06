# Changelog

All notable changes to TokenRadar are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [0.2.1] - 2026-12-06

Weekly focus and capacity: whether your limit shrank or your usage changed, and which week, session or hour it came from. The main window pages are linked, honest about how fresh and how certain their numbers are, and steady while they load.

### Changed

- **Breaking:** JSON exports are now an object instead of a bare array: `{ "kind", "format": 2, "version", "generated_at", "range", "rows" }`. Scripts that read the array should read `rows`. This breaks compatibility in a patch release; it is the only breaking change.
- Export on the Windows page follows the open tab: weekly cycles give one row per week, the list gives its windows. The export dialog says what it writes and how many rows.
- Sessions: the "Duration" column is now **Active time**: the 5-minute slices with usage in the session or its subagents, each counted once. A session left open overnight no longer looks like hours of work. Sorting by it uses the new meaning; the first-to-last activity span is in the tooltip and the detail.
- Settings are a page of the main window instead of a separate window. Links from the tray, the panel and the widget open the right section.
- A session is counted in the project of the folder it started in, also when it later moved into a subfolder. Existing sessions move on the first start, which re-reads the transcripts once (about half a minute).
- The tray tooltip and the widget write estimates below 10 with one decimal (`≈3.1%`), like the main window.
- Every page shows how fresh its data is with a refresh button; low-confidence values are dimmed everywhere, and a section that fails to load says so with a retry instead of staying empty.
- Pages keep their layout across window sizes and languages and while data loads; the cards under the Patterns heat map arrive together with their data.
- Scrollbars and list row highlights follow the theme; the hovered row is visible in the light theme.

### Added

- Patterns: a **Capacity history** card per limit (weekly, 5-hour, scoped) says whether the limit's capacity changed against the previous weeks, with a band for how certain that is. The window drawer **breaks a week down** into capacity, model mix, token mix, tokens per message and volume, so a faster week shows where it came from.
- Weekly focus for accounts with only a weekly limit: the Overview's **week pace** chart compares this week with last week and the range of earlier weeks; Patterns lists **threshold days** (on which day each week crossed 75, 90 and 100 %); the Windows page has **weekly summaries** and a change column per week.
- Limit charts: drag over a range to ask what made the jump; the answer names the sessions and projects behind it (≈), and the sessions list can be filtered to that span or to an hour of any day. Every chart answers hover, click and keyboard the same way.
- Linked pages: a project opens its sessions, a window its sessions, a chart point its window. When the main window opens again, it returns to the last page with its tab, range and filters; a deep link or `tokenradar open` still wins.
- Lists: a totals line, sortable headers with direction, a project export, and more in each detail (models, sources, first and last activity).
- Sessions: the chart is now **Over time**. Under the cost bars it draws the main session's context size as a stepped line, each compaction (filled for automatic, hollow for `/compact`) and when each subagent ran. One tooltip reads all three for the same moment, also with the keyboard (←/→, Home/End). Clicking a subagent bar jumps to it in the list.
- Projects: an **Activity** card shows cost or tokens per day (per week for ranges over 92 days) by model family; click a day to list only its sessions. A **Branches** card lists cost per git branch; click a branch to filter the sessions to it. Both filters are links (`span=`, `branch=`) and exports follow them.
- Patterns: the heat map can be read with the keyboard (arrow keys, Home/End), and a cell opens the sessions of that weekday and hour. The model mix can show cost instead of share, and a week opens its weekly window.
- Windows: the drawer steps to the previous or next window (also with ← and →), says which sessions caused the peak (≈), and exports that one window. The list can be filtered by limit.
- Overview: scoped weekly limits (e.g. Fable) can be added to the chart from its legend. A click on the weekly chart opens that week's window.
- Exports: windows gain `confidence`, `stale` and `hit_at`; daily totals gain an estimated weekly share. Sessions gain `active_ms` and `requests`, projects gain `active_days` (new CSV columns come last).
- Row menus on the Sessions and Projects lists (right click, the `⋯` button or Shift+F10): resume a session with `claude --resume` in a new terminal, open a terminal or the folder, copy the ID, the resume command or the path. The session and project pages have the same actions in a row under the title. Resume is unavailable while the session runs or after its transcript was deleted.
- Sessions show their request count, cost per request, the thinking tokens inside the output and requests per model. Projects show active days, cost per session and when they were first seen.

### Fixed

- Updating while Claude Code runs the statusline no longer leaves the old CLI behind: the installer moves a running `tokenradar.exe` aside before copying the new one.
- Dependencies: `url` 2.5.9 and `cookie` 0.18.3 for security advisories RUSTSEC-2026-0592 and RUSTSEC-2026-0594. Neither reached TokenRadar: it only fetches two fixed hosts and never forks.

## [0.2.0] - 2026-11-21

Analytics: where your limits went, week by week and session by session. Every derived number is an estimate and is marked `≈`.

### Added

- **Main window** with five pages: Overview, Windows, Sessions, Projects and Patterns. Open it from the tray menu, the panel or `tokenradar open [page]`; it is created on demand and closed after a short idle time, so it costs no memory while you do not use it.
- **Overview:** this week's API-equivalent cost against the same point of last week, the model mix, tokens by kind, the sessions and projects that moved your limits most, and what your plan is worth at API prices (with the month's progress and an optional plan fee per account).
- **Sessions:** every session with its project, models, cost and share of the weekly limit, sortable and filterable, with subagents under their session. The detail shows its folders, effort and fast mode, its usage over time and its share of each window.
- **Projects:** a list and a folder tree with each project's cost and average weekly share, and a project detail with its weeks and sessions. Temporary folders (configurable in Settings) can be hidden.
- **Windows:** one row per weekly window with a seven-day strip, the peak, the day it hit the limit, the top three projects and the scoped limits (e.g. Fable). A list of all windows and a drawer with the window's percentage curve, the sessions' contributions over time and the notifications it raised. Accounts with a 5-hour window also get a 5-hour strip.
- **Patterns:** a weekday × hour heat map (≈ %, cost or tokens), the hour profile on weekdays and weekends, the hours when 5-hour windows hit the limit (with at least ten windows) and the model mix week by week.
- **Export** of sessions, windows (CSV or JSON) and daily totals (CSV) from each page, with that page's range and filters. CSV files open correctly in Excel in English and Turkish; project paths can be left out.
- **Weekly summary** notification an hour after the weekly limit resets (or on a day and time you choose): the week's peak, whether a limit filled up, API-equivalent cost, the top project and the change from the week before. If the app was closed, it comes at the next start within two days. An optional daily summary covers yesterday. Clicking a summary opens the overview; Settings → Notifications can show last week's summary at once.
- **Calibration:** TokenRadar learns how many percent of each limit a dollar of API-equivalent use costs, from the readings it saw, per model family. Estimates when no reading is fresh, the panel's details and `tokenradar doctor` use it, with its confidence.
- **Attribution:** each weekly (and 5-hour) window is split among the sessions that ran in it; use from elsewhere (claude.ai, the desktop app, another computer) shows as "Other". Weeks before the first reading are estimated from the logs and marked as such.
- **Desktop widget:** a small native strip with the limits, floating on the desktop or docked on the taskbar, without a web view.
- Accounts without a 5-hour window (ADR-041) get a single ring in the tray and no empty 5-hour rows anywhere.
- The projection warns about weekly limits a day ahead, but only when the rate is well established.
- Statusline v2: an 8-cell bar on the limit windows, scoped weekly limits (e.g. Fable), context window, API-equivalent cost and the model. Choose the segments, their order, one or two lines and the bar in Settings or in `[statusline]` in `config.toml`, with a live preview.
- Every value on the statusline keeps its source and age: app values older than 10 minutes are dimmed, and the app's estimates are never shown there.
- Experimental Claude Code mod in `integrations/claude-code/`: a band above the prompt near a limit, a toast when one is crossed (only while the app is closed) and `/radar` for every limit with its source.
- Time mark on the statusline: `│` on the bar and `⏱ 43%` show how much of the window's time has passed. Turn it off with `pace = false` or in Settings.
- The Claude Code mod warns on the band when use runs 10 points ahead of the time line (not in the window's first day), and `/radar` adds a pace line and the weekly time line.
- `tokenradar status --json` includes `locale` (`en` or `tr`), the language the CLI resolved.
- `tokenradar history --json`: each limit's stored readings in its current window, thinned to at most 168 points, read-only from the database.
- The Claude Code mod goes visual: `/radar` opens a pane with limit cards and source badges, the weekly time strip, a usage chart against the time line (SVG on the desktop, VS Code and mobile; colored cells in the terminal), live sessions and the context window. The band is one bordered line with a mini bar and a Details button, and says once when a window resets. Without the statusline bridge, the mod shows a short status entry.
- The installer ships the Claude Code mod. Install or remove it from onboarding, Settings → Data sources or `tokenradar mod install|uninstall`: TokenRadar adds its folder to `env.CLAUDE_CODE_PLUGIN_DIRS` in Claude Code's `settings.json`, with a diff, confirmation and backup. Uninstalling TokenRadar takes it out again. Left at its default, the mod uses the CLI installed with the app.
- Statusline v3: the line is a list of items, each with its own format, label and color. New items for tokens, durations, lines changed, vim mode, agent, version, session id, the folder, the project folder and the git branch (read from `.git/HEAD`, no git process), plus line breaks, separators and custom text. Powerline and rounded Powerline themes, `color = "auto" | "always" | "never"`, five built-in presets and TOML export/import of the `[statusline]` table. Existing configs draw the same line as before.
- The tray panel has a second view, **Details**, next to the summary: each limit with its own source, projection and pace against the time gone, the weekly time strip, a usage chart against the time line, and the sessions with their API-equivalent cost and share bars. The panel opens on the view you chose last. The summary's bars gain the time mark.
- Statusline layout: separators are items you can remove one by one, a `space` item adds 1–8 blank columns, and a `flex` item fills the free width so that what follows sits on the right, or in the middle between two. A new **Split** preset puts the limits on the left and the model, folder and branch on the right. `margin` keeps extra columns free on the right. Existing configs get their separators as items when read and look as before.
- The statusline has its own Settings page with a live terminal preview, automatic saving and undo. Lines are cards: add and remove lines, drag items between them, and set a space's width, a separator's glyph (or every separator's at once) and the right margin there. Adding a value next to another value puts a separator between them.
- New statusline items: **daily budget** (what is left of the weekly limit per remaining day, `20%/day`), **burn rate** (the session's API-equivalent cost per hour, after five minutes), **cache ratio** (how much of the last request came from the prompt cache), the **session name** and the **output style**. The Detailed preset adds the daily budget.
- Limits and the context window can show what is **left** (`58% left`); the context window also the **tokens left** (`124k left`). A limit can show its reset as a local **clock time** (`Tue 04:20`) instead of a countdown. Bars come in 4, 8 or 12 cells and in three styles (blocks, thin, dots); the editor shows a sample of each.
- New statusline item **compactions**: how many times the session was compacted (`⟲ 3`, or `⟲ 2 auto 1 manual`), and the auto-compact window when you set one in Claude Code's settings or environment (`· 300k`, `· auto off`). The count needs the app running; without it, only the setting shows.
- Terminal font helper in the statusline settings: see whether a Nerd Font is installed, download and install CaskaydiaMono Nerd Font Mono (Nerd Fonts 3.5.1, checked against pinned SHA-256 hashes, for your Windows account only, no administrator rights) after you confirm, and select it in Windows Terminal or VS Code with a diff, confirmation and backup. Each terminal has its own undo, and **Restore previous state…** puts back every terminal font TokenRadar changed and removes the font it installed, after one summary. The statusline tells the app which terminal it runs in (Windows Terminal, VS Code or another), never more.
- Statusline icon sets: `icons = "unicode"` puts a few plain symbols in place of the labels (`⇡ 76k ⇣ 1.2k`, `⌂ alpha`), `icons = "nerd"` gives every value a Nerd Font icon. Your own label always wins, and `≈`, `API` and dimmed values look the same in every set. Pick the set in the statusline settings; the editor says when the font cannot draw it. Export and Import are now the two icon buttons at the end of the toolbar, and Presets sits next to Restore default.
- Two new bar styles: **capsule**, a rounded bar from Nerd Fonts 3.4+ glyphs that also draws inside Powerline blocks, and **solid**, colored background cells that need no special font. Both mark the time gone inside a cell, so the bar keeps its width.
- New statusline items from Claude Code's newer statusline fields: the session's **effort** (`high`, optionally with `fast` and `no thinking`), the **cache timer** (the local time the prompt cache goes cold, `cache →14:32 1h`), **cache misses** with the likely cause of the last one, the **recache cost** (`if cold 45k`), the **spend limit** behind a Claude apps gateway (`$ 42%` or `$21/$50`, with its reset), the open **pull request** with its review state (`#123 ✓`, GitLab `!45`), the **worktree** and the **repository** (`owner/name`). The model can show its effort, the folders the number of added folders (`alpha +2`) and the cache ratio the whole session's ratio. The Detailed preset adds effort and the cache timer.
- Optional **live refresh** of the statusline every 5, 10 or 30 seconds (off by default), set on the statusline page: Claude Code redraws the line on that timer, so countdowns keep moving while a session is idle. TokenRadar changes only `statusLine.refreshInterval` in `settings.json`, with a diff, confirmation and backup, and keeps your other `statusLine` keys. A repeated, unchanged reading is not written to the spool again.
- New statusline item **git status**: staged, modified and untracked files, conflicts and the distance to the upstream (`+2 ~3 ?1 ⇡1`, or `✓` when clean), a single dirty mark, or ahead and behind alone. The app runs `git status` in the background without taking git's optional index lock, at most every five seconds per repository; the item is hidden while the app is not running. Untracked files can be left uncounted for very large repositories (`??`), and the app does so by itself when git is too slow.
- The cache timer can show the time left (`4m`, `1m12s`) instead of the clock time.

### Changed

- **The database moves to schema v5.** On first start the app reads every transcript once more (for compactions, folders, effort and fast mode); this takes about as long as the first indexing. Version 0.1.0 cannot open the new database: to go back, delete the database and let 0.1.0 index again.
- When the status line and the usage API report whole percentages that disagree by rounding, the higher reading wins, so a limit never looks lower than it is.
- Sources that report whole percentages get their burn rate from the moments the value steps up, instead of from noisy differences.
- The statusline leaves the last four columns free, which Claude Code cuts with `…`, and measures glyph widths per terminal cell.
- The statusline drops the pie glyph; the bar takes its place. Without color (`NO_COLOR`) or in a narrow terminal the bar is left out.

### Fixed

- The tray panel scrolls when its content is taller than the window; before, many sessions were cut off at the bottom.
- Stored costs are recomputed when the price table changes, and models without a price are listed in the panel and in `tokenradar doctor` instead of being counted as free.

## [0.1.0] - 2026-10-30

The first public release: Claude Code's usage limits in the Windows tray.

### Added

- Tray icon with two rings: the weekly limit (outer) and the 5-hour window (inner), with the exact numbers and reset times in the tooltip.
- Tray panel: both windows, reset times, a projection of when a limit fills up, running sessions and the source of every number.
- Limit sources in order of trust: Claude Code's status line (`rate_limits`), the usage API (only with your consent) and an estimate from local logs, marked `≈`.
- Statusline bridge: `tokenradar statusline install` shows the change to `~/.claude/settings.json`, asks, keeps a backup and chains to an existing status line command.
- Incremental indexer for Claude Code's local logs that reads only usage and metadata fields.
- Notifications: thresholds, a projection warning, a last warning before full, reset announcements and quiet hours. Clicking a notification, also from the Action Center, opens the panel.
- Settings, a first-run onboarding window and a tray-pin helper.
- CLI: `status`, `limits`, `sessions` (with `--json`), `doctor` (privacy-safe diagnostics bundle) and `path add|remove`.
- Per-user installer that puts the CLI on the user `PATH`, and a portable zip.
- Signed automatic updates from GitHub Releases: a daily check that can be turned off, installed only when you click "Install and restart".
- English and Turkish UI.

[Unreleased]: https://github.com/umitkara/tokenradar/compare/v0.2.1...HEAD
[0.2.1]: https://github.com/umitkara/tokenradar/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/umitkara/tokenradar/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/umitkara/tokenradar/releases/tag/v0.1.0
