import { render } from "svelte/server";
import { beforeEach, describe, expect, it } from "vitest";
import { initI18n } from "../../../lib/i18n/i18n.svelte";
import { galleryCatalog } from "../../gallery/catalog";
import { thresholdsDemo } from "../../gallery/weekly";
import ThresholdCard from "./ThresholdCard.svelte";

beforeEach(() => initI18n(galleryCatalog, "tr"));

describe("ThresholdCard", () => {
  it("draws a lane per crossed threshold, lowest first, and one empty lane for none", () => {
    const body = render(ThresholdCard, {
      props: { data: thresholdsDemo(Date.UTC(2026, 11, 6)) },
    }).body;
    // The demo's weeks, newest first, crossed 2, 0, 3, 1, 3 and 2 thresholds.
    const lanes = [...body.matchAll(/--lanes: (\d+)/g)].map((m) => Number(m[1]));
    expect(lanes).toEqual([2, 1, 3, 1, 3, 2]);
    // Each track runs up to the words cell after it; Svelte adds a scoping class to every class.
    const tracks = body
      .split(/class="track[ "]/)
      .slice(1)
      .map((s) => s.split(/class="words[ "]/)[0] ?? "");
    const marks = (track: string) => [...track.matchAll(/class="mark t(\d+)/g)].map((m) => m[1]);
    expect(tracks.map((track) => track.match(/class="lane[ "]/g)?.length)).toEqual(lanes);
    expect(marks(tracks[1] ?? "")).toEqual([]);
    expect(marks(tracks[2] ?? "")).toEqual(["75", "90", "100"]);
  });
});
