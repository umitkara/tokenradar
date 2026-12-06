# The main window (Step 15): navigation, page titles and the pages' empty states.

main-nav = Pages
main-nav-overview = Overview
main-nav-windows = Windows
main-nav-sessions = Sessions
main-nav-projects = Projects
main-nav-patterns = Patterns
main-nav-settings = Settings
main-nav-back = Back

## "Back" on a detail page leads to the page the user came from (Step 18e).

back-to-overview = Back to the overview
back-to-windows = Back to windows
back-to-sessions = Back to sessions
back-to-projects = Back to projects
back-to-patterns = Back to patterns
# $name is the project's or session's name.
back-to-project = Back to { $name }
back-to-session = Back to { $name }
back-to-project-item = Back to the project
back-to-session-item = Back to the session
back-to-window = Back to the window
# The window title: $page is the page's name.
main-title = { $page } – TokenRadar
main-loading = Loading…
main-load-failed = This page could not be loaded.
main-retry = Retry

## Freshness and errors (Step 18f)

# Next to the page title. $at is a time ("14:32") or a weekday and time ("Mon 14:32").
main-refreshed = Refreshed { $at }
main-refreshed-tip = When this page last read its data. How old the limit readings are is on the overview's source badge.
main-refresh = Refresh now
main-refresh-failed = Couldn't refresh; showing older data
main-section-failed = This part could not be loaded.
main-more-failed = The next rows could not be loaded.
# Step 18h: list summaries, the end of a list, copy buttons.
main-list-end = End of the list
main-summary-tip = Totals of everything these filters list, not only the rows loaded. An export with the same filters adds up to the same.
# $count is a formatted, possibly shortened number ("1.2M").
main-tokens = { $count } tokens
main-tokens-total = { $count } tokens in total
main-copied = Copied
main-copy-failed = Couldn't copy
# Next to a value computed with an older calibration.
main-stale = recomputing
main-stale-tip = Computed with an older calibration. A background pass redoes it within 15 minutes.
main-dim-tip = Low confidence: the calibration is not good enough yet, or nothing was measured.
# Column header of an API-priced cost; the tooltip says it is not a bill.
main-cost = API cost
main-cost-tip = Computed at API prices; not a bill.

## Pages that arrive in a later version.


## Charts

# Screen reader summary of a percentage chart. $name is the limit, $pct its latest value.
chart-alt = { $name }, last 7 days, latest { PCT($pct) }
chart-empty = No readings in this range yet.
# Legend and tooltip: a window that reached its limit.
chart-hit-limit = Limit reached
chart-spans = Sessions
# The tooltip's last line: a click opens the limit window under the pointer.
chart-band-open = Click to open the window
chart-select-keys = Left and right arrows move the cursor (Page Up and Page Down by a day). Hold Shift to select a range, Enter explains it, Escape clears it. Drag with the mouse to select.
explain-label = Explain the selected range
explain-hint = Drag across the chart to explain a range
explain-error = This range could not be explained.
explain-clear = Clear the selection
explain-points = { $delta } pts
explain-change = { $name } { $from } → { $to } ({ $delta })
explain-change-reset = { $name } { $delta }, reset included
explain-gap = { $name }: no change ({ $reason })
explain-gap-start = no reading at the start
explain-gap-end = no reading at the end
explain-gap-before-reset = no reading before the reset
explain-cost = { $cost } API-equivalent
explain-previous-week = Last week
explain-previous = { $week }, same stretch: { $delta }
explain-previous-gap = { $week }, same stretch: no change (readings missing)
explain-none = No Claude Code sessions in this range.
explain-sessions = Most expensive sessions in this range
explain-all = All { $n } sessions in this range →
explain-note = Only Claude Code sessions on this computer. Limits are whole numbers, so a change can be off by 1 point.
chart-span-share = Share of the weekly limit
# Screen reader name of a session in the lane. $value is its share.
chart-span-alt = { $name }: { $value }

## Overview (Step 15b)

overview-now = Now
overview-calibration = Calibration: { $level ->
        [high] high
        [medium] medium
       *[low] low
    } confidence
overview-calibration-tip = How usage counts toward this limit, learned from { $n } intervals.
overview-calibration-none = No calibration yet
overview-calibration-drift = { $dir ->
        [up] Use now counts more toward the weekly limit than before (since { $since }); relearning.
       *[down] Use now counts less toward the weekly limit than before (since { $since }); relearning.
    }
