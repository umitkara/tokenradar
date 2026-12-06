#!/usr/bin/env node
// Layout audit (Step 18d): drives a portable copy of the debug app over CDP through a grid of
// window sizes, languages and themes, scans every state for overflow, clipping, overlap and
// layout shifts, and captures each state with PrintWindow.
//
//   node scripts/audit-layout.mjs prepare [--real]   copy the debug exe (and, with --real, the
//                                                    real database and config) to the work dir
//   node scripts/audit-layout.mjs main               the main window and the settings
//   node scripts/audit-layout.mjs panel              the tray panel, every fake scene
//   node scripts/audit-layout.mjs panel --real       the tray panel on the copied data
//
// Options: --sizes 900x600,1180x760,max  --locales tr,en  --themes light,dark
//          --only a,b     (states or scenes whose name contains any of them)  --keep  (leave the app running)
//          --out <dir>    (default: <work dir>/out/<mode>)
//
// Needs Vite on :1420 (`pnpm -C app dev`) and a debug build (`cargo build -p tokenradar-app`).
// The installed app must not run: a second instance would hand over to it, and the copy would
// share its pipe. The work dir is outside the repository; with --real its images and reports
// contain real data and must never be committed.

import { spawn, spawnSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const root = resolve(here, "..");
const work = resolve(process.env.TOKENRADAR_AUDIT_DIR ?? join(tmpdir(), "tr-audit"));
const exe = join(work, "tokenradar-app.exe");
const PORT = 9333;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

const [mode, ...rest] = process.argv.slice(2);
const flag = (name) => rest.includes(`--${name}`);
const option = (name, fallback) => {
  const i = rest.indexOf(`--${name}`);
  return i >= 0 && rest[i + 1] ? rest[i + 1] : fallback;
};
const list = (name, fallback) => option(name, fallback).split(",").filter(Boolean);
// `--only` keeps a name when it contains any of the listed parts; no list keeps everything.
const matches = (name, parts) => parts.length === 0 || parts.some((p) => name.includes(p));

// ---------------------------------------------------------------------------------------------
// The scan: runs in the page. Returns findings; never changes the page.
// ---------------------------------------------------------------------------------------------

/* eslint-disable */
function pageScan() {
  const VW = innerWidth;
  const VH = innerHeight;
  const styles = new WeakMap();
  const cs = (el) => {
    let s = styles.get(el);
    if (!s) styles.set(el, (s = getComputedStyle(el)));
    return s;
  };
  const clean = (el) =>
    [...el.classList].filter((c) => !/^(svelte-|s-)/.test(c)).join(".");
  const one = (el) => el.tagName.toLowerCase() + (el.id && !/\d{3,}|-r\d+$/.test(el.id) ? `#${el.id}` : "") + (clean(el) ? `.${clean(el)}` : "");
  const path = (el) => {
    const parts = [];
    for (let e = el; e && e !== document.body && parts.length < 4; e = e.parentElement) parts.unshift(one(e));
    return parts.join(" > ");
  };
  const sample = (el) => (el.textContent ?? "").replace(/\s+/g, " ").trim().slice(0, 60);
  const within = (el) => {
    const box = el.closest("dialog, [role=dialog], section, article, fieldset, aside");
    const h = box?.querySelector("h2, h3, legend, h1");
    return h ? sample(h).slice(0, 40) : "";
  };
  const R = (r) => ({ x: Math.round(r.left), y: Math.round(r.top), w: Math.round(r.right - r.left), h: Math.round(r.bottom - r.top) });
  const desc = (el) => ({ sel: path(el), text: sample(el), within: within(el) });
  const shown = (el) =>
    el.checkVisibility({ opacityProperty: true, visibilityProperty: true, contentVisibilityAuto: true });
  const ownText = (el) => {
    for (const n of el.childNodes) if (n.nodeType === 3 && n.nodeValue.trim() !== "") return true;
    return false;
  };

  // What limits an element's visible area: every ancestor in its containing-block chain that
  // does not show overflow, then the viewport. `hard` counts only hidden/clip (not scrollers).
  const clipOf = (el) => {
    const c = { l: 0, r: VW, t: 0, b: VH, lBy: null, rBy: null, tBy: null, bBy: null };
    const hard = { l: -1e9, r: 1e9, t: -1e9, b: 1e9 };
    // What lies beyond a scroller can be scrolled into view: nothing above it cuts for good.
    let scrollsX = false;
    let scrollsY = false;
    let pos = cs(el).position;
    let e = el;
    while (pos !== "fixed" && (e = e.parentElement) && e !== document.documentElement) {
      const s = cs(e);
      // An absolute box is clipped only from its containing block upwards.
      if (pos === "absolute" && s.position === "static") continue;
      pos = s.position;
      const ox = s.overflowX;
      const oy = s.overflowY;
      if (ox === "visible" && oy === "visible") continue;
      const r = e.getBoundingClientRect();
      const l = r.left + e.clientLeft;
      const t = r.top + e.clientTop;
      if (ox !== "visible") {
        if (l > c.l) (c.l = l), (c.lBy = e);
        if (l + e.clientWidth < c.r) (c.r = l + e.clientWidth), (c.rBy = e);
        if (/(auto|scroll)/.test(ox)) scrollsX = true;
        else if (!scrollsX) (hard.l = Math.max(hard.l, l)), (hard.r = Math.min(hard.r, l + e.clientWidth));
      }
      if (oy !== "visible") {
        if (t > c.t) (c.t = t), (c.tBy = e);
        if (t + e.clientHeight < c.b) (c.b = t + e.clientHeight), (c.bBy = e);
        if (/(auto|scroll)/.test(oy)) scrollsY = true;
        else if (!scrollsY) (hard.t = Math.max(hard.t, t)), (hard.b = Math.min(hard.b, t + e.clientHeight));
      }
    }
    return { c, hard };
  };

  const findings = [];
  const add = (kind, el, extra = {}) => findings.push({ kind, ...desc(el), ...extra });
  const flagged = new Map(); // element → `${kind}|${clipper}` so only the outermost is reported
  const boxes = [];
  const scrollers = [];
  const lineTops = (rects) => {
    const tops = [];
    for (const r of rects) {
      if (r.width < 1 || r.height < 1) continue;
      if (!tops.some((t) => Math.abs(t - r.top) < r.height / 2)) tops.push(r.top);
    }
    return tops;
  };
  const SINGLE_LINE = "button, [role=button], a, th, [role=columnheader], [role=tab], summary, label, h1, h2, h3, dt, legend, option";

  const all = document.body.querySelectorAll("*");
  for (const el of all) {
    const tag = el.tagName.toLowerCase();
    if (tag === "script" || tag === "style" || tag === "template") continue;
    const s = cs(el);
    if (s.display === "none") continue;
    const r = el.getBoundingClientRect();
    const inSvg = el instanceof SVGElement && tag !== "svg";

    // Scroll containers and whether they scroll sideways.
    if (!inSvg && (/(auto|scroll)/.test(s.overflowX) || /(auto|scroll)/.test(s.overflowY))) {
      const bw = parseFloat(s.borderLeftWidth) + parseFloat(s.borderRightWidth);
      const info = {
        ...desc(el),
        text: "",
        extraX: el.scrollWidth - el.clientWidth,
        extraY: el.scrollHeight - el.clientHeight,
        bar: Math.round(el.offsetWidth - el.clientWidth - bw),
        gutter: s.scrollbarGutter,
        overflowX: s.overflowX,
        overflowY: s.overflowY,
      };
      scrollers.push(info);
      if (info.extraX > 1 && /(auto|scroll)/.test(s.overflowX)) {
        // Who sticks out: descendants ending right of the content box, visible or not.
        const limit = r.left + el.clientLeft + el.clientWidth + el.scrollLeft * 0;
        const who = [];
        for (const d of el.querySelectorAll("*")) {
          const dr = d.getBoundingClientRect();
          if (dr.width > 0 && dr.right > limit + 1 && !(d.parentElement !== el && who.some((w) => w.el.contains(d)))) {
            who.push({ el: d, by: Math.round(dr.right - limit), shown: shown(d) });
          }
          if (who.length >= 6) break;
        }
        add("hscroll", el, {
          text: "",
          extra: info.extraX,
          who: who.map((w) => ({ sel: path(w.el), text: sample(w.el), by: w.by, shown: w.shown })),
        });
      }
    }

    if (r.width <= 0 || r.height <= 0) continue;
    if (!shown(el)) continue;
    // Screen-reader-only content: the shared class, or the same rules inside a container query.
    if (el.closest(".visually-hidden") || getComputedStyle(el).clipPath === "inset(50%)") continue;

    const { c, hard } = clipOf(el);

    // Sticking out of what clips it, sideways.
    if (r.right > c.r + 1 || r.left < c.l - 1) {
      const by = r.right > c.r + 1 ? c.rBy : c.lBy;
      const amount = Math.round(Math.max(r.right - c.r, c.l - r.left));
      let kind;
      if (by === null) kind = "offscreen-x";
      else if (/(auto|scroll)/.test(cs(by).overflowX)) kind = "scrolled-x";
      else if (cs(by).textOverflow === "ellipsis" || s.textOverflow === "ellipsis") kind = "ellipsis";
      else kind = "clipped-x";
      const key = `${kind}|${by ? path(by) : "viewport"}`;
      flagged.set(el, key);
      if (kind !== "scrolled-x" && flagged.get(el.parentElement) !== key) {
        add(kind, el, { by: amount, clipper: by ? path(by) : "viewport", hasText: sample(el) !== "", hint: hintOf(by ?? el) });
      }
    }
    // Cut off at the top or bottom by a non-scrolling ancestor.
    if (r.bottom > hard.b + 1 || r.top < hard.t - 1) {
      const key = "clipped-y";
      flagged.set(el, `${flagged.get(el) ?? ""}#${key}`);
      if (!(flagged.get(el.parentElement) ?? "").includes(key)) {
        add("clipped-y", el, { by: Math.round(Math.max(r.bottom - hard.b, hard.t - r.top)), hasText: sample(el) !== "" });
      }
    }

    if (inSvg) {
      if (tag === "text" && sample(el) !== "") boxes.push({ el, r, text: true });
      continue;
    }

    const own = ownText(el);
    if (own) {
      // Text that does not fit its own box.
      if (s.overflowX !== "visible" && el.scrollWidth > el.clientWidth + 1) {
        add(s.textOverflow === "ellipsis" ? "ellipsis" : "cut-x", el, { by: el.scrollWidth - el.clientWidth, hint: hintOf(el) });
      }
      if (/(hidden|clip)/.test(s.overflowY) && el.scrollHeight > el.clientHeight + 1) {
        add("cut-y", el, { by: el.scrollHeight - el.clientHeight, hint: hintOf(el) });
      }
      const range = document.createRange();
      let rects = [];
      let union = null;
      for (const n of el.childNodes) {
        if (n.nodeType !== 3 || n.nodeValue.trim() === "") continue;
        range.selectNodeContents(n);
        for (const q of range.getClientRects()) {
          if (q.width < 1 || q.height < 1) continue;
          rects.push(q);
          union = union
            ? { left: Math.min(union.left, q.left), top: Math.min(union.top, q.top), right: Math.max(union.right, q.right), bottom: Math.max(union.bottom, q.bottom) }
            : { left: q.left, top: q.top, right: q.right, bottom: q.bottom };
        }
      }
      if (union) {
        // The text's visible part: its own box cuts it too when it does not show overflow.
        const ownX = s.overflowX !== "visible";
        const ownY = s.overflowY !== "visible";
        const v = {
          left: Math.max(union.left, hard.l, ownX ? r.left : -1e9),
          top: Math.max(union.top, hard.t, ownY ? r.top : -1e9),
          right: Math.min(union.right, hard.r, ownX ? r.right : 1e9),
          bottom: Math.min(union.bottom, hard.b, ownY ? r.bottom : 1e9),
        };
        if (v.right - v.left > 1 && v.bottom - v.top > 1) boxes.push({ el, r: v, text: true });
      }
      const lines = lineTops(rects).length;
      if (lines > 1) {
        const single = el.closest(SINGLE_LINE);
        if (single && (single === el || single.contains(el))) add("wrap", el, { lines, host: one(single) });
        // A line break inside a word.
        const text = el.textContent ?? "";
        if (text.length < 400) {
          for (const n of el.childNodes) {
            if (n.nodeType !== 3) continue;
            const v = n.nodeValue;
            let prevTop = null;
            for (let i = 0; i < v.length; i++) {
              if (/\s/.test(v[i])) {
                prevTop = null;
                continue;
              }
              range.setStart(n, i);
              range.setEnd(n, i + 1);
              const q = range.getClientRects()[0];
              if (!q) continue;
              if (prevTop !== null && Math.abs(q.top - prevTop) > q.height / 2 && /[\p{L}\p{N}]/u.test(v[i]) && /[\p{L}\p{N}]/u.test(v[i - 1])) {
                add("midword", el, { at: `${v.slice(Math.max(0, i - 8), i)}|${v.slice(i, i + 8)}` });
                i = v.length;
              }
              prevTop = q.top;
            }
          }
        }
      }
    } else if (/^(button|input|select|textarea)$/.test(tag)) {
      boxes.push({ el, r, text: false });
    }
  }

  function hintOf(el) {
    if (!el) return "none";
    if (el.closest("[title]")) return "title";
    if (el.closest("[aria-describedby]")) return "tooltip";
    return "none";
  }

  // Overlaps between texts and controls on the same layer.
  const layer = (el) => {
    const overlay = el.closest("dialog, [role=dialog], [popover], [role=tooltip], [role=menu], [role=listbox]");
    // A sticky bar (the drawer's actions) is a layer inside its overlay: content scrolls under
    // it by design.
    for (let e = el; e && e !== overlay && e !== document.body; e = e.parentElement) {
      const position = cs(e).position;
      if (position === "sticky" || (!overlay && position === "fixed")) return e;
    }
    return overlay ?? document.body;
  };
  const layers = new Map();
  const layerOf = (el) => {
    if (!layers.has(el)) layers.set(el, layer(el));
    return layers.get(el);
  };
  let overlaps = 0;
  for (let i = 0; i < boxes.length && overlaps < 40; i++) {
    const a = boxes[i];
    for (let j = i + 1; j < boxes.length; j++) {
      const b = boxes[j];
      if (!a.text && !b.text) continue;
      const w = Math.min(a.r.right, b.r.right) - Math.max(a.r.left, b.r.left);
      const h = Math.min(a.r.bottom, b.r.bottom) - Math.max(a.r.top, b.r.top);
      if (w < 2 || h < 3) continue;
      if (a.el.contains(b.el) || b.el.contains(a.el)) continue;
      if (layerOf(a.el) !== layerOf(b.el)) continue;
      overlaps++;
      add("overlap", a.el, { other: desc(b.el), area: `${Math.round(w)}x${Math.round(h)}`, at: R(a.r) });
    }
  }

  const root = document.documentElement;
  if (root.scrollWidth > VW + 1) findings.push({ kind: "doc-hscroll", sel: "html", text: "", within: "", extra: root.scrollWidth - VW });
  if (root.scrollHeight > VH + 1) findings.push({ kind: "doc-vscroll", sel: "html", text: "", within: "", extra: root.scrollHeight - VH });

  return {
    hash: location.hash,
    title: document.title,
    lang: root.lang,
    theme: root.dataset.theme,
    viewport: `${VW}x${VH}`,
    dpr: devicePixelRatio,
    elements: all.length,
    findings,
    scrollers,
  };
}

// Installed before a navigation: records the layout shifts until `__auditShifts()` collects.
function pageWatchShifts() {
  const clean = (el) => [...el.classList].filter((c) => !/^(svelte-|s-)/.test(c)).join(".");
  const one = (el) => el.tagName.toLowerCase() + (clean(el) ? `.${clean(el)}` : "");
  const path = (node) => {
    const el = node.nodeType === 1 ? node : node.parentElement;
    const parts = [];
    for (let e = el; e && e !== document.body && parts.length < 4; e = e.parentElement) parts.unshift(one(e));
    return { sel: parts.join(" > "), text: (el?.textContent ?? "").replace(/\s+/g, " ").trim().slice(0, 50) };
  };
  const R = (r) => `${Math.round(r.x)},${Math.round(r.y)} ${Math.round(r.width)}x${Math.round(r.height)}`;
  window.__auditObserver?.disconnect();
  const seen = [];
  const started = performance.now();
  const observer = new PerformanceObserver((entries) => {
    for (const e of entries.getEntries()) {
      seen.push({
        at: Math.round(e.startTime - started),
        value: Number(e.value.toFixed(4)),
        sources: e.sources.slice(0, 4).map((s) => ({ ...(s.node ? path(s.node) : { sel: "(removed)", text: "" }), from: R(s.previousRect), to: R(s.currentRect) })),
      });
    }
  });
  observer.observe({ type: "layout-shift" });
  window.__auditObserver = observer;
  window.__auditShifts = () => {
    for (const e of observer.takeRecords()) seen.push({ at: Math.round(e.startTime - started), value: Number(e.value.toFixed(4)), sources: [] });
    return seen;
  };
  return true;
}

// Resolves when the page has been quiet for a while and no skeleton is left.
function pageSettle() {
  return new Promise((done) => {
    const start = performance.now();
    let last = start;
    const mo = new MutationObserver(() => (last = performance.now()));
    mo.observe(document.body, { subtree: true, childList: true, attributes: true, characterData: true });
    const tick = () => {
      const now = performance.now();
      const skeleton = document.querySelector(".skeleton") !== null;
      if ((now - start > 900 && now - last > 700 && !skeleton) || now - start > 12000) {
        mo.disconnect();
        requestAnimationFrame(() => requestAnimationFrame(() => done({ ms: Math.round(now - start), skeleton })));
      } else setTimeout(tick, 100);
    };
    tick();
  });
}
/* eslint-enable */

// ---------------------------------------------------------------------------------------------
// CDP and Win32 plumbing
// ---------------------------------------------------------------------------------------------

async function targets() {
  try {
    return (await (await fetch(`http://127.0.0.1:${PORT}/json`)).json()).filter((t) => t.type === "page");
  } catch {
    return [];
  }
}

async function waitFor(page, ms = 20000) {
  for (let t = 0; t < ms; t += 250) {
    const found = (await targets()).find((x) => x.url.includes(`/${page}.html`));
    if (found) return found;
    await sleep(250);
  }
  throw new Error(`no ${page} page on CDP port ${PORT}`);
}

async function connect(target) {
  const ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((ok, fail) => {
    ws.addEventListener("open", ok);
    ws.addEventListener("error", fail);
  });
  let id = 0;
  const pending = new Map();
  ws.addEventListener("message", (e) => {
    const m = JSON.parse(e.data);
    if (m.id && pending.has(m.id)) {
      pending.get(m.id)(m);
      pending.delete(m.id);
    }
  });
  const send = (method, params = {}) =>
    new Promise((r) => {
      id += 1;
      pending.set(id, r);
      ws.send(JSON.stringify({ id, method, params }));
    });
  const evaluate = async (expression) => {
    const r = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.result?.exceptionDetails) {
      throw new Error(r.result.exceptionDetails.exception?.description ?? r.result.exceptionDetails.text);
    }
    return r.result?.result?.value;
  };
  return {
    send,
    evaluate,
    call: (fn, ...args) => evaluate(`(${fn})(${args.map((a) => JSON.stringify(a)).join(",")})`),
    invoke: (cmd, args = {}) =>
      evaluate(`window.__TAURI_INTERNALS__.invoke(${JSON.stringify(cmd)}, ${JSON.stringify(args)}).then(() => "ok", (e) => "error: " + e)`),
    close: () => ws.close(),
  };
}

