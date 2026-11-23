// The weekly summary's messages: the notification's own (`notify.ftl`), added to the main
// window when a summary is first shown, so they are not in the first paint (Step 18g-b).

import notifyEn from "../../../../../locales/en/notify.ftl?raw";
import notifyTr from "../../../../../locales/tr/notify.ftl?raw";
import type { Catalog } from "../../../lib/i18n/i18n.svelte";

export const notifyCatalog: Catalog = { en: [notifyEn], tr: [notifyTr] };
