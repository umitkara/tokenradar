<!--
  Component gallery (development builds only). Every component in every state; theme and
  language switch here without touching the user's settings.
-->
<script lang="ts">
import { getCurrentWindow } from "@tauri-apps/api/window";
import Chart from "../../lib/chart/Chart.svelte";
import Button from "../../lib/components/Button.svelte";
import Card from "../../lib/components/Card.svelte";
import EmptyState from "../../lib/components/EmptyState.svelte";
import IconButton from "../../lib/components/IconButton.svelte";
import LimitBar from "../../lib/components/LimitBar.svelte";
import RingGauge from "../../lib/components/RingGauge.svelte";
import SessionRow from "../../lib/components/SessionRow.svelte";
import Skeleton from "../../lib/components/Skeleton.svelte";
import SourceBadge from "../../lib/components/SourceBadge.svelte";
import Sparkline from "../../lib/components/Sparkline.svelte";
import Toggle from "../../lib/components/Toggle.svelte";
import Tooltip from "../../lib/components/Tooltip.svelte";
import type { Locale } from "../../lib/i18n/format";
import { locale, setLocale, t } from "../../lib/i18n/i18n.svelte";
import type { Source, ThemePref, TimeSeries } from "../../lib/ipc/bindings";
import { inTauri } from "../../lib/ipc/runtime";
import { applyTheme, settings } from "../../lib/settings.svelte";
import CapacityCard from "../main/capacity/CapacityCard.svelte";
import WeekWhy from "../main/capacity/WeekWhy.svelte";
import Freshness from "../main/Freshness.svelte";
import LoadError from "../main/LoadError.svelte";
import ChartSection from "../main/overview/ChartSection.svelte";
import type { ChartRange } from "../main/overview/chart";
import OverviewBody from "../main/overview/OverviewBody.svelte";
import PatternsPage from "../main/patterns/PatternsPage.svelte";
import ProjectDetail from "../main/projects/ProjectDetail.svelte";
import ProjectList from "../main/projects/ProjectList.svelte";
import { sinceQuery } from "../main/sessions/filter";
import SessionDetail from "../main/sessions/SessionDetail.svelte";
import SessionList from "../main/sessions/SessionList.svelte";
import WindowDrawer from "../main/windows/WindowDrawer.svelte";
import WindowsPage from "../main/windows/WindowsPage.svelte";
import Detail from "../panel/Detail.svelte";
import { detailOf, session, snapshot } from "../panel/fixtures";
import {
  capacityFiveDemo,
  capacityLimitsDemo,
  capacityPooledDemo,
  capacityUnknownDemo,
  capacityWeeklyDemo,
  weekWhyDemo,
  weekWhyEarlyDemo,
  weekWhyEstimatedDemo,
} from "./capacity";
import { emptyChart, sparks, twoLines, weeklyOnly } from "./charts";
import { bars as initialBars, limit, nudge, ringCases, sessions, weekly } from "./fixtures";
import { explainDemo, overviewDemo } from "./overview";
import {
  projectActivityDemo,
  projectBranchesDemo,
  projectChoicesDemo,
  projectDetailDemo,
  projectSessionsDemo,
  projectsDemo,
  projectTotalsDemo,
  projectTreeDemo,
} from "./projects";
import { sessionDetailDemo, sessionsDemo, sessionTotalsDemo } from "./sessions";
import { digestDemo, mixSingleDemo, paceDemo, thresholdsDemo } from "./weekly";
import {
  heatmapDemo,
  mixDemo,
  riskDemo,
  stripDemo,
  weeksDemo,
  windowDetailDemo,
  windowDetailWeakDemo,
  windowRowsDemo,
} from "./windows";

let rings = $state(ringCases);
let bars = $state(initialBars);
let theme = $state<ThemePref>("system");
let estimates = $state(true);
/** The overview demo's chart range, switched in place (the page keeps it in the URL). */
let chartRange = $state<ChartRange>("week");
/** The overview chart's scoped line (Step 18i), shown in the gallery to see its colour. */
let chartScoped = $state(true);
/** The explained range: the last six hours, so the panel shows filled (Step 18m). */
const HOUR_MS = 3_600_000;
let chartSel = $state<{ from: number; to: number } | null>({
  from: Math.floor(Date.now() / HOUR_MS) * HOUR_MS - 30 * HOUR_MS,
  to: Math.floor(Date.now() / HOUR_MS) * HOUR_MS - 24 * HOUR_MS,
});
const explainSessions = sessionsDemo(Date.now(), 8);