/** The long-running PowerShell helper: one JSON answer per command line. */
function startWin() {
  const ps = spawn("pwsh", ["-NoProfile", "-NonInteractive", "-File", join(here, "audit-layout-win.ps1")], {
    stdio: ["pipe", "pipe", "inherit"],
  });
  const lines = createInterface({ input: ps.stdout });
  const waiting = [];
  lines.on("line", (line) => waiting.shift()?.(JSON.parse(line)));
  // A helper that died must not leave the run waiting for an answer.
  ps.on("exit", (code) => {
    for (const answer of waiting.splice(0)) answer({ error: `the Win32 helper exited (${code})` });
  });
  const ask = (command) =>
    new Promise((ok, fail) => {
      waiting.push((answer) => (answer.error ? fail(new Error(`${command}: ${answer.error}`)) : ok(answer)));
      ps.stdin.write(`${command}\n`);
    });
  return { ask, close: () => ps.stdin.end() };
}

function appProcesses() {
  const r = spawnSync(
    "pwsh",
    ["-NoProfile", "-Command", "Get-Process tokenradar-app -ErrorAction SilentlyContinue | ForEach-Object { \"$($_.Id)|$($_.Path)\" }"],
    { encoding: "utf8" },
  );
  return r.stdout
    .split(/\r?\n/)
    .filter(Boolean)
    .map((line) => {
      const [pid, path] = line.split("|");
      return { pid: Number(pid), path: path ?? "" };
    });
}

