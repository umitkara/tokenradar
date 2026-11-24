<!--
  The sessions list's project filter (Step 18h, ADR-078): an ARIA 1.2 combobox over every
  project outside temporary folders, most recently active first, searched by name and path.

  - The input shows the picked project; typing narrows the list (`picker.ts`).
  - ↓ / ↑ open the list and move the active option (`aria-activedescendant`, the focus stays in
    the input); Enter picks it; Escape closes and restores the text; Tab and leaving the field
    close without a change. Alt+↓ opens without moving.
  - The first option is "All projects". A pick goes through `onpick` (a new history entry).
  - The choices come once, when the field first opens, so the list's first paint does not wait.
-->
<script lang="ts">
import { locale, t } from "../../../lib/i18n/i18n.svelte";
import { commands, type ProjectChoice } from "../../../lib/ipc/bindings";
import { inTauri } from "../../../lib/ipc/runtime";
import { matchProjects } from "./picker";

interface Props {
  /** The picked project's id, `null` for all. */
  value: number | null;
  onpick: (id: number | null) => void;
  /** Synthetic choices for the gallery and tests; skips the backend. */
  preset?: ProjectChoice[] | null;
}

let { value, onpick, preset = null }: Props = $props();

const id = $props.id();
let listbox: HTMLUListElement | undefined = $state();
let choices = $state<ProjectChoice[] | null>(null);
let open = $state(false);
let text = $state("");
/** The user typed since the list opened: the text filters it. */
let typed = $state(false);
/** Index into `options`; 0 is "All projects". */
let active = $state<number | null>(null);
let loadingChoices = false;

$effect(() => {
  if (preset) choices = preset;
});

/** The picked project's name; a project the choices do not hold shows its id until they load. */
const picked = $derived(value == null ? null : (choices?.find((c) => c.id === value) ?? null));
const shown = $derived(
  value == null ? "" : (picked?.name ?? (choices ? t("sessions-project-unknown") : "…")),
);

// Closed, the field shows the pick.
$effect(() => {
  if (!open) text = shown;
});

const matches = $derived(choices ? matchProjects(choices, typed ? text : "", locale()) : []);
const options = $derived<{ id: number | null; name: string; path: string | null }[]>([
  { id: null, name: t("sessions-project-all"), path: null },
  ...matches.map((c) => ({ id: c.id, name: c.name, path: c.path })),
]);

async function loadChoices() {
  if (choices || loadingChoices || !inTauri()) return;
  loadingChoices = true;
  const result = await commands.projectChoices();
  loadingChoices = false;
  if (result.status === "ok") choices = result.data;
}

function show(move: number | null) {
  void loadChoices();
  if (!open) {
    open = true;
    typed = false;
    const at = options.findIndex((o) => o.id === value);
    active = Math.max(at, 0);
    if (move == null) {
      scrollActive();
      return;
    }
  }
  if (move != null) {
    const n = options.length;
    active = active == null ? (move > 0 ? 0 : n - 1) : (active + move + n) % n;
  }
  scrollActive();
}

function close(restore: boolean) {
  open = false;
  typed = false;
  active = null;
  if (restore) text = shown;
}

function pick(index: number) {
  const o = options[index];
  close(false);
  if (o === undefined) return;
  text = o.id == null ? "" : o.name;
  if (o.id !== value) onpick(o.id);
}

function scrollActive() {
  queueMicrotask(() => {
    if (active == null || !listbox) return;
    listbox
      .querySelector(`#${CSS.escape(`${id}-o${active}`)}`)
      ?.scrollIntoView({ block: "nearest" });
  });
}

function onkeydown(e: KeyboardEvent) {
  switch (e.key) {
    case "ArrowDown":
      e.preventDefault();
      show(e.altKey ? null : 1);
      break;
    case "ArrowUp":
      e.preventDefault();
      if (e.altKey) {
        if (open && active != null) pick(active);
      } else show(-1);
      break;
    case "Enter":
      if (open && active != null) {
        e.preventDefault();
        pick(active);
      }
      break;
    case "Escape":
      if (open) {
        e.preventDefault();
        e.stopPropagation();
        close(true);
      } else if (text !== "" && value == null) {
        text = "";
      }
      break;
    case "Tab":
      if (open) close(true);
      break;
  }
}

