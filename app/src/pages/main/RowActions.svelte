<!--
  A list's row menu and the outcome of what was picked (Step 18k, ADR-081). Loaded with
  `import()` on the first right click, `⋯` or Shift+F10, so the lists' first load does not carry
  the menu (performance budget). It stays mounted after that, so the outcome's live region is
  in place when an action reports.
-->
<script lang="ts">
import { onDestroy } from "svelte";
import type { Anchor } from "../../lib/components/menu";
import RowMenu from "../../lib/components/RowMenu.svelte";
import { t } from "../../lib/i18n/i18n.svelte";
import ActionStatus from "./ActionStatus.svelte";
import { type ActionId, type ActionTarget, menuFor, type Outcome, runAction } from "./actions";

interface Props {
  /** The open menu; `null` when closed. `nonce` reopens it for the same row. */
  request: { target: ActionTarget; anchor: Anchor; nonce: number } | null;
  onclose: (refocus: boolean) => void;
}

let { request, onclose }: Props = $props();
let outcome = $state<Outcome | null>(null);
let timer: ReturnType<typeof setTimeout> | undefined;

async function pick(target: ActionTarget, id: string) {
  clearTimeout(timer);
  outcome = null;
  const got = await runAction(target, id as ActionId);
  if (got == null) return;
  outcome = got;
  // A refusal with a command to copy stays longer: it asks for a click.
  timer = setTimeout(() => (outcome = null), got.copy ? 12_000 : 5_000);
}

onDestroy(() => clearTimeout(timer));
</script>

{#if request}
  {@const r = request}
  {#key r.nonce}
    <RowMenu
      items={menuFor(r.target, (k) => t(k))}
      anchor={r.anchor}
      label={t("action-menu-of", { name: r.target.name })}
      onpick={(id) => void pick(r.target, id) /* `r` is read here: RowMenu picks before it closes */}
      {onclose}
    />
  {/key}
{/if}
<ActionStatus {outcome} floating />
