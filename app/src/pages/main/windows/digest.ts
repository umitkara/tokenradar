// The weekly summary as text (Step 18g-b, ADR-077): the same messages (`notify.ftl`) and the
// same rules as the notification (`weekly_text` in crates/tokenradar-core/src/notifier/digest.rs),
// so the drawer and the windows page say what the toast said. Stored summaries are fields; the
// text is made here, in the current language. Keep the two in step.

import { signed, weekdayClock } from "../../../lib/i18n/format";
import { hour12, locale, t } from "../../../lib/i18n/i18n.svelte";
import type { WeeklySummary } from "../../../lib/ipc/bindings";
import { usd } from "../../panel/detail";

export interface SummaryText {
  title: string;
  /** Limits hit; cost and top project; the change against the week before (when known). */
  lines: string[];
}

/**
 * `last`: the summary of the week that just ended, titled like the toast ("Last week: peak …").
 * Any other week's title names no week ("Peak …"); its card carries the dates.
 */
export function summaryText(d: WeeklySummary, last: boolean): SummaryText {
  const approx = d.estimated ? "yes" : "no";
  const pct = d.peak_percent == null ? null : Math.round(d.peak_percent);
  const title = last
    ? pct != null
      ? t("digest-weekly-title", { pct, approx })
      : t("digest-weekly-title-nopct")
    : pct != null
      ? t("window-digest-peak", { pct, approx })
      : t("window-digest");

  const lines: string[] = [];
  // Line 1: did a limit fill up.
  const hits: string[] = [];
  if (d.five_hour) {
    hits.push(t("digest-five-hour-hits", { hit: d.five_hour.hit, windows: d.five_hour.windows }));
  }
  if (d.hit_limit === true && d.hit_at != null) {
    const at = new Date(d.hit_at);
    hits.push(
      t("digest-weekly-hit-at", {
        at: weekdayClock(locale(), at.getDay(), at.getHours(), at.getMinutes(), hour12()),
      }),
    );
  } else if (d.hit_limit === true) {
    hits.push(t("digest-weekly-hit"));
  } else if (d.hit_limit === false) {
    hits.push(t("digest-weekly-not-hit"));
  } else {
    hits.push(t("digest-weekly-hit-unknown"));
  }
  for (const s of d.scoped ?? []) {
    const name = s.scope.model ?? s.scope.surface ?? "";
    if (s.hit_limit === true) hits.push(t("digest-scoped-hit", { name }));
    else if (s.peak_percent != null) {
      hits.push(
        t("digest-scoped-peak", {
          name,
          pct: Math.round(s.peak_percent),
          approx: s.estimated ? "yes" : "no",
        }),
      );
    }
  }
  lines.push(hits.join(" · "));

  // Line 2: cost and the top project.
  const spend = [t("digest-cost", { usd: usd(d.cost) })];
  const project = d.top_project?.project?.name;
  if (project) spend.push(t("digest-top-project", { name: project }));
  lines.push(spend.join(" · "));

  // Line 3: against the week before (the backend's `change`, the weekly cycles' column).
  const change = d.change;
  if (change) {
    const parts: string[] = [];
    if (change.peak_points != null) {
      parts.push(t("digest-delta-peak", { delta: signed(locale(), change.peak_points, false) }));
    }
    if (change.cost_percent != null) {
      parts.push(t("digest-delta-cost", { delta: signed(locale(), change.cost_percent, true) }));
    }
    if (parts.length > 0) lines.push(t("digest-delta", { parts: parts.join(", ") }));
  }
  return { title, lines };
}
