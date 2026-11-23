<!--
  A weekly summary (Step 18g-b, ADR-077): the toast's lines (`digest.ts`), with where they come
  from. A stored summary is the week as it was when it closed; a recomputed one was made from
  the archive now (no summary was stored then), and says so. Loaded lazily with the
  notification's messages (`digestCatalog.ts`).

  - On the windows page: the latest week's card, with a link to its drawer and a close button.
  - In a weekly window's drawer: that week's summary, first.
-->
<script lang="ts">
import { shortDate } from "../../../lib/chart/model";
import { locale, t } from "../../../lib/i18n/i18n.svelte";
import type { WeeklySummary } from "../../../lib/ipc/bindings";
import { summaryText } from "./digest";

interface Props {
  summary: WeeklySummary;
  /** The week that just ended: titled like the toast. */
  last: boolean;
  /** Its drawer (the windows page's card). */
  href?: string;
  ondismiss?: () => void;
}

let { summary, last, href, ondismiss }: Props = $props();

const text = $derived(summaryText(summary, last));
const dates = $derived(
  `${shortDate(locale(), summary.starts_at)} – ${shortDate(locale(), summary.resets_at)}`,
);
</script>

<section class="digest" aria-label={t("window-digest")}>
  <header>
    <h3>{text.title}</h3>
    <span class="dates">{dates}</span>
    {#if summary.recomputed}
      <span class="tag dashed" title={t("window-digest-recomputed-tip")}>{t("window-digest-recomputed")}</span>
    {:else}
      <span class="tag" title={t("window-digest-stored-tip")}>
        {t("window-digest-stored", { date: shortDate(locale(), summary.generated_at) })}
      </span>
    {/if}
    <span class="grow"></span>
    {#if ondismiss}
      <button type="button" class="dismiss" aria-label={t("window-digest-dismiss")} title={t("window-digest-dismiss")} onclick={ondismiss}>
        <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
          <path d="M4 4l8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" />
        </svg>
      </button>
    {/if}
  </header>
  {#each text.lines as line, i (i)}
    <p>{line}</p>
  {/each}
  {#if href}
    <a class="open" {href}>{t("window-digest-open")}</a>
  {/if}
</section>

<style>
  .digest {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: var(--space-3);
    border: 1px solid var(--stroke);
    border-radius: var(--radius-card);
    background: var(--surface-1);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
    margin-bottom: var(--space-1);
  }
  h3 {
    margin: 0;
    font: var(--type-body-strong, var(--type-body));
    font-weight: 600;
  }
  .dates {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .tag {
    font: var(--type-caption);
    color: var(--text-2);
    border: 1px solid var(--stroke);
    border-radius: 999px;
    padding: 0 var(--space-2);
  }
  .tag.dashed {
    border-style: dashed;
  }
  .grow {
    flex: 1 1 0;
  }
  p {
    margin: 0;
    font: var(--type-body);
    color: var(--text-1);
  }
  .open {
    margin-top: var(--space-1);
    font: var(--type-caption);
    color: var(--text-2);
  }
  .open:hover {
    color: var(--text-1);
  }
  .dismiss {
    display: inline-grid;
    place-items: center;
    width: 28px;
    height: 28px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: none;
    color: var(--text-2);
  }
  .dismiss:hover {
    background: var(--surface-2);
    color: var(--text-1);
  }
  .dismiss:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 1px;
  }
</style>