overview-estimates-only = Only estimates so far. Install the statusline bridge or allow API access for measured values.
# Explains the session lane under the chart.
overview-spans-note = The lines below are the 5 sessions with the largest share of the weekly limit: when they ran and their share. Click one to open the session.

overview-week = This week
# $at is the local day and time the weekly window started ("Wed 11:00").
overview-week-since = Week started { $at }
overview-week-rolling = Weekly window unknown; last 7 days
overview-cost = API-equivalent cost
overview-cost-value = ${ NUM($usd, 2) }
overview-cost-tip = Computed at API prices; not a bill.
overview-change = { $dir ->
        [up] ▲ { PCT($pct) }
        [down] ▼ { PCT($pct) }
       *[flat] No change
    }
overview-change-basis = against the same point last week
overview-change-none = No previous week to compare with
overview-previous = All of last week: ${ NUM($usd, 2) }
overview-tokens = Tokens
overview-token-input = Input
overview-token-output = Output
overview-token-cache-read = Cache read
overview-token-cache-write = Cache write
# A shortened count: $unit is its magnitude.
overview-count = { $unit ->
        [k] { NUM($n, 1) }K
        [m] { NUM($n, 1) }M
        [b] { NUM($n, 1) }B
       *[one] { NUM($n, 0) }
    }
# A chart axis label: whole steps without decimals ("200K"), others with one ("2.5M").
chart-axis-count = { $unit ->
        [k] { NUM($n, $d) }K
        [m] { NUM($n, $d) }M
        [b] { NUM($n, $d) }B
       *[one] { NUM($n, 0) }
    }
overview-models = Model mix
overview-model-rest = Other models
overview-week-empty = No usage this week yet.

overview-top = Top consumers
overview-top-sessions = Sessions
overview-top-projects = Projects
overview-top-share = Share of the weekly limit
overview-top-cost = API-equivalent cost this week
overview-top-trend = Cost by day of this week
overview-top-all-sessions = All of this week's sessions
overview-top-all-projects = All of this week's projects
overview-learning = Shares are split by cost for now and are approximate. They settle once calibration reaches medium confidence. Now { $level ->
        [high] high
        [medium] medium
       *[low] low
    } confidence, { $n } intervals.
overview-learning-none = Shares are split by cost for now and are approximate. They settle once calibration is learned.
overview-learning-no-week = No weekly window is known, so there are no shares; ranked by cost.
overview-stale = Shares were computed with an older calibration; they are being redone in the background.

overview-other = Other usage
overview-other-body = Usage outside Claude Code on this computer: claude.ai, Desktop, Cowork or another computer.
overview-other-ours = Our estimate
overview-other-ours-value = { PCT($pct) } of the weekly limit
overview-other-ours-share = { PCT($pct) } of all usage
overview-other-api = Anthropic's breakdown
overview-other-none = Our own estimate is computed once calibration reaches medium confidence.
overview-other-no-breakdown = The breakdown only arrives while the usage API is on.
overview-other-suspect = Our estimate is more than 10 points below the breakdown. Calibration may count usage on this computer too high.
overview-other-excess = Our estimate is above the breakdown. Claude Code on another computer also shows here as "Other".
overview-surface-claude-code = Claude Code
overview-surface-chat = claude.ai
overview-surface-cowork = Cowork
overview-surface-other = Other

overview-plan = Plan value
overview-plan-month = API equivalent this month
overview-plan-fee = { $source ->
        [user] Plan fee (yours)
       *[table] Plan fee ({ $plan })
    }
overview-plan-usd = ${ NUM($usd, 2) }
overview-plan-ratio = ×{ NUM($x, 1) }
overview-plan-ratio-label = Times the fee
overview-plan-note = These numbers are for information: computed at API prices, not your bill.
overview-plan-no-fee = This plan's fee is not known. You can enter it in the settings.
overview-plan-elapsed = { PCT($pct) } of the month gone
overview-plan-previous = Last month ×{ NUM($x, 1) } (${ NUM($usd, 2) })
overview-plan-edit = Edit plan fee

## Sessions (Step 16a)

