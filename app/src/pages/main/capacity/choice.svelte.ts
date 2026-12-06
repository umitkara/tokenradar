// The limit the capacity card and the week breakdown show, shared by both and kept while the
// window lives (Step 18n): picking Fable on the patterns page also opens drawers on Fable.
// The comparison of a closed week (previous or 4-week average) is kept the same way.

import type { Against, LimitRef } from "../../../lib/ipc/bindings";

export const WEEKLY: LimitRef = { kind: "weekly_all", scope: null };

export const capacityChoice = $state<{ limit: LimitRef; against: Against }>({
  limit: WEEKLY,
  against: "previous",
});