function oninput() {
  if (!open) show(null);
  typed = true;
  active = 0;
  if (matches.length > 0) active = 1;
}
</script>

<div class="picker">
  <input
    bind:value={text}
    type="text"
    role="combobox"
    class="field"
    aria-label={t("sessions-project")}
    aria-autocomplete="list"
    aria-expanded={open}
    aria-controls="{id}-list"
    aria-activedescendant={open && active != null ? `${id}-o${active}` : undefined}
    placeholder={t("sessions-project-all")}
    autocomplete="off"
    spellcheck="false"
    onclick={() => (open ? close(true) : show(null))}
    onblur={() => close(true)}
    {onkeydown}
    {oninput}
  />
  <ul
    bind:this={listbox}
    id="{id}-list"
    role="listbox"
    class="list"
    aria-label={t("sessions-project")}
    hidden={!open}
  >
    {#if open}
      {#each options as o, i (o.id ?? "all")}
        <!-- Picked with the pointer before the input's blur closes the list. -->
        <li
          id="{id}-o{i}"
          role="option"
          class:active={active === i}
          aria-selected={o.id === value}
          onpointerdown={(e) => {
            e.preventDefault();
            pick(i);
          }}
          onpointermove={() => (active = i)}
        >
          <span class="name">{o.name}</span>
          {#if o.path}<span class="path">{o.path}</span>{/if}
        </li>
      {/each}
      {#if choices == null}
        <li class="note" role="presentation">{t("main-loading")}</li>
      {:else if matches.length === 0 && typed}
        <li class="note" role="presentation">{t("sessions-project-none")}</li>
      {/if}
    {/if}
  </ul>
</div>

<style>
  .picker {
    position: relative;
    width: 180px;
  }
  .field {
    width: 100%;
    min-height: 28px;
    padding: 0 calc(var(--space-2) + 14px) 0 var(--space-2);
    border-radius: var(--radius-control);
    border: 1px solid var(--stroke);
    background: var(--surface-2);
    color: var(--text-1);
    font: var(--type-body);
    text-overflow: ellipsis;
  }
  .field::placeholder {
    color: var(--text-1);
  }
  .field:focus::placeholder {
    color: var(--text-3);
  }
  /* Drawn by the wrapper, like `Select`: no element sits over the field. */
  .picker::after {
    content: "▾";
    position: absolute;
    inset-inline-end: var(--space-2);
    top: 50%;
    translate: 0 -50%;
    font-size: 10px;
    color: var(--text-2);
    pointer-events: none;
  }
  .list {
    position: absolute;
    z-index: 20;
    inset-inline-start: 0;
    top: calc(100% + 4px);
    width: max(100%, 320px);
    max-height: 320px;
    overflow-y: auto;
    margin: 0;
    padding: 4px;
    list-style: none;
    border-radius: var(--radius-control);
    border: 1px solid var(--stroke);
    background: var(--surface-0-solid);
  }
  .list[hidden] {
    display: none;
  }
  li[role="option"] {
    display: flex;
    flex-direction: column;
    padding: 4px var(--space-2);
    border-radius: 4px;
    cursor: default;
  }
  li.active {
    background: var(--surface-2);
    box-shadow: inset 2px 0 0 var(--accent);
  }
  li[aria-selected="true"] .name {
    font-weight: 600;
  }
  .name,
  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .name {
    font: var(--type-body);
    color: var(--text-1);
  }
  .path {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .note {
    padding: 4px var(--space-2);
    font: var(--type-caption);
    color: var(--text-2);
  }
  @media (forced-colors: active) {
    li.active {
      outline: 1px solid Highlight;
      outline-offset: -1px;
    }
  }
</style>