sessions-filters = Filters
sessions-search = Search sessions
sessions-search-placeholder = Name, project, branch or session ID
sessions-range = Time range
sessions-range-today = Today
sessions-range-7d = 7 days
sessions-range-30d = 30 days
sessions-range-all = All
sessions-range-custom = Custom
# A range set by a link: from an exact moment until now. $at is the local day and time.
sessions-range-since = Since { $at }
sessions-range-since-clear = Remove this range
sessions-slot = { $day } { $from }–{ $to }
sessions-slot-daily = Every day { $from }–{ $to }
sessions-slot-tip = Only usage in this hour of the week (local time) counts, so the list adds up to the heat map cell. The impact column is hidden: a session's weekly share cannot be split by hour.
sessions-slot-clear = Remove the hour filter
sessions-span-tip = Only usage on this day (or week) counts, so the list adds up to the activity bar. The impact column is hidden: a session's weekly share cannot be split by day.
sessions-span-clear = Remove the day filter
sessions-branch-tip = Sessions whose last seen git branch is exactly this one.
sessions-branch-clear = Remove the branch filter
branch-none = No branch
branch-none-tip = Outside a git repository, or on a detached HEAD.
sessions-from = From
sessions-to = To
sessions-project = Project
sessions-project-all = All projects
sessions-project-none = No project matches.
sessions-project-unknown = Unknown project
sessions-model = Model
sessions-model-all = All models
sessions-live = Running only
sessions-sort = Sort by
sessions-sort-last-active = Last active
sessions-sort-duration = Active time
sessions-sort-cost = Cost
sessions-sort-tokens = Tokens
sessions-sort-impact = Impact
sessions-list = Sessions
sessions-col-name = Session
sessions-col-last = Last active
sessions-col-duration = Active time
# Step 18k (ADR-081): what active time counts.
sessions-active-tip = 5-minute slices with usage in the session or its subagents, each counted once. Idle time between them is left out.
# $span is the time from the first to the last activity.
sessions-active-row-tip = First to last activity: { $span }
sessions-requests = { $n ->
        [one] 1 request
       *[other] { NUM($n, 0) } requests
    }
sessions-col-models = Models
sessions-col-cost = Cost
sessions-col-tokens = Tokens
sessions-col-impact = Impact
sessions-col-subagents = Subagents
sessions-col-subagents-short = Agents
sessions-running = Running
sessions-ago = { DUR($ms) } ago
sessions-just-now = Just now
# $start and $end are local days and times.
sessions-times-tip = Started { $start }, last active { $end }
sessions-count = { $n ->
        [one] 1 session
       *[other] { NUM($n, 0) } sessions
    }
sessions-range-swapped = The start was after the end, so the days were swapped.
sessions-usd = ${ NUM($usd, 2) }
sessions-impact-weekly = Share of the weekly limit in this range. Split from usage, so it is an estimate.
sessions-impact-session = Share of 5-hour windows in this range, summed.
sessions-impact-dim = Low confidence: calibration is still learning.
sessions-deleted = Transcript deleted
sessions-deleted-tip = Claude Code deleted this session's transcript. The totals recorded before remain.
sessions-loading-more = Loading more sessions…
sessions-empty = No sessions in this range
sessions-empty-body = Sessions show up here as soon as Claude Code writes usage.
sessions-empty-filtered = No session matches these filters
sessions-empty-filtered-body = Try a longer time range or clear the search.
sessions-clear = Clear filters

## Session detail (Step 16a)

session-back = Back to sessions
session-breadcrumb = Breadcrumb
session-open-project = Open the project
session-not-found = This session is not in the database any more.
# $level is Claude Code's /effort value; unknown values are shown as they are.
session-effort = Effort: { $level ->
        [low] low
        [medium] medium
        [high] high
        [xhigh] extra high
       *[other] { $level }
    }
session-fast = Fast mode
session-fast-tip = At least one request in this session ran in fast mode.
session-chart = Over time
# $ms is how long one bar is.
session-chart-bucket = One bar is { DUR($ms) }
# $total is the formatted cost ("$4.20").
session-chart-alt = This session over time: cost stacked by model family, the main session's context, and its subagents. Total { $total }.
session-chart-empty = No cost recorded for this session.
session-chart-other = Other models
session-chart-window = Limit window
session-chart-keys = Use the left and right arrow keys to read bucket by bucket, Home and End for the ends, Enter to go to a running subagent.
session-chart-context = Context
session-chart-context-carried = Context (last request)
session-chart-context-tip = Tokens the main session sent with its last request in each bar: input plus cache. A measurement; it carries over bars without a request.
session-chart-context-pruned = Context is not available: the raw events of this session are past the retention period.
session-chart-context-partial = Context starts later than the bars: the earliest raw events are past the retention period.
session-chart-compact-auto = Auto compaction
session-chart-compact-manual = Manual compaction
session-chart-agents-more = and { $n ->
        [one] 1 more subagent
       *[other] { $n } more subagents
    }
