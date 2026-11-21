<!--
  "Back" above a detail page (Step 18e): to the page the user came from, named after it
  ("← Back to orbit-api"); without one (a deep link, a fresh window) to the page's own default,
  its list with the last filters.
-->
<script lang="ts">
import { t } from "../../lib/i18n/i18n.svelte";
import { backText, nav } from "./nav.svelte";

interface Props {
  /** The default target and its message key. */
  href: string;
  label: string;
  /** This page's own address: an origin equal to it is not a way back. */
  self: string;
}

let { href, label, self }: Props = $props();

const text = $derived(backText(nav.from, self));
const target = $derived(text && nav.from ? nav.from.href : href);
const name = $derived(text ? t(text.key, text.args) : t(label));
</script>

<nav class="crumbs" aria-label={t("session-breadcrumb")}>
  <a href={target} title={name}>← {name}</a>
</nav>

<style>
  .crumbs {
    min-width: 0;
  }
  a {
    display: inline-block;
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    vertical-align: bottom;
    color: var(--text-2);
    text-decoration: none;
    font: var(--type-body);
  }
  a:hover {
    color: var(--text-1);
    text-decoration: underline;
  }
</style>
