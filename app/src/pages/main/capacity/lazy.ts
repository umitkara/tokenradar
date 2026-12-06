// The capacity card (patterns page) and the week breakdown (window drawer), each loaded on first
// use together with the messages of the language in use (Step 18n). The pages await the code with the data, so the
// first paint already has it and nothing moves when it arrives.

import type { Component } from "svelte";
import type { Locale } from "../../../lib/i18n/format";
import { extendI18n, locale } from "../../../lib/i18n/i18n.svelte";
import type {
  Against,
  CapacityHistory,
  CapacityLimit,
  LimitRef,
  WeekBreakdown,
} from "../../../lib/ipc/bindings";

export type CapacityCardComponent = Component<{
  history: CapacityHistory;
  limits: CapacityLimit[];
  onlimit: (limit: LimitRef) => void;
  busy?: boolean;
}>;

export type WeekWhyComponent = Component<{
  data: WeekBreakdown;
  limits: CapacityLimit[];
  against: Against;
  onlimit: (limit: LimitRef) => void;
  onagainst: (against: Against) => void;
  busy?: boolean;
}>;

const loaders: Record<Locale, () => Promise<readonly string[]>> = {
  en: async () => (await import("./catalog-en")).messages,
  tr: async () => (await import("./catalog-tr")).messages,
};
const messages = new Map<Locale, Promise<void>>();
let card: Promise<CapacityCardComponent> | null = null;
let why: Promise<WeekWhyComponent> | null = null;

/**
 * One language's messages, once (ADR-084, ADR-088): the components call it again when the
 * language changes, and show the old language's text until the new one is in.
 */
export function loadMessages(l: Locale = locale()): Promise<void> {
  let pending = messages.get(l);
  if (!pending) {
    pending = loaders[l]().then(
      (m) => extendI18n({ en: [], tr: [], [l]: m }),
      (error: unknown) => {
        messages.delete(l);
        throw error;
      },
    );
    messages.set(l, pending);
  }
  return pending;
}

export function loadCapacityCard(): Promise<CapacityCardComponent> {
  card ??= Promise.all([import("./CapacityCard.svelte"), loadMessages()]).then(
    ([m]) => m.default as CapacityCardComponent,
  );
  return card;
}

export function loadWeekWhy(): Promise<WeekWhyComponent> {
  why ??= Promise.all([import("./WeekWhy.svelte"), loadMessages()]).then(
    ([m]) => m.default as WeekWhyComponent,
  );
  return why;
}