/** A synthetic Fable limit over the weekly series: the weekly points, steeper (Step 18i). */
function scopedDemo(series: TimeSeries[]): TimeSeries[] {
  return series
    .filter((x) => x.limit.kind === "weekly_all")
    .map((x) => ({
      ...x,
      limit: { kind: "weekly_scoped" as const, scope: { model: "Fable" } },
      points: x.points.map((p) => ({
        ...p,
        percent: p.percent == null ? null : Math.min(100, Math.round(p.percent * 1.4)),
      })),
      windows: [],
    }));
}
const overview = overviewDemo();
const drawerDemo = windowDetailDemo(Date.now());
const weakDrawerDemo = windowDetailWeakDemo(Date.now());
const capacityScenes = [
  { key: "weekly", history: capacityWeeklyDemo(Date.now()) },
  { key: "five", history: capacityFiveDemo(Date.now()) },
  { key: "pooled", history: capacityPooledDemo(Date.now()) },
  { key: "unknown", history: capacityUnknownDemo(Date.now()) },
];
const whyScenes = [
  { key: "estimated", data: weekWhyEstimatedDemo(898, drawerDemo.window.starts_at) },
  { key: "early", data: weekWhyEarlyDemo(898, drawerDemo.window.starts_at) },
];
const paceScenes = [0, 2, 8].map((n) => ({ n, pace: paceDemo(Date.now(), n) }));

const DAY = 24 * 3_600_000;
/** Rows of the sessions list demo; `?rows=10000` for the frame-time measurement. */
const sessionRows = Math.min(
  20_000,
  Math.max(1, Number(new URLSearchParams(location.search).get("rows")) || 40),
);
/** The panel's detail view (ADR-048): ahead of the time line, two costed sessions. */
const detailSnapshot = snapshot({
  limits: [
    limit(42, { projected: 68 }),
    weekly(64, { resetsIn: 3 * DAY + 5 * 3_600_000, projected: 118 }),
    weekly(12, { kind: "weekly_scoped", model: "Fable", source: "api", resetsIn: 3 * DAY }),
  ],
  live_sessions: [
    session(1, { name: "panel-layout", share_percent: 18.4, cost: 2_570_000 }),
    session(2, { name: "upload-test", project: "web-shop", share_percent: 9.2, cost: 1_290_000 }),
  ],
});
const detail = detailOf(detailSnapshot);

const SOURCES: Source[] = ["statusline", "api", "estimate", "codex_log"];
const THEMES: ThemePref[] = ["system", "light", "dark"];
const LOCALES: Locale[] = ["en", "tr"];

function pickTheme(pref: ThemePref) {
  theme = pref;
  applyTheme(pref);
  // The backdrop follows the window theme; the gallery never persists it.
  if (inTauri()) void getCurrentWindow().setTheme(pref === "system" ? null : pref);
}

/** T, L and C cycle theme, language and values: quick to drive from a screenshot script. */
function onKey(e: KeyboardEvent) {
  if (e.ctrlKey || e.altKey || e.metaKey || e.target instanceof HTMLInputElement) return;
  const key = e.key.toLowerCase();
  if (key === "t") pickTheme(THEMES[(THEMES.indexOf(theme) + 1) % THEMES.length] ?? "system");
  else if (key === "l") setLocale(locale() === "en" ? "tr" : "en", settings.view.hour12);
  else if (key === "c") change();
}

function change() {
  rings = rings.map((r) => ({
    ...r,
    inner: r.inner && nudge(r.inner),
    outer: r.outer && nudge(r.outer),
  }));
  bars = bars.map(nudge);
}
</script>

<svelte:window onkeydown={onKey} />

