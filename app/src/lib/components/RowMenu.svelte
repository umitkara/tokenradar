<!--
  A row's action menu (Step 18k, ADR-081): opened by a right click, the row's `⋯` button or
  Shift+F10, always the same items.

  - ARIA `menu`: the focus moves to the first enabled item. ↑ ↓ wrap, Home and End jump,
    Enter and Space pick, Esc and Tab close. A disabled item stays in the list
    (`aria-disabled`) with its reason as a description, but the keys skip it.
  - A manual popover in the top layer (ADR-074): no scroll container clips it. It opens below
    and to the right of its anchor and flips at the window's bottom and right edges.
  - A click outside, the window losing focus or a scroll closes it. `onclose` gets whether the
    focus should go back to the row (not after a click elsewhere).
-->
<script lang="ts" module>
export interface MenuItem {
  id: string;
  label: string;
  disabled?: boolean;
  /** Why it is disabled, or what it does; a description, shown as a tooltip too. */
  hint?: string;
  /** A line above this item. */
  separated?: boolean;
}
</script>

<script lang="ts">
import { onMount, tick } from "svelte";
import { type Anchor, menuMove, menuPosition } from "./menu";

interface Props {
  items: readonly MenuItem[];
  anchor: Anchor;
  /** The menu's accessible name (the row's name). */
  label: string;
  onpick: (id: string) => void;
  onclose: (refocus: boolean) => void;
}

let { items, anchor, label, onpick, onclose }: Props = $props();
const id = $props.id();
let menu: HTMLDivElement;
let buttons: HTMLButtonElement[] = $state([]);
let focused = $state(0);
let closed = false;

const disabled = $derived(items.map((i) => i.disabled === true));

function close(refocus: boolean) {
  if (closed) return;
  closed = true;
  menu?.togglePopover?.(false);
  onclose(refocus);
}

function focusItem(i: number) {
  focused = i;
  buttons[i]?.focus();
}

function pick(item: MenuItem) {
  if (item.disabled) return;
  // Pick first: `onclose` clears the caller's request, and an `onpick` that reads it (a
  // `{@const}` is a derived, read when called) would find it gone.
  onpick(item.id);
  close(true);
}

function onkeydown(e: KeyboardEvent) {
  const next = menuMove(e.key, focused, disabled);
  if (next != null) {
    e.preventDefault();
    focusItem(next);
  } else if (e.key === "Escape") {
    e.preventDefault();
    e.stopPropagation();
    close(true);
  } else if (e.key === "Tab") {
    e.preventDefault();
    close(true);
  }
}

function place() {
  const root = document.documentElement;
  const at = menuPosition(
    anchor,
    { width: menu.offsetWidth, height: menu.offsetHeight },
    { width: root.clientWidth, height: root.clientHeight },
  );
  menu.style.left = `${at.left}px`;
  menu.style.top = `${at.top}px`;
}

onMount(() => {
  menu.togglePopover?.(true);
  place();
  void tick().then(() => focusItem(menuMove("Home", 0, disabled) ?? 0));
  const outside = (e: PointerEvent) => {
    if (!(e.target instanceof Node) || !menu.contains(e.target)) close(false);
  };
  const away = () => close(false);
  // Capture: a press on a row elsewhere closes the menu before the row reacts.
  document.addEventListener("pointerdown", outside, true);
  window.addEventListener("blur", away);
  window.addEventListener("resize", away);
  document.addEventListener("scroll", away, true);
  return () => {
    document.removeEventListener("pointerdown", outside, true);
    window.removeEventListener("blur", away);
    window.removeEventListener("resize", away);
    document.removeEventListener("scroll", away, true);
  };
});
</script>

<!-- svelte-ignore a11y_interactive_supports_focus -->
<div
  bind:this={menu}
  popover="manual"
  class="menu"
  role="menu"
  aria-label={label}
  tabindex="-1"
  {onkeydown}
>
  {#each items as item, i (item.id)}
    {#if item.separated}<div class="sep" role="separator"></div>{/if}
    <button
      bind:this={buttons[i]}
      type="button"
      role="menuitem"
      class="item"
      tabindex={focused === i ? 0 : -1}
      aria-disabled={item.disabled ? "true" : undefined}
      aria-describedby={item.hint ? `${id}-h${i}` : undefined}
      title={item.hint}
      onclick={() => pick(item)}
      onpointerenter={() => {
        if (!item.disabled) focusItem(i);
      }}
    >
      {item.label}
    </button>
    {#if item.hint}<span id="{id}-h{i}" class="visually-hidden">{item.hint}</span>{/if}
  {/each}
</div>

<style>
  .menu {
    /* Over the popover defaults (centered in the window): `place()` sets left and top. */
    position: fixed;
    inset: auto;
    margin: 0;
    min-width: 200px;
    max-width: min(320px, calc(100vw - 8px));
    padding: var(--space-1);
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-card);
    border: 1px solid var(--stroke);
    background: var(--surface-0-solid);
    color: var(--text-1);
  }
  .menu:focus {
    outline: none;
  }
  .item {
    display: block;
    width: 100%;
    text-align: start;
    padding: var(--space-1) var(--space-2);
    min-height: 28px;
    border: 0;
    border-radius: var(--radius-control);
    background: none;
    color: inherit;
    font: var(--type-body);
    cursor: default;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .item:focus {
    outline: none;
    background: var(--surface-2);
  }
  .item:focus-visible {
    outline: 2px solid var(--focus-ring);
    outline-offset: -2px;
  }
  .item[aria-disabled="true"] {
    color: var(--text-3);
  }
  .item[aria-disabled="true"]:focus {
    background: none;
  }
  .sep {
    height: 1px;
    margin: var(--space-1) 0;
    background: var(--stroke);
  }
  @media (forced-colors: active) {
    .menu {
      border-color: CanvasText;
    }
    .item:focus {
      outline: 2px solid Highlight;
    }
    .item[aria-disabled="true"] {
      color: GrayText;
    }
  }
</style>