session-chart-agents-untimed = { $n ->
        [one] 1 subagent without known times is not drawn
       *[other] { $n } subagents without known times are not drawn
    }
session-compacts = Compactions
session-compacts-tip = Times the main session's context was compacted, automatically or with /compact.
session-impact = Share of limits
session-impact-window = Window
session-impact-share = Share
session-impact-peak = Peak
session-impact-hit = Hit the limit
session-impact-yes = Yes
session-impact-no = No
session-impact-unknown = Unknown
session-impact-estimated = Estimated window, no readings.
session-impact-empty = This session touched no known limit window.
session-impact-note = Shares are split from usage and marked ≈; dim values have low confidence.
session-subagents = Subagents
session-subagents-empty = No subagents.
session-subagent-untitled = Untitled subagent
session-cache = Cache
session-cache-hit = Hit ratio
session-cache-write-5m = 5 min cache write
session-cache-write-1h = 1 h cache write
session-cache-savings = Saved
session-cache-savings-value = ≈${ NUM($usd, 2) }
session-cache-savings-tip = What the cache reads would have cost as plain input, at API prices, minus what they cost.
session-meta = Details
session-branch = Git branch
session-version = Claude Code version
session-entrypoint = Started from
session-dirs = Folders
session-dirs-none = No folder recorded. Folders and effort are only known for sessions whose transcript was still on disk when this version first read it.
session-open-dir = Open folder
session-dir-missing = This folder no longer exists.
session-dir-failed = The folder could not be opened.
session-tokens = Tokens
# Step 18h. $at is a local day and time.
session-started = Started { $at }
session-last = last active { $at }
session-id = Session ID
session-copy-id = Copy ID
session-copy-resume = Copy resume command
# $command is the command as copied.
session-copy-resume-tip = Copies "{ $command }". Run it in the session's folder: Claude Code finds sessions by folder.
session-models = Models
session-model = Model
session-efforts = Effort
# $first and $last are local days and times.
session-seen = first { $first }, last { $last }

## Projects (Step 16b)

projects-search = Search projects
projects-search-placeholder = Name or part of the path
projects-group = Group by folder
projects-hide-temp = Hide temporary folders
projects-sort-last-active = Last active
projects-sort-cost = Cost
projects-sort-impact = Weekly impact
projects-sort-sessions = Sessions
projects-hidden = { $n ->
        [one] 1 project in a temporary folder is hidden.
       *[other] { NUM($n, 0) } projects in temporary folders are hidden.
    }
# A part of the summary line, followed by the "Show them" link.
projects-hidden-part = { $n ->
        [one] 1 hidden in a temporary folder
       *[other] { NUM($n, 0) } hidden in temporary folders
    }
projects-show-temp = Show them
projects-list = Projects
projects-tree = Projects by folder
projects-col-name = Project
projects-col-path = Path
projects-col-sessions = Sessions
projects-col-last = Last active
projects-col-cost = Cost
projects-col-weekly = Weekly avg.
projects-col-trend = 8 weeks
projects-weekly-tip = Average share of a weekly limit: the project's share of every weekly window in this range, divided by the number of those windows. Split from usage, so it is an estimate.
projects-trend-tip = Cost per week over the last 8 weeks, ${ NUM($usd, 2) } in total
# A weekly share averaged per weekly window.
projects-per-week = { $value }/wk
projects-count = { $n ->
        [one] 1 project
       *[other] { NUM($n, 0) } projects
    }
projects-expanded = expanded
projects-collapsed = collapsed
projects-open-all = Open all
projects-close-all = Close all
projects-loading = Loading projects…
projects-empty = No projects in this range
projects-empty-body = Projects show up here as soon as Claude Code writes usage in a folder.
projects-empty-filtered = No project matches these filters
projects-empty-filtered-body = Try a longer time range, clear the search or show temporary folders.

## Project detail (Step 16b)

