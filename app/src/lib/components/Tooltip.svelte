<!-- A text tooltip for its children, on hover and keyboard focus; Esc hides it (and only it:
     the panel's own Esc handler skips a handled key). The text is also the trigger's
     description for screen readers. `below` suits triggers at the top of a window.

     The tip is a manual popover: in the top layer no scroll container clips it, and while
     closed it has no box, so it cannot widen a page (Step 18d). It is placed next to the
     trigger and kept inside the window. -->
<script lang="ts">
import type { Snippet } from "svelte";
import { tipPosition } from "./tooltip";

interface Props {
  text: string;
  placement?: "above" | "below";
  children: Snippet;
}

let { text, placement = "above", children }: Props = $props();
const id = $props.id();
let open = $state(false);
let anchor: HTMLSpanElement;
let tip: HTMLSpanElement;
let timer: ReturnType<typeof setTimeout> | undefined;

function place() {
  const root = document.documentElement;
  const at = tipPosition(
    anchor.getBoundingClientRect(),
    { width: tip.offsetWidth, height: tip.offsetHeight },
    { width: root.clientWidth, height: root.clientHeight },
    placement,
  );
  tip.style.left = `${at.left}px`;
  tip.style.top = `${at.top}px`;
}

function show(delay: number) {
  clearTimeout(timer);
  timer = setTimeout(() => {
    tip.togglePopover?.(true);
    place();
    open = true;
  }, delay);
}
function hide() {
  clearTimeout(timer);
  tip?.togglePopover?.(false);
  open = false;
}
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<span
  class="anchor"
  bind:this={anchor}
  aria-describedby={id}
  onpointerenter={() => show(400)}
  onpointerleave={hide}
  onfocusin={() => show(0)}
  onfocusout={hide}
  onkeydown={(e) => {
    if (e.key === "Escape" && open) {
      hide();
      e.preventDefault();
    }
  }}
>
  {@render children()}
  <span {id} bind:this={tip} popover="manual" role="tooltip" class="tip" class:open>{text}</span>
</span>

<style>
  .anchor {
    position: relative;
    display: inline-flex;
  }
  .tip {
    /* Over the popover defaults (centered in the window): `place()` sets left and top. */
    position: fixed;
    inset: auto;
    margin: 0;
    overflow: visible;
    width: max-content;
    max-width: min(240px, calc(100vw - 8px));
    padding: var(--space-1) var(--space-2);
    border-radius: var(--radius-control);
    border: 1px solid var(--stroke);
    background: var(--surface-0-solid);
    color: var(--text-1);
    font: var(--type-caption);
    pointer-events: none;
  }
  /* A closed popover has no box; this covers a DOM without the Popover API. */
  .tip:not(.open) {
    visibility: hidden;
  }
  @media (forced-colors: active) {
    .tip {
      border-color: CanvasText;
    }
  }
</style>
