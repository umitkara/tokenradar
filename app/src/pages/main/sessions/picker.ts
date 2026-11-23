// The sessions list's project picker (Step 18h, ADR-078): which choices a typed text keeps.
// Narrowing a short list of names for a control is presentation, not a computation of numbers.

import type { ProjectChoice } from "../../../lib/ipc/bindings";

/**
 * The choices whose name or path contains every word of `text`, in their order (most recently
 * active first). Case is ignored with the UI's locale rules (`İ`/`i`); both slashes match.
 */
export function matchProjects(
  choices: readonly ProjectChoice[],
  text: string,
  locale: string,
): ProjectChoice[] {
  const fold = (s: string) => s.toLocaleLowerCase(locale).replaceAll("\\", "/");
  const words = fold(text).split(/\s+/).filter(Boolean);
  if (words.length === 0) return [...choices];
  return choices.filter((c) => {
    const hay = `${fold(c.name)}\n${fold(c.path)}`;
    return words.every((w) => hay.includes(w));
  });
}