project-back = Back to projects
project-not-found = This project is not in the database any more.
project-weekly-average = Weekly average
project-copy-path = Copy path
project-weeks = Weekly impact
project-weeks-empty = No weekly window recorded yet.
project-weeks-note = Share of each weekly window, split from usage (≈). Dashed bars are estimated windows.
project-weeks-by-cost = No shares yet: calibration is still learning. The bars show each week's cost.
project-activity = Activity
project-activity-metric = Measure
project-activity-empty = No usage in this range.
project-activity-note-day = One bar per day. Click a day to list only its sessions below.
project-activity-note-week = One bar per week (Monday to Sunday) for ranges over 92 days. Click a week to list only its sessions below.
project-activity-idle = No usage
project-activity-total = Total
project-activity-click = Click to filter the sessions
project-activity-alt-day = Usage of this project per day, stacked by model family. Total { $total }.
project-activity-alt-week = Usage of this project per week, stacked by model family. Total { $total }.
project-activity-keys = Use the left and right arrow keys to read bar by bar, Enter to filter the sessions to the bar.
project-side-failed = Could not load this part. It will try again with the next update.
project-branches = Branches
project-branch = Branch
project-branches-other = { $n ->
        [one] 1 other branch
       *[other] { $n } other branches
    }
project-branches-note = The branch is the session's last seen branch: if it changed during the session, all of its cost goes to the last one.
project-branches-empty = No sessions in this range.
project-branch-filter = List only this branch's sessions
project-branch-clear = Show all branches again
project-week-estimated = estimated window
project-models-empty = No usage recorded.
project-top = Most expensive sessions
project-top-empty = No sessions.
project-sessions = Sessions

## Windows (Step 17a)

span-4w = 4 weeks
span-12w = 12 weeks
span-all = All
span-custom = Custom
windows-tabs = View
windows-tab-weeks = Weekly cycles
windows-tab-strip = 5-hour windows
windows-tab-list = List
windows-limit = Limit
windows-limit-all = All limits
windows-filters = Window filters
windows-empty = No windows in this range.
windows-col-week = Week
windows-col-days = Days
windows-col-peak = Peak
windows-col-hit = Hit the limit
windows-col-projects = Top projects
windows-col-surfaces = Anthropic's breakdown
windows-col-start = Start
windows-col-end = End
windows-col-limit = Limit
windows-col-sessions = Sessions
windows-col-cost = Cost
windows-col-other = Other
windows-hit-no = No
windows-hit-unknown = Unknown
windows-estimated = Estimated
windows-open = Current
windows-limit-five = 5-hour window
windows-days-note = Days are 24-hour slices from the reset. Their values are ≈ estimates of this computer's Claude Code use and leave out "Other", so they can add up to less than the peak.
windows-days-by-cost = There is no reliable calibration yet, so the days show cost.
windows-days-scale = The tallest bar is { $value }.
windows-day-tip = { $when } · { $value } · { $cost }
windows-day-future = { $when } · not yet
windows-day-future-short = Not yet
windows-day-share = Share of the week
windows-day-open = Click for this day's sessions
windows-days-keys = Left and right arrows move between the week's days, Enter opens a day's sessions.
windows-project-none = No project
windows-strip-none-title = This account has no 5-hour window
windows-strip-none-body = Verified Ultra accounts only have weekly limits. The weekly cycles show them.
windows-strip-legend = Fill shows the peak. A red outline means the window hit the limit; a dashed one means it is estimated.
windows-strip-days = Days
windows-block-tip = { $from }–{ $to } · peak { $peak }{ $hit ->
    [yes] {" "}· hit the limit
   *[no] {""}
}
window-close = Close
window-previous = ← Previous
window-previous-tip = The same limit's window before this one (←)
window-next = Next →
window-next-tip = The same limit's window after this one (→)
# $points: the largest session's ≈ points of the limit (the share table's figure); $top: its part
# of the window's use (Other included) or of its cost.
window-cause = { $unit ->
    [percent] { $name } took ≈{ $points } points, { $top } of this window's use
   *[cost] { $name } took { $top } of this window's cost
}{ $sessions ->
    [1] .
   *[other] ; the { $sessions } largest sessions together { $all }.
}
window-curve = Usage
window-curve-none = No readings for this window: it was estimated from the logs.
window-contrib = Session contributions
window-contrib-rest = Other sessions
window-contrib-note = Each session's share, spread over time like its cost.
window-contrib-cost = This window has no percentage to split, so contributions show cost.
window-contrib-empty = No Claude Code use in this window.
window-shares = Shares
window-share-other = Other (claude.ai, Desktop)
window-shares-empty = Not attributed yet.
# Under the shares: Anthropic's breakdown for this window. $pct is the share outside Claude Code.
window-other-breakdown = Anthropic's breakdown: { PCT($pct) } outside Claude Code.
window-shares-dim = Shares are approximate: split by cost, or with a low-confidence calibration.
window-alerts = Notifications
window-alerts-empty = No notification for this window. The log keeps 30 days.
window-alert = { $rule ->
    [threshold] Crossed { $threshold } %
    [projection] Projected to reach the limit
    [final] Last warning before the limit
    [reset] Limit reset
   *[other] { $rule }
}
window-not-found = This window no longer exists.