<main>
  <header>
    <h1>{t("gallery-title")}</h1>
    <div class="controls">
      <div class="segmented" role="group" aria-label={t("gallery-theme")}>
        {#each THEMES as pref}
          <Button aria-pressed={theme === pref} onclick={() => pickTheme(pref)}>
            {t(`gallery-theme-${pref}`)}
          </Button>
        {/each}
      </div>
      <div class="segmented" role="group" aria-label={t("gallery-language")}>
        {#each LOCALES as l}
          <Button aria-pressed={locale() === l} onclick={() => setLocale(l, settings.view.hour12)}>
            {l.toLocaleUpperCase("en")}
          </Button>
        {/each}
      </div>
      <Button variant="primary" onclick={change}>{t("gallery-replay")}</Button>
    </div>
  </header>

  <section>
    <h2>{t("gallery-ring")}</h2>
    <div class="rings">
      {#each rings as ring (ring.key)}
        <figure>
          <RingGauge inner={ring.inner} outer={ring.outer} />
          <figcaption>{t(ring.key)}</figcaption>
        </figure>
      {/each}
    </div>
  </section>

  <section>
    <h2>{t("gallery-charts")}</h2>
    <div class="stack">
      <Card title={t("gallery-chart-two")}>
        <Chart model={twoLines({ fiveHour: t("limit-five-hour"), weekly: t("limit-weekly") })} />
      </Card>
      <div class="columns">
        <Card title={t("gallery-chart-weekly")}>
          <Chart model={weeklyOnly(t("limit-weekly"))} height={160} />
        </Card>
        <Card title={t("gallery-chart-empty")}>
          <Chart model={emptyChart()} height={160} />
        </Card>
      </div>
      <Card title={t("gallery-sparklines")}>
        <ul class="sparks">
          {#each sparks as spark (spark.key)}
            <li><Sparkline values={spark.values} label={t(spark.key)} /><span>{t(spark.key)}</span></li>
          {/each}
        </ul>
      </Card>
    </div>
  </section>

  <section id="overview">
    <h2>{t("gallery-overview")}</h2>
    <div class="overview">
      <OverviewBody
        {overview}
        chart={{
          range: chartRange,
          extra: {
            pace: paceScenes[2]?.pace ?? null,
            month: overview.series,
            scoped: scopedDemo(overview.series),
          },
          onrange: (r) => (chartRange = r),
          scoped: chartScoped,
          onscoped: (on) => (chartScoped = on),
          sel: chartSel,
          onsel: (s) => (chartSel = s),
          explained: chartSel ? explainDemo(chartSel, explainSessions) : null,
        }}
      />
    </div>
  </section>
  <section id="weekly">
    <h2>{t("gallery-weekly")}</h2>
    <div class="overview">
      {#each paceScenes as scene (scene.n)}
        <h3>{t(`gallery-pace-${scene.n}`)}</h3>
        <ChartSection {overview} range="week" extra={{ pace: scene.pace, month: null, scoped: null }} onrange={() => {}} />
      {/each}
    </div>
  </section>

  <!-- `?rows=10000` fills the list for the frame-time measurement (docs/perf). -->
  <section id="sessions">
    <h2>{t("gallery-sessions")}</h2>
    <div class="sessions">
      <SessionList
        query=""
        preset={sessionsDemo(Date.now(), sessionRows)}
        presetTotals={sessionTotalsDemo(sessionsDemo(Date.now(), sessionRows), Date.now())}
        presetChoices={projectChoicesDemo(Date.now())}
      />
    </div>
    <!-- Step 18i: the list a heat map cell opens (weekday and hour chip, no impact column). -->
    <h3>{t("gallery-sessions-slot")}</h3>
    <div class="sessions">
      <SessionList
        query="slot=2-14&sort=cost"
        preset={sessionsDemo(Date.now(), 12)}
        presetTotals={sessionTotalsDemo(sessionsDemo(Date.now(), 12), Date.now())}
        presetChoices={projectChoicesDemo(Date.now())}
      />
    </div>
  </section>

  <section id="session-detail">
    <h2>{t("gallery-session-detail")}</h2>
    <div class="overview">
      <SessionDetail id={1000} preset={sessionDetailDemo(Date.now())} />
    </div>
  </section>

  <section id="projects">
    <h2>{t("gallery-projects")}</h2>
    <div class="sessions">
      <!-- Opened as the overview's "All of this week's projects" link: the "since" chip. -->
      <ProjectList query="{sinceQuery(Date.now() - 3 * 86_400_000 - 4 * 3_600_000)}&sort=impact" preset={{ rows: projectsDemo(Date.now(), sessionRows === 40 ? 24 : sessionRows), nodes: [], totals: projectTotalsDemo(projectsDemo(Date.now(), sessionRows === 40 ? 24 : sessionRows), Date.now(), 3) }} />
    </div>
  </section>

  <section id="project-tree">
    <h2>{t("gallery-project-tree")}</h2>
    <div class="sessions">
      <ProjectList query="view=tree" preset={{ rows: [], nodes: projectTreeDemo(Date.now()), totals: projectTotalsDemo(projectsDemo(Date.now(), 6), Date.now(), 3) }} />
    </div>
  </section>

  <section id="project-detail">
    <h2>{t("gallery-project-detail")}</h2>
    <div class="overview">
      <ProjectDetail
        id={100}
        query=""
        preset={projectDetailDemo(Date.now())}
        presetSessions={projectSessionsDemo(Date.now())}
        presetActivity={projectActivityDemo(Date.now())}
        presetBranches={projectBranchesDemo(Date.now())}
      />
    </div>
  </section>

  <section id="weeks">
    <h2>{t("gallery-weeks")}</h2>
    <div class="overview">
      <WindowsPage
        query=""
        preset={{
          weeks: weeksDemo(Date.now()),
          strip: stripDemo(Date.now()),
          rows: windowRowsDemo(Date.now()),
          digest: digestDemo(Date.now(), false),
        }}
      />
    </div>
  </section>

  <section id="strip">
    <h2>{t("gallery-strip")}</h2>
    <div class="sessions">
      <WindowsPage
        query="tab=strip"
        preset={{ weeks: weeksDemo(Date.now()), strip: stripDemo(Date.now()), rows: windowRowsDemo(Date.now()) }}
      />
    </div>
  </section>

  <section id="window-list">
    <h2>{t("gallery-window-list")}</h2>
    <div class="sessions">
      <WindowsPage
        query="tab=list"
        preset={{ weeks: weeksDemo(Date.now()), strip: stripDemo(Date.now()), rows: windowRowsDemo(Date.now()) }}
      />
    </div>
  </section>

  <section id="window-detail">
    <h2>{t("gallery-window-detail")}</h2>
    <div class="overview">
      <WindowDrawer
        id={898}
        query=""
        inline
        preset={drawerDemo}
        presetDigest={digestDemo(Date.now(), false, drawerDemo.window)}
        presetWhy={{ data: weekWhyDemo(898, drawerDemo.window.starts_at), limits: capacityLimitsDemo }}
        presetSel={{ from: drawerDemo.window.starts_at + 3 * 86_400_000, to: drawerDemo.window.starts_at + 4 * 86_400_000 + 6 * HOUR_MS }}
        presetExplained={explainDemo(
          { from: drawerDemo.window.starts_at + 3 * 86_400_000, to: drawerDemo.window.starts_at + 4 * 86_400_000 + 6 * HOUR_MS },
          explainSessions,
          { kind: drawerDemo.window.kind, scope: drawerDemo.window.scope },
        )}
      />
    </div>
  </section>

  <section id="honest">
    <h2>{t("gallery-honest")}</h2>
    <div class="overview">
      <div class="row">
        <Freshness state={{ at: Date.now() - 4 * 60_000, failed: false, busy: false }} onrefresh={() => {}} />
        <Freshness state={{ at: Date.now() - 4 * 60_000, failed: true, busy: false }} onrefresh={() => {}} />
      </div>
      <LoadError onretry={() => {}} />
      <LoadError inline text={t("main-more-failed")} onretry={() => {}} />
      <WindowDrawer id={897} query="" inline preset={weakDrawerDemo} presetDigest={digestDemo(Date.now(), true, weakDrawerDemo.window)} />
    </div>
  </section>

  <section id="patterns">
    <h2>{t("gallery-patterns")}</h2>
    <div class="overview">
      <PatternsPage
        query=""
        preset={{
          heatmap: heatmapDemo(Date.now()),
          risk: riskDemo(),
          mix: mixDemo(Date.now()),
          thresholds: { ...thresholdsDemo(Date.now()), five_hour: true },
          capacity: { history: capacityWeeklyDemo(Date.now()), limits: capacityLimitsDemo },
        }}
      />
    </div>
  </section>
  <section id="patterns-weekly">
    <h2>{t("gallery-patterns-weekly")}</h2>
    <div class="overview">
      <PatternsPage
        query="range=week"
        preset={{
          heatmap: heatmapDemo(Date.now()),
          risk: { ...riskDemo(), any: false },
          mix: mixSingleDemo(Date.now()),
          thresholds: thresholdsDemo(Date.now()),
        }}
      />
    </div>
  </section>

  <section id="capacity">
    <h2>{t("gallery-capacity")}</h2>
    <div class="overview">
      {#each capacityScenes as scene (scene.key)}
        <Card title={t(`gallery-capacity-${scene.key}`)}>
          <CapacityCard history={scene.history} limits={capacityLimitsDemo} onlimit={() => {}} />
        </Card>
      {/each}
      {#each whyScenes as scene (scene.key)}
        <Card title={t(`gallery-why-${scene.key}`)}>
          <WeekWhy data={scene.data} limits={capacityLimitsDemo} against="previous" onlimit={() => {}} onagainst={() => {}} />
        </Card>
      {/each}
    </div>
  </section>

  <div class="columns">
    <Card title={t("gallery-bars")}>
      {#snippet corner()}
        <SourceBadge source="statusline" observedAt={Date.now() - 120_000} />
      {/snippet}
      <div class="stack">
        {#each bars as bar, i (i)}
          <LimitBar limit={bar} countdown={bar.kind === "session" ? "relative" : "absolute"} />
        {/each}
      </div>
    </Card>

    <Card title={t("gallery-session-rows")}>
      <div class="stack">
        {#each sessions as s (s.session_id)}
          <SessionRow session={s} />
        {/each}
      </div>
    </Card>

    <Card title={t("gallery-badges")}>
      <div class="row">
        {#each SOURCES as source}
          <SourceBadge {source} observedAt={Date.now() - 7 * 60_000} />
        {/each}
        <SourceBadge source="statusline" observedAt={Date.now() - 60_000} combinedWith="api" />
      </div>
    </Card>

    <Card title={t("gallery-controls")}>
      <div class="stack">
        <div class="row">
          <Button>{t("gallery-button")}</Button>
          <Button variant="primary">{t("gallery-button-primary")}</Button>
          <Button disabled>{t("gallery-button")}</Button>
          <IconButton label={t("gallery-icon-refresh")}>
            <svg viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
              <path
                d="M13 8a5 5 0 1 1-1.5-3.55M13 2.5v2.5h-2.5"
                fill="none"
                stroke="currentColor"
                stroke-width="1.4"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
          </IconButton>
        </div>
        <Toggle bind:checked={estimates} label={t("gallery-toggle")} />
        <Tooltip text={t("source-updated", { ms: 420_000 })}>
          <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
          <span class="hint" tabindex="0">{t("gallery-tooltip")}</span>
        </Tooltip>
      </div>
    </Card>

    <section class="panel-frame">
      <h2>{t("gallery-detail")}</h2>
      <Detail snapshot={detailSnapshot} {detail} />
    </section>

    <Card title={t("gallery-states")}>
      <div class="stack">
        <Skeleton width="60%" />
        <Skeleton height="4px" />
        <Skeleton width="40%" />
        <EmptyState title={t("gallery-empty-title")} body={t("gallery-empty-body")}>
          {#snippet action()}
            <Button>{t("gallery-button")}</Button>
          {/snippet}
        </EmptyState>
      </div>
    </Card>
  </div>
</main>

<style>
  main {
    display: grid;
    gap: var(--space-5);
    padding: var(--space-5);
    color: var(--text-1);
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-4);
  }
  h1 {
    margin: 0;
    font: var(--type-title);
  }
  h2 {
    margin: 0 0 var(--space-3);
    font: var(--type-title);
  }
  .controls {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin-left: auto;
  }
  .segmented {
    display: flex;
    gap: 2px;
  }
  .segmented :global(button[aria-pressed="true"]) {
    border-color: var(--text-2);
  }
  .sessions {
    display: flex;
    flex-direction: column;
    height: 520px;
  }
  .overview {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    container-type: inline-size;
    min-width: 0;
  }
  .sparks {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
  }
  .sparks li {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-2);
  }
  .rings {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
  }
  figure {
    display: grid;
    justify-items: center;
    gap: var(--space-2);
    margin: 0;
  }
  figcaption {
    font: var(--type-caption);
    color: var(--text-2);
  }
  .columns {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
    gap: var(--space-4);
    align-items: start;
  }
  .stack {
    display: grid;
    gap: var(--space-3);
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-2);
  }
  .panel-frame {
    display: grid;
    gap: var(--space-3);
    width: 360px;
    box-sizing: border-box;
    padding: 0 var(--space-4);
  }
  .hint {
    font: var(--type-body);
    color: var(--text-2);
    text-decoration: underline dotted;
  }
</style>
