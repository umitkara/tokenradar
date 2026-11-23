import { describe, expect, it } from "vitest";
import { matchProjects } from "./picker";
import { resumeCommand } from "./view";

const choices = [
  { id: 1, name: "orbit-api", path: "D:\\Work\\Clients\\Orbit\\orbit-api" },
  { id: 2, name: "İzmir-web", path: "D:/Work/izmir-web" },
  { id: 3, name: "kestrel", path: "D:\\Work\\kestrel" },
];

describe("matchProjects", () => {
  it("keeps every choice, in order, for empty text", () => {
    expect(matchProjects(choices, "  ", "en").map((c) => c.id)).toEqual([1, 2, 3]);
  });

  it("matches the name or the path, every word, either slash", () => {
    expect(matchProjects(choices, "clients", "en").map((c) => c.id)).toEqual([1]);
    expect(matchProjects(choices, "work/kes", "en").map((c) => c.id)).toEqual([3]);
    expect(matchProjects(choices, "work orbit", "en").map((c) => c.id)).toEqual([1]);
    expect(matchProjects(choices, "nothing", "en")).toEqual([]);
  });

  it("folds case with the UI's locale", () => {
    expect(matchProjects(choices, "izmir", "tr").map((c) => c.id)).toEqual([2]);
  });
});

describe("resumeCommand", () => {
  it("holds the id only", () => {
    expect(resumeCommand("0f1e2d3c-aaaa")).toBe("claude --resume 0f1e2d3c-aaaa");
  });
});
