import "../../lib/styles/tokens.css";
import "../../lib/styles/themes.css";
import "../../lib/styles/base.css";
import { mount } from "svelte";
import { boot } from "../../lib/settings.svelte";
import { mainCatalog } from "./catalog";
import Main from "./Main.svelte";

const target = document.getElementById("app");
if (!target) {
  throw new Error("Missing #app mount point");
}

// The window's language loads first (ADR-084), so the first render is already translated.
void boot(mainCatalog).then(() => mount(Main, { target }));