const ours = (p) => resolve(p.path).toLowerCase() === exe.toLowerCase();

/** Refuses to run next to the installed app; stops a leftover copy of ours. */
function claimSingleInstance() {
  const running = appProcesses();
  const foreign = running.filter((p) => !ours(p));
  if (foreign.length > 0) {
    throw new Error(`another TokenRadar is running (${foreign.map((p) => p.path).join(", ")}); close it first`);
  }
  for (const p of running) process.kill(p.pid);
}

async function launch(env) {
  if (!existsSync(exe)) throw new Error(`no ${exe}; run "prepare" first`);
  try {
    await fetch("http://localhost:1420/main.html");
  } catch {
    throw new Error("Vite is not serving on :1420; run `pnpm -C app dev`");
  }
  claimSingleInstance();
  await sleep(500);
  const app = spawn(exe, [], {
    // The debug build writes the TypeScript bindings relative to this directory.
    cwd: join(root, "app/src-tauri"),
    env: {
      ...process.env,
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}`,
      TOKENRADAR_SKIP_ONBOARDING: "1",
      // The copy must not serve the user's statusline pipe; the CLI spools meanwhile.
      TOKENRADAR_NO_PIPE: "1",
      ...env,
    },
    stdio: "ignore",
  });
  return app;
}

function prepare() {
  claimSingleInstance();
  const built = join(root, "target/debug/tokenradar-app.exe");
  if (!existsSync(built)) throw new Error(`no ${built}; run \`cargo build -p tokenradar-app\``);
  const data = join(work, "data");
  rmSync(data, { recursive: true, force: true });
  mkdirSync(data, { recursive: true });
  copyFileSync(built, exe);
  writeFileSync(join(work, "portable"), "");
  if (flag("real")) {
    const real = join(process.env.LOCALAPPDATA ?? "", "TokenRadar");
    const copied = [];
    for (const name of ["tokenradar.db", "tokenradar.db-wal", "tokenradar.db-shm", "config.toml"]) {
      if (existsSync(join(real, name))) {
        copyFileSync(join(real, name), join(data, name));
        copied.push(name);
      }
    }
    console.log(`copied from the real data directory: ${copied.join(", ")}`);
  }
  console.log(`portable copy ready in ${work}`);
}

// ---------------------------------------------------------------------------------------------
// The grid
// ---------------------------------------------------------------------------------------------

function parseSize(text) {
  if (text === "max") return { name: "max", max: true };
  const [w, h] = text.split("x").map(Number);
  return { name: text, w, h };
}

async function findWindow(win, pid, wanted) {
  for (let i = 0; i < 40; i++) {
    const { windows } = await win.ask(`list ${pid}`);
    const found = windows.find(wanted);
    if (found) return found;
    await sleep(250);
  }
  throw new Error("window not found");
}

/** One state: watch shifts, go there, settle, scan, capture. */
async function visit(page, win, windowOf, dir, name, go, { scrollShots = true } = {}) {
  await page.call(pageWatchShifts);
  await go();
  const settled = await page.call(pageSettle);
  const shifts = (await page.evaluate("window.__auditShifts()")).filter((s) => s.value >= 0.0005);
  const scan = await page.call(pageScan);
  const hwnd = await windowOf();
  const shots = [];
  const shot = async (suffix) => {
    const file = join(dir, `${name}${suffix}.png`);
    await win.ask(`shot ${hwnd} ${file}`);
    shots.push(file);
  };
  await shot("");
  if (scrollShots) {
    // The rest of a long page, a screenful at a time.
    for (let i = 1; i <= 3; i++) {
      const moved = await page.evaluate(`(() => {
        const m = document.querySelector("main");
        if (!m || getComputedStyle(m).overflowY === "hidden") return false;
        const before = m.scrollTop;
        m.scrollTop = before + m.clientHeight - 80;
        return m.scrollTop > before + 4;
      })()`);
      if (!moved) break;
      await sleep(250);
      await shot(`-s${i}`);
    }
    await page.evaluate(`(() => { const m = document.querySelector("main"); if (m) m.scrollTop = 0; })()`);
  }
  return { name, settled, shifts, ...scan, shots };
}

async function setSize(page, win, hwnd, size) {
  if (size.max) await win.ask(`workarea ${hwnd}`);
  else {
    const dpr = await page.evaluate("devicePixelRatio");
    await win.ask(`client ${hwnd} ${Math.round(size.w * dpr)} ${Math.round(size.h * dpr)}`);
  }
  await sleep(600);
  return page.evaluate("innerWidth + 'x' + innerHeight");
}

async function runMain() {
  const sizes = list("sizes", "900x600,1180x760,max").map(parseSize);
  const locales = list("locales", "tr,en");
  const themes = list("themes", "light,dark");
  const only = list("only", "");
  const out = resolve(option("out", join(work, "out", "main")));
  mkdirSync(out, { recursive: true });

  const app = await launch({});
  const win = startWin();
  let page;
  try {
    // The first instance sits in the tray; a second launch asks it for the main window.
    await sleep(4000);
    spawnSync(exe, ["tokenradar://main/overview"], { cwd: join(root, "app/src-tauri") });
    page = await connect(await waitFor("main"));
    await page.call(pageSettle);
    const { hwnd } = await findWindow(win, app.pid, (w) => w.title.includes("TokenRadar") && w.clientWidth > 600);

    // Real rows for the detail pages: the longest names on the lists.
    const pick = async (hash, js) => {
      await page.evaluate(`location.hash = ${JSON.stringify(hash)}`);
      await page.call(pageSettle);
      return page.evaluate(js);
    };
    const clickLongestRow = `(async () => {
      const rows = [...document.querySelectorAll('[role=grid] .row[role=row]')];
      if (rows.length === 0) return null;
      rows.sort((a, b) => b.textContent.length - a.textContent.length);
      const before = location.hash;
      rows[0].click();
      await new Promise((r) => setTimeout(r, 300));
      return location.hash === before ? null : location.hash;
    })()`;
    const longestLink = (prefix) => `(() => {
      const links = [...document.querySelectorAll('a[href^="${prefix}"]')];
      links.sort((a, b) => b.textContent.length - a.textContent.length);
      return links[0]?.getAttribute("href") ?? null;
    })()`;
    const session = await pick("#sessions", clickLongestRow);
    const project = await pick("#projects?view=tree", longestLink("#projects/"));
    const week = await pick("#windows?tab=weeks", longestLink("#windows/"));
    const window5h = await pick("#windows?tab=list", clickLongestRow);

    const states = [
      ["overview", "#overview"],
      ["windows", "#windows"],
      ["windows-weeks", "#windows?tab=weeks"],
      ["windows-list", "#windows?tab=list"],
      ["windows-drawer", window5h],
      ["windows-week-drawer", week],
      ["sessions", "#sessions"],
      ["sessions-all", "#sessions?range=all"],
      ["session-detail", session],
      ["projects", "#projects"],
      ["projects-tree", "#projects?view=tree"],
      ["projects-all-temp", "#projects?range=all&temp=1"],
      ["project-detail", project],
      ["patterns", "#patterns"],
      ["patterns-percent", "#patterns?metric=percent"],
      ["settings-general", "#settings/general"],
      ["settings-sources", "#settings/sources"],
      ["settings-statusline", "#settings/statusline"],
      ["settings-notifications", "#settings/notifications"],
      ["settings-privacy", "#settings/privacy"],
      ["settings-about", "#settings/about"],
    ].filter(([name, hash]) => hash && matches(name, only));
    console.log(`states: ${states.map(([n]) => n).join(", ")}`);

    const results = [];
    for (const size of sizes) {
      const actual = await setSize(page, win, hwnd, size);
      for (const locale of locales) {
        // One change per call: both in one tick left the theme half applied (Step 12p).
        await page.invoke("set_locale", { locale });
        await sleep(500);
        for (const theme of themes) {
          await page.invoke("set_theme", { theme });
          await sleep(500);
          const combo = `${size.name}-${locale}-${theme}`;
          const dir = join(out, combo);
          mkdirSync(dir, { recursive: true });
          let n = 0;
          for (const [name, hash] of states) {
            n += 1;
            // Leave first, so the page loads again and its skeleton shows.
            await page.evaluate(`location.hash = ${JSON.stringify(name.startsWith("settings") ? "#overview" : "#settings/about")}`);
            await sleep(350);
            const r = await visit(page, win, () => hwnd, dir, `${String(n).padStart(2, "0")}-${name}`, () =>
              page.evaluate(`location.hash = ${JSON.stringify(hash)}`),
            );
            results.push({ combo, size: size.name, actual, locale, theme, ...r });
            process.stdout.write(`${combo} ${name}: ${r.findings.length} findings, ${r.shifts.length} shifts\n`);
          }
        }
      }
    }
    writeFileSync(join(out, "results.json"), JSON.stringify(results, null, 1));
    writeFileSync(join(out, "report.md"), report(results));
    console.log(`report: ${join(out, "report.md")}`);
  } finally {
    page?.close();
    win.close();
    if (flag("keep")) app.unref();
    else app.kill();
  }
}

const SCENES = [
  "ok", "crit", "many", "quiet", "loading", "indexing", "no-limits", "estimate", "token-stale",
  "offline", "stale", "drift", "unpriced", "no-claude", "five-hour-only", "no-five-hour",
];

async function runPanel() {
  const real = flag("real");
  const locales = list("locales", "tr,en");
  const themes = list("themes", "light,dark");
  const only = list("only", "");
  const scenes = real ? ["real"] : SCENES.filter((s) => matches(s, only));
  const out = resolve(option("out", join(work, "out", real ? "panel-real" : "panel")));
  mkdirSync(out, { recursive: true });

  const app = await launch({
    TOKENRADAR_PANEL_SCENARIO: "open",
    ...(real ? {} : { TOKENRADAR_FAKE_LIMITS: `panel:${scenes[0]}` }),
  });
  const win = startWin();
  let page;
  try {
    page = await connect(await waitFor("panel"));
    await page.call(pageSettle);
    // The panel's size follows its content, so its window is looked up for every capture.
    const panelWindow = async () =>
      (await findWindow(win, app.pid, (w) => /panel/i.test(w.title) || (w.clientWidth > 300 && w.clientWidth < 700))).hwnd;
    const results = [];
    for (const locale of locales) {
      await page.invoke("set_locale", { locale });
      await sleep(500);
      for (const theme of themes) {
        await page.invoke("set_theme", { theme });
        await sleep(500);
        const combo = `${locale}-${theme}`;
        const dir = join(out, combo);
        mkdirSync(dir, { recursive: true });
        for (const scene of scenes) {
          for (const view of ["summary", "detail"]) {
            const name = `${scene}-${view}`;
            const r = await visit(
              page,
              win,
              panelWindow,
              dir,
              name,
              async () => {
                if (!real) await page.invoke("fake_panel_scene", { scene });
                await sleep(200);
                // The view switch exists only when the scene has something to detail.
                await page.evaluate(`(() => {
                  const tabs = [...document.querySelectorAll('[role=tablist] [role=tab]')];
                  tabs[${view === "summary" ? 0 : 1}]?.click();
                })()`);
              },
              { scrollShots: false },
            );
            const tabs = await page.evaluate(`[...document.querySelectorAll('[role=tab]')].map((t) => t.getAttribute('aria-selected')).join(',')`);
            results.push({ combo, size: "panel", actual: r.viewport, locale, theme, ...r, tabs });
            process.stdout.write(`${combo} ${name}: ${r.findings.length} findings, ${r.shifts.length} shifts\n`);
          }
        }
      }
    }
    writeFileSync(join(out, "results.json"), JSON.stringify(results, null, 1));
    writeFileSync(join(out, "report.md"), report(results));
    console.log(`report: ${join(out, "report.md")}`);
  } finally {
    page?.close();
    win.close();
    if (flag("keep")) app.unref();
    else app.kill();
  }
}

// ---------------------------------------------------------------------------------------------
// The report: identical findings from different combinations are merged into one line.
// ---------------------------------------------------------------------------------------------

function report(results) {
  const combos = [...new Set(results.map((r) => r.combo))];
  const merged = new Map();
  const note = (state, kind, what, detail, combo) => {
    const key = `${state}|${kind}|${what}`;
    const entry = merged.get(key) ?? { state, kind, what, details: new Set(), combos: new Set() };
    entry.details.add(detail);
    entry.combos.add(combo);
    merged.set(key, entry);
  };
  for (const r of results) {
    for (const f of r.findings) {
      const extra = [
        f.by != null ? `by ${f.by}px` : "",
        f.extra != null ? `+${f.extra}px` : "",
        f.lines ? `${f.lines} lines` : "",
        f.at && typeof f.at === "string" ? `at "${f.at}"` : "",
        f.hint ? `hint: ${f.hint}` : "",
        f.clipper ? `clipper: ${f.clipper}` : "",
        f.other ? `with: ${f.other.sel} "${f.other.text}"` : "",
        f.who ? `who: ${f.who.map((w) => `${w.sel} "${w.text.slice(0, 30)}" +${w.by}${w.shown ? "" : " (hidden)"}`).join("; ")}` : "",
      ]
        .filter(Boolean)
        .join(", ");
      note(r.name, f.kind, `${f.sel}${f.within ? `  [${f.within}]` : ""}`, `"${f.text}" ${extra}`, r.combo);
    }
    for (const s of r.shifts) {
      for (const source of s.sources.length > 0 ? s.sources : [{ sel: "(unknown)", text: "", from: "", to: "" }]) {
        note(r.name, "shift", source.sel, `"${source.text}" ${source.from} → ${source.to} (score ${s.value}, ${s.at} ms)`, r.combo);
      }
    }
    if (r.settled.skeleton) note(r.name, "skeleton-stays", "(page)", `still a skeleton after ${r.settled.ms} ms`, r.combo);
  }
  const lines = [`# Layout audit`, "", `Combinations (${combos.length}): ${combos.join(", ")}`, ""];
  const byState = new Map();
  for (const e of merged.values()) byState.set(e.state, [...(byState.get(e.state) ?? []), e]);
  for (const [state, entries] of byState) {
    lines.push(`## ${state}`, "");
    entries.sort((a, b) => a.kind.localeCompare(b.kind) || b.combos.size - a.combos.size);
    for (const e of entries) {
      const where = e.combos.size === combos.length ? "all" : [...e.combos].join(", ");
      lines.push(`- **${e.kind}** \`${e.what}\` — ${where}`);
      for (const d of [...e.details].slice(0, 4)) lines.push(`  - ${d}`);
      if (e.details.size > 4) lines.push(`  - … ${e.details.size - 4} more`);
    }
    lines.push("");
  }
  // Scroll containers that can gain a scrollbar and so move their content.
  const bars = new Map();
  for (const r of results) {
    for (const s of r.scrollers) {
      const key = `${r.name}|${s.sel}`;
      const e = bars.get(key) ?? { state: r.name, sel: s.sel, gutter: s.gutter, scrolling: 0, still: 0, bar: 0 };
      if (s.extraY > 1) (e.scrolling += 1), (e.bar = Math.max(e.bar, s.bar));
      else e.still += 1;
      bars.set(key, e);
    }
  }
  lines.push("## Scroll containers", "");
  for (const e of bars.values()) {
    if (e.scrolling === 0) continue;
    lines.push(`- ${e.state} \`${e.sel}\`: scrolls in ${e.scrolling}, fits in ${e.still}; bar ${e.bar}px; scrollbar-gutter: ${e.gutter}`);
  }
  return `${lines.join("\n")}\n`;
}

try {
  if (mode === "prepare") prepare();
  else if (mode === "main") await runMain();
  else if (mode === "panel") await runPanel();
  else {
    console.error("usage: node scripts/audit-layout.mjs prepare [--real] | main | panel [--real]");
    process.exit(2);
  }
} catch (error) {
  console.error(String(error?.message ?? error));
  process.exit(1);
}