## Patterns (Step 17a)

patterns-filters = Pattern filters
patterns-heatmap = Week day and hour
patterns-metric = Metric
patterns-metric-percent = ≈ % weekly
patterns-metric-cost = Cost
patterns-metric-tokens = Tokens
patterns-heat-label = Usage by week day and hour, local time
patterns-cell-tip = { $day } { $hour } · total { $total } · { $days ->
    [0] no activity
    [one] average { $mean } on 1 active day
   *[other] average { $mean } on { $days } active days
}
patterns-cell-open = click or Enter for its sessions
patterns-heat-legend-low = Less
patterns-heat-legend-high = More
patterns-percent-none = There is no reliable calibration yet, so ≈ % is not available. Pick cost or tokens.
patterns-empty = No usage in this range.
patterns-percent-note = ≈ % is this computer's use estimated with the weekly calibration; usage elsewhere is not in it.
patterns-hours = Time of day
patterns-weekday = Weekdays
patterns-weekend = Weekend
patterns-hours-note = Average per weekday and per weekend day in the range.
patterns-hour-tip = { $hour } · weekdays { $weekday } · weekend { $weekend }
patterns-hour-busiest = Busiest:
patterns-hour-open = click for its sessions
patterns-hour-keys = Left and right arrows move between hours, Enter opens the hour's sessions on every day of the range.
patterns-risk = Hours with the highest limit risk
patterns-risk-none-title = No 5-hour windows
patterns-risk-none-body = This needs 5-hour windows. Verified Ultra accounts only have weekly limits.
patterns-risk-few = Not enough data yet: { $n } of { $min } windows.
patterns-risk-statement = Your windows hit the limit most often when they start between { $from } and { $to } ({ $hit } of { $n }).
patterns-risk-flat = No start hour stands out: { $hit } of { $n } windows hit the limit.
patterns-risk-hit = Hit the limit
patterns-risk-high = Reached 90 %
patterns-risk-windows = All windows
patterns-risk-tip = { $hour } · { $n } windows · { $hit } hit · { $high } at 90 % or more
patterns-risk-scale = { $n ->
        [one] The tallest bar is 1 window.
       *[other] The tallest bar is { NUM($n, 0) } windows.
    }
