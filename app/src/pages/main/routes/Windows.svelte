<!--
  The windows page (Step 17a): the views at `#windows?filters`, one window's drawer at
  `#windows/<id>?filters` over them.

  The drawer (and the chart it draws) loads on first use (Step 18i): the page's first paint does
  not need it, and the main window's first-load budget has no room for it (ADR-075).
-->
<script lang="ts">
import type { Component } from "svelte";
import WindowsPage from "../windows/WindowsPage.svelte";

type DrawerComponent = Component<{ id: number; query: string }>;

let { param, query }: { param: string | null; query: string } = $props();

const id = $derived.by(() => {
  const n = Number(param);
  return param != null && Number.isSafeInteger(n) && n > 0 ? n : null;
});

let Drawer = $state<DrawerComponent | null>(null);
let loading: Promise<void> | null = null;

$effect(() => {
  if (id == null || Drawer || loading) return;
  loading = import("../windows/WindowDrawer.svelte")
    .then((m) => {
      Drawer = m.default as DrawerComponent;
    })
    .catch(() => {
      // A failed chunk load leaves the page as it is; the next drawer link tries again.
      loading = null;
    });
});
</script>

<WindowsPage {query} />
{#if id != null && Drawer}
  <!-- One drawer: a step to a neighbouring window (Step 18i) loads in place. -->
  <Drawer {id} {query} />
{/if}
