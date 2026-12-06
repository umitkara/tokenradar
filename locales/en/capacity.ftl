# Capacity history and the week breakdown (Step 18n, ADR-087). Loaded with the two components,
# not in the main window's first paint.

capacity-limit = Limit
capacity-limit-weekly = Weekly
capacity-limit-five = 5-hour
# $name: the scoped limit's model, e.g. "Fable".
capacity-limit-scoped = { $name }

## Breakdown in the window drawer

why-title = Why this week differs from the one before
why-against = Compare with
why-against-previous = Week before
why-against-average = 4-week average
# $before, $after: percent of the limit; $delta: signed points ("+12", "−8"); $approx: yes | no.
# $compared: previous | average | same_moment.
why-change = { $compared ->
    [average] Average of earlier weeks { $before }, this week { $after }:
    [same-moment] Last week at this point { $before }, now { $after }:
   *[previous] Week before { $before }, this week { $after }:
} { $approx ->
    [yes] ≈
   *[no] {""}
}{ $delta } points
# $n: weeks averaged.
why-average-weeks = { $n ->
    [one] Average of 1 week.
   *[other] Average of { $n } weeks.
}
why-early = Too early: an open week is compared once it has 3 active days or 15 points.
why-no-reference = No earlier week to compare with yet.
why-no-usage = One of the weeks has no messages or no points: nothing to split.
why-ring-capacity = Capacity
why-ring-model-mix = Model mix
why-ring-token-mix = Token type mix
why-ring-tokens-per-message = Tokens per message
why-ring-volume = Messages (volume)
why-token-input = Input
why-token-output = Output
why-token-cache-read = Cache read
why-token-cache-write5m = Cache write, 5 min
why-token-cache-write1h = Cache write, 1 h
why-token-other = Other prices
# $points: "≈ +3.2".
why-points = { $points } pts
why-no-measure = no measurement
why-largest = Largest:
# One ring's reading. $before / $after are already formatted.
why-read-capacity = Capacity: 1 % of the limit stood for { $before } → { $after } of weighted cost
why-read-model-mix = Model mix: weighted price per token { $change }
why-read-token-mix = Token type mix: cost over base cost { $before } → { $after }
why-read-token-mix-scoped = Token type mix: cost per million tokens { $before } → { $after }
why-read-tokens-per-message = Tokens per message: { $before } → { $after }
why-read-volume = Messages: { $before } → { $after }
# $name: token type; $before/$after: ratio to the base cost.
why-read-token = { $name }: cost over base cost { $before } → { $after }
why-read-points = { $points } points
why-read-no-measure = Capacity: no measurement (an estimated week). What the other rings do not explain is left here, without a number.
# $usd: "$4.10".
why-usd-point = ≈{ $usd } / pt
why-usd-mtok = ${ NUM($usd, 2) } / M tokens
why-ratio = { NUM($n, 2) }×
why-keys = Use the up and down arrow keys to read ring by ring, Home and End for the ends, Escape to go back to the largest.
# $family: model family; $messages: count; $points: signed "≈ −9"; $more: more | less.
why-counterfactual = Had the { NUM($messages, 0) } { $family } messages cost as much as that week's average Opus message, the week would have used { $points } points { $more ->
    [more] more
   *[less] less
}.
why-note = Every part is an estimate (≈); together they make up the whole change. The work unit is the message: conversation content is never read, so "the same work" cannot be checked directly.
why-note-subagents = Messages include subagent messages.
why-note-estimated = One of the weeks is estimated: capacity cannot be told apart from the rest and is shown without a number.
why-note-scoped = A scoped limit counts one model, so there is no model mix.
why-note-five = Points are the sum of the 5-hour windows' peaks that reset within the week.

## Capacity history on the patterns page

capacity-chart = Capacity per period
# $change: signed percent ("+3%"); $approx: always estimates.
capacity-verdict-unchanged = Capacity unchanged: the latest period is ≈{ $change } against the earlier ones.
capacity-verdict-narrowed = Capacity narrowed: ≈{ $change }. One percent of the limit stood for less usage than before.
capacity-verdict-widened = Capacity widened: ≈{ $change }. One percent of the limit stood for more usage than before.
capacity-unknown-low-usage = Can't tell: too little usage, even four periods pooled.
capacity-unknown-no-history = Can't tell: not enough history to compare with yet.
# $change: signed percent or empty.
capacity-unknown-unclear = Can't tell: the change ({ $change }) is between 10 % and 15 %, or the bands overlap.
capacity-unknown-retired = This limit is no longer on the account. Its history stays readable.
capacity-unknown-not-measured = Can't tell: only estimated windows, no measured period.
capacity-unknown-no-calibration = Can't tell: no calibration yet, and usage is spread over several models. Without weights a shift between models would read as a capacity change.
# $n: periods behind the reference.
capacity-reference = { $n ->
    [one] Compared with 1 earlier period.
   *[other] Compared with the median of { $n } earlier periods.
}
capacity-pooled = The last 4 periods were pooled and compared with the 4 before: one period held too little.
capacity-latest = Latest measured: { $value } of weighted API-equivalent cost per percent.
capacity-alpha-equal = No calibration: every model weighs the same, low confidence.
capacity-alpha-weekly = Model weights from the weekly limit's calibration.
capacity-retired = No longer on the account
capacity-five-note = The 5-hour limit is measured over all of a week's windows together. It has not been checked on real data with a 5-hour window.
capacity-surfaces-none = This limit has no split by surface: use on claude.ai can't be told apart.
capacity-note = Only Claude Code on this computer is counted: claude.ai or another computer makes capacity read low. Independent of the page's range: the last 16 periods.
capacity-legend-band = Band
capacity-legend-reference = Reference
capacity-legend-pooled = Pooled
capacity-legend-plan = Plan change
# The reading row. $range: the period's dates.
capacity-read-measured = { $range }: { $value } per percent ({ $low } – { $high }) · { NUM($points, 0) } points over { $days } days
capacity-read-thin = { $range }: too little to measure ({ NUM($points, 0) } points over { $days } days; needs 20 points over 3 days)
capacity-read-estimated = { $range }: no measurement (estimated window)
capacity-read-empty = { $range }: no usage
capacity-read-open = open
capacity-read-plan = plan changed
# $points: points used outside Claude Code.
capacity-read-surfaces = ≈{ NUM($points, 0) } points elsewhere: may read low
capacity-read-latest = Compared:
capacity-keys = Use the left and right arrow keys to read period by period, Home and End for the ends, Escape to go back to the compared period.
capacity-empty = No period with readings yet.