patterns-mix = Model mix by week
patterns-capacity = Capacity history
patterns-mix-note = Share of each week's API-equivalent cost.
patterns-mix-scale = Mix scale
patterns-mix-scale-share = Share
patterns-mix-scale-cost = Cost
patterns-mix-total = total { $cost }
patterns-mix-open = click to open the weekly window { $from } – { $to } (reset to reset, so its days differ from the column's)
patterns-mix-tip = Week of { $when } · { $parts }

## Export (Step 17a)

export-button = Export…
export-title = Export { $what ->
    [sessions] sessions
    [projects] projects
    [windows] windows
    [weeks] weekly cycles
    [window] this window
   *[daily] daily totals
}
export-format = Format
export-hide-paths = Hide project paths
export-scope = Uses the range and filters shown on this page.
export-scope-slot = Uses the range and filters shown, and only the usage in the chosen hour; the weekly and 5-hour share columns are left out.
export-scope-span = Uses the range and filters shown, and only the usage on the chosen day; the weekly and 5-hour share columns are left out.
export-scope-limit = Uses the range shown and only the chosen limit's windows.
export-scope-weeks = One row per weekly cycle in the range shown: its days, top projects, scoped peaks and the change from the week before.
export-scope-window = This window's sessions with their shares, and Other.
export-rows = { $n ->
    [one] 1 row
   *[other] { $n } rows
}
export-privacy = Usage and metadata only. No prompts or responses.
export-save = Save…
export-saved = Saved to { $path }
export-failed = The file could not be written: { $error }

## Weekly focus (Step 18g-b, ADR-077)

overview-chart = Limit use
overview-chart-range = Chart range
overview-chart-week = This week
overview-chart-7d = 7 days
overview-chart-30d = 30 days
pace-this-week = This week
# $date: the week's first day, e.g. "Nov 18".
pace-last-week = Last week
pace-week-of = Week of { $date }
pace-day = Day { $n }
# $n: how many older weeks the band spans.
pace-band = { $n } older weeks (lowest–highest)
pace-band-value = { $low }–{ $high }
pace-open = Click: open the window of { $name }
pace-now = Now
pace-empty = No weekly reading this week yet.
pace-first = Now { $now }. The comparison starts once the first week closes.
# $when: last (the week right before) | dated (an older week, $date). $before and $now are percentages.
pace-compare = { $when ->
    [last] At this point last week you were at { $before }; now { $now }.
   *[dated] At this point in the week of { $date } you were at { $before }; now { $now }.
}
pace-gap = { $when ->
    [last] No reading from this point last week; now { $now }.
   *[dated] No reading from this point in the week of { $date }; now { $now }.
}
pace-unmeasured = { $n ->
    [one] 1 estimated week without readings is not drawn.
   *[other] { $n } estimated weeks without readings are not drawn.
}
span-week = This week
windows-col-delta = Change
windows-col-delta-tip = Against the week before: peak in points, cost in percent. The open week has none.
# $delta: a signed number, e.g. "+12" or "−8". $approx: yes | no.
windows-delta-peak = { $approx ->
    [yes] ≈
   *[no] {""}
}{ $delta } pts
windows-delta-cost = cost { $approx ->
    [yes] ≈
   *[no] {""}
}{ $delta }
window-digest = Weekly summary
window-digest-peak = Peak { $approx ->
    [yes] ≈
   *[no] {""}
}{ PCT($pct) }
window-digest-stored = Stored { $date }
window-digest-stored-tip = The summary as it was when the week closed.
window-digest-recomputed = Computed later
window-digest-recomputed-tip = No summary was stored when this week closed, so it was computed from the archive now.
window-digest-dismiss = Close the summary
window-digest-open = Open the week
patterns-thresholds = Weekly threshold days
patterns-thresholds-empty = No closed week with readings yet. The first one shows here once it closes.
patterns-threshold-days = Days of the week from the reset, 1 to 7
patterns-threshold-words = Thresholds crossed
# $pct: 75 %, 90 % or 100 %; $day: 1–7 from the reset; $gap: yes when it was crossed during a gap in the readings.
patterns-threshold-crossed = { $pct }: { $gap ->
    [yes] by day { $day }
   *[no] day { $day }
}
patterns-threshold-tip = { $pct } crossed { $at }
patterns-threshold-gap-tip = { $pct } crossed during a gap in the readings, before { $at }
patterns-threshold-none = 75% not reached (peak { $peak })
patterns-threshold-none-nopeak = 75% not reached
patterns-threshold-peak = peak { $peak }
# $reached of $n weeks crossed $pct; $day is the typical day.
patterns-threshold-typical = You usually cross { $pct } on day { $day } ({ $reached } of { $n } weeks).
patterns-threshold-legend = Threshold crossed
patterns-threshold-legend-gap = Crossed during a gap
patterns-threshold-unmeasured = { $n ->
    [one] 1 estimated week without readings is left out.
   *[other] { $n } estimated weeks without readings are left out.
}
patterns-mix-single = One week in this range ({ $week }): its shares in a single bar.

## Row menu and actions (Step 18k, ADR-081)

action-menu = Actions
action-resume = Resume
action-resume-tip = Runs claude --resume in a new terminal, in the session's first folder.
action-terminal = Open in terminal
action-terminal-session-tip = In the session's first folder.
action-refused-running = The session is running; a second copy would write to the same transcript.
action-refused-transcript-deleted = Claude Code deleted this session's transcript; there is nothing to resume.

session-requests = Requests
session-requests-tip = Deduplicated model responses; subagents and advisor calls included.
session-per-request = Per request
session-thinking = Thinking within output
session-thinking-tip = Thinking tokens are billed as output and are already part of it.
session-thinking-unknown-tip = Counted only from raw events, which are deleted after the retention period; part of this session is older.
project-active-days = Active days
project-active-days-tip = Local days with usage in this range.
project-per-session = Per session
# $at is a local date.
project-first-seen = First seen { $at }
