<!--
  A long list that renders only the rows in view (Step 16a): fixed row height, so the slice is
  arithmetic (`lib/virtual.ts`) and 10,000 rows cost the same as 30.

  - An ARIA grid: the grid itself takes the focus and points at the active row with
    `aria-activedescendant`; rows carry `aria-rowindex` (the header is row 1) and the grid
    `aria-rowcount` (-1 while more pages may follow).
  - Keys: ↑ ↓, Page Up / Page Down, Home / End move the active row; Enter opens it. A click
    opens the row too. Other keys go to `onkey` (a tree's ← and →). Controls in the header
    (sortable columns) take the focus with Tab and keep their own keys.
  - Paging: when the rendered slice comes within `overscan` rows of the end and `hasMore`,
    `onmore` is called (once per page; the caller sets `loading` while it fetches). After a
    failed page the caller turns `hasMore` off and puts its retry in `footer`.
  - `memoryKey` (Step 18e, ADR-075): the scroll position and active row are kept in memory
    under it when the list goes away, and restored when a list with the same key comes back
    (back from a detail). Pages are fetched until the remembered row count is there again.
    Memory only: a new window starts at the top.
  - `onmenu` (Step 18k, ADR-081): a row menu. A right click on a row, Shift+F10 (or the
    context-menu key) on the active row and a `⋯` button open it, always through `onmenu`. The
    button sits in an extra last column and is drawn only on the active and the hovered row, so
    scrolling does not pay for it. A right click outside the rows keeps the browser's menu.
-->
<script lang="ts" module>
interface Position {
  top: number;
  active: number | null;
  count: number;
}

/** Positions of lists no longer on screen, by `memoryKey`; a few dozen at most per session. */
const positions = new Map<string, Position>();
const MAX_POSITIONS = 50;

function remember(key: string, p: Position) {
  positions.delete(key);
  positions.set(key, p);
  if (positions.size > MAX_POSITIONS) {
    const oldest = positions.keys().next().value;
    if (oldest !== undefined) positions.delete(oldest);
  }
}
</script>

<script lang="ts" generics="T">
import { onDestroy, type Snippet, untrack } from "svelte";
import { isNavKey, moveSelection, scrollToShow, visibleRange } from "../virtual";
import { type Anchor, isMenuKey, pointAnchor } from "./menu";

interface Props {
  items: readonly T[];
  key: (item: T) => string | number;
  /** The grid's accessible name. */
  label: string;
  rowHeight?: number;
  /** CSS `grid-template-columns` shared by the header and every row. */
  columns: string;
  header: Snippet;
  row: Snippet<[T, number]>;
  hasMore?: boolean;
  loading?: boolean;
  onmore?: () => void;
  /** Under the last row, inside the scroll area: a failed next page and its retry (Step 18f). */
  footer?: Snippet;
  onactivate?: (item: T, index: number) => void;
  /** Other keys on the active row (a tree's ← and →); `true` when handled. */
  onkey?: (key: string, item: T, index: number) => boolean;
  /** Out: the list's width in CSS px, for callers that pick `columns` by it. */
  width?: number;
  /** Keeps the position under this key while the list is away (its page and filters). */
  memoryKey?: string;
  /** Opens a row's menu at `anchor` (a click point, or the `⋯` cell). */
  onmenu?: (item: T, index: number, anchor: Anchor) => void;
  /** Rows that have a menu (a folder in a tree may not); all by default. */
  hasMenu?: (item: T) => boolean;
  /** The `⋯` button's accessible name. */
  menuLabel?: string;
}

let {
  items,
  key,
  label,
  rowHeight = 44,
  columns,
  header,
  row,
  hasMore = false,
  loading = false,
  onmore,
  footer,
  onactivate,
  onkey,
  width = $bindable(0),
  memoryKey,
  onmenu,
  hasMenu = () => true,
  menuLabel = "",
}: Props = $props();

const OVERSCAN = 6;
const id = $props.id();
let scroller: HTMLDivElement;
let scrollTop = $state(0);
let viewport = $state(0);
/** The scrollbar's width: the gutter is always there, so it is the same with three rows. */
let bar = $state(0);
let active = $state<number | null>(null);
let hovered = $state<number | null>(null);
let grid: HTMLDivElement;
/** When Shift+F10 last opened a menu: the `contextmenu` event that follows it is the same. */
let keyMenuAt = 0;
// The menu button's column comes last, after the caller's. Its track is the 24 px button less
// the column gap, which the cell reaches back into (`.menu-cell`), so the menu costs the name
// and path columns 24 px instead of 36. Not a pixel more: a 4 px gap before the button doubled
// the cut text at 900 px (open items sweep, 2026-12-06).
const template = $derived(onmenu ? `${columns} calc(24px - var(--space-3))` : columns);

const range = $derived(visibleRange(scrollTop, viewport, rowHeight, items.length, OVERSCAN));
const slice = $derived(items.slice(range.start, range.end));
const page = $derived(Math.max(1, Math.floor(viewport / rowHeight)));

// A shorter list (new filters) must not leave the active row or the scroll past its end.
$effect(() => {
  if (active != null && active >= items.length) active = items.length > 0 ? items.length - 1 : null;
});

$effect(() => {
  if (viewport > 0) bar = scroller.offsetWidth - scroller.clientWidth;
});

/** The position to come back to, until it is restored or the filters change. */
let restore = $state<Position | null>(
  untrack(() => (memoryKey ? (positions.get(memoryKey) ?? null) : null)),
);

$effect(() => {
  const short = restore != null && items.length < restore.count;
  if (hasMore && !loading && viewport > 0 && (short || range.end >= items.length - OVERSCAN)) {
    onmore?.();
  }
});

// Enough rows (or no more to fetch) and a laid-out viewport: jump back.
$effect(() => {
  const p = restore;
  if (p == null || viewport === 0 || (items.length < p.count && hasMore)) return;
  restore = null;
  scroller.scrollTop = p.top;
  scrollTop = scroller.scrollTop;
  active = p.active != null && p.active < items.length ? p.active : null;
});

// A prop read only at teardown gives its last read value, here the key the list was created
// with: follow it, so the position is kept under the filters on screen when the list goes.
let lastKey = untrack(() => memoryKey);
$effect.pre(() => {
  lastKey = memoryKey;
});

onDestroy(() => {
  if (lastKey && items.length > 0) {
    remember(lastKey, { top: scrollTop, active, count: items.length });
  }
});

function show(index: number) {
  const next = scrollToShow(index, scroller.scrollTop, scroller.clientHeight, rowHeight);
  if (next != null) scroller.scrollTop = next;
}

function onkeydown(e: KeyboardEvent) {
  // A control in the header (a sortable column, Step 18h) handles its own keys.
  if (e.target instanceof Element && e.target.closest(".head")) return;
  if (onmenu && isMenuKey(e)) {
    e.preventDefault();
    keyMenuAt = e.timeStamp;
    menuFromKeyboard();
    return;
  }
  if (isNavKey(e.key)) {
    const next = moveSelection(e.key, active, items.length, page);
    if (next == null) return;
    e.preventDefault();
    active = next;
    show(next);
  } else if (active != null) {
    const item = items[active];
    if (item === undefined) return;
    if (e.key === "Enter") {
      e.preventDefault();
      onactivate?.(item, active);
    } else if (!e.ctrlKey && !e.altKey && !e.metaKey && onkey?.(e.key, item, active)) {
      e.preventDefault();
    }
  }
}

/** The active row's menu, anchored at its `⋯` cell (or the row, if it is not drawn). */
function menuFromKeyboard() {
  if (active == null) return;
  const index = active;
  const item = items[index];
  if (item === undefined || !hasMenu(item)) return;
  show(index);
  const row = document.getElementById(`${id}-r${index}`);
  const cell = row?.querySelector(".menu-cell") ?? row;
  const r = cell?.getBoundingClientRect();
  onmenu?.(item, index, r ? { left: r.left, top: r.top, width: r.width, height: r.height } : pointAnchor(0, 0));
}

function oncontextmenu(e: MouseEvent) {
  if (!onmenu) return;
  const row = e.target instanceof Element ? e.target.closest<HTMLElement>(".row") : null;
  if (row) {
    e.preventDefault();
    const index = Number(row.dataset.index);
    const item = items[index];
    active = index;
    if (item !== undefined && hasMenu(item)) onmenu(item, index, pointAnchor(e.clientX, e.clientY));
  } else if (e.target === grid && active != null) {
    // The keyboard's context-menu event lands on the focused grid.
    e.preventDefault();
    if (e.timeStamp - keyMenuAt > 500) menuFromKeyboard();
  }
}

function onmenubutton(e: MouseEvent, item: T, index: number) {
  e.stopPropagation();
  active = index;
  const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
  onmenu?.(item, index, { left: r.left, top: r.top, width: r.width, height: r.height });
}

/** Moves the focus back to the list (after its row menu closed). */
export function focus() {
  grid?.focus();
}

function onclick(index: number) {
  active = index;
  const item = items[index];
  if (item !== undefined) onactivate?.(item, index);
}

/** Makes `index` the active row and scrolls it into view (a tree's ← to the parent). */
export function select(index: number) {
  if (index < 0 || index >= items.length) return;
  active = index;
  show(index);
}

/** Back to the top, for a new set of filters. */
export function reset() {
  active = null;
  restore = null;
  if (scroller) scroller.scrollTop = 0;
}
</script>

<div
  bind:this={grid}
  class="grid"
  role="grid"
  tabindex="0"
  aria-label={label}
  aria-rowcount={hasMore ? -1 : items.length + 1}
  aria-activedescendant={active != null ? `${id}-r${active}` : undefined}
  style:--columns={template}
  style:--row-h="{rowHeight}px"
  style:--bar="{bar}px"
  bind:clientWidth={width}
  {onkeydown}
  {oncontextmenu}
>
  <div class="head" role="row" aria-rowindex={1}>
    {@render header()}
    {#if onmenu}<span role="columnheader"><span class="visually-hidden">{menuLabel}</span></span>{/if}
  </div>
  <div
    class="scroller"
    bind:this={scroller}
    bind:clientHeight={viewport}
    onscroll={() => (scrollTop = scroller.scrollTop)}
  >
    <div class="spacer" style:height="{items.length * rowHeight}px">
      <div class="slice" style:transform="translateY({range.start * rowHeight}px)" role="rowgroup">
        {#each slice as item, i (key(item))}
          {@const index = range.start + i}
          <!-- Keyboard use goes through the grid (aria-activedescendant), not each row. -->
          <!-- svelte-ignore a11y_click_events_have_key_events -->
          <div
            class="row"
            class:active={active === index}
            role="row"
            tabindex="-1"
            id="{id}-r{index}"
            aria-rowindex={index + 2}
            aria-selected={active === index}
            data-index={index}
            onclick={() => onclick(index)}
            onpointerenter={() => (hovered = index)}
            onpointerleave={() => {
              if (hovered === index) hovered = null;
            }}
          >
            {@render row(item, index)}
            {#if onmenu}
              <span role="gridcell" class="menu-cell">
                {#if (active === index || hovered === index) && hasMenu(item)}
                  <button
                    type="button"
                    class="menu-button"
                    tabindex="-1"
                    aria-label={menuLabel}
                    aria-haspopup="menu"
                    title={menuLabel}
                    onclick={(e) => onmenubutton(e, item, index)}
                  >⋯</button>
                {/if}
              </span>
            {/if}
          </div>
        {/each}
      </div>
    </div>
    {#if footer}<div class="footer">{@render footer()}</div>{/if}
  </div>
</div>

<style>
  .grid {
    display: flex;
    flex-direction: column;
    min-height: 0;
    flex: 1 1 0;
    border-radius: var(--radius-card);
    border: 1px solid var(--stroke);
    background: var(--surface-1);
    overflow: hidden;
  }
  .grid:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: 2px;
  }
  .head,
  .row {
    display: grid;
    grid-template-columns: var(--columns);
    align-items: center;
    column-gap: var(--space-3);
    padding: 0 var(--space-3);
  }
  /* The header must resolve the shared template exactly like a row (Step 18d):
     - `em` tracks follow the grid's own font size, so the caption font goes on the cells;
     - the rows lose the scrollbar's width, so the header gives up the same amount. */
  .head {
    min-height: 36px;
    border-bottom: 1px solid var(--stroke);
    color: var(--text-2);
    padding-inline-end: calc(var(--space-3) + var(--bar, 0px));
  }
  .head > :global(*) {
    font: var(--type-caption);
  }
  .scroller {
    flex: 1 1 0;
    min-height: 0;
    overflow-y: auto;
    scrollbar-gutter: stable;
    overscroll-behavior: contain;
  }
  .spacer {
    position: relative;
  }
  .footer {
    padding: 0 var(--space-3);
  }
  .slice {
    position: absolute;
    inset: 0 0 auto 0;
    will-change: transform;
  }
  .row {
    height: var(--row-h);
    border-bottom: 1px solid color-mix(in oklch, var(--stroke) 60%, transparent);
    cursor: default;
    transition: background-color var(--dur-fast) var(--ease-out);
  }
  .row:hover {
    background: var(--row-hover);
  }
  .row.active {
    background: var(--row-hover);
    box-shadow: inset 2px 0 0 var(--accent);
  }
  .menu-cell {
    display: flex;
    justify-content: flex-end;
    margin-inline-start: calc(-1 * var(--space-3));
  }
  .menu-button {
    width: 24px;
    height: 24px;
    padding: 0;
    border: 0;
    border-radius: var(--radius-control);
    background: none;
    color: var(--text-2);
    font: var(--type-body);
    line-height: 1;
    cursor: default;
  }
  .menu-button:hover {
    background: color-mix(in oklab, var(--text-1) 10%, transparent);
    color: var(--text-1);
  }
  @media (forced-colors: active) {
    .menu-button {
      color: ButtonText;
    }
    .row.active {
      outline: 1px solid Highlight;
      outline-offset: -1px;
    }
  }
</style>
