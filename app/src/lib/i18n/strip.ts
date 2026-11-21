// Drops what a `.ftl` file carries for its translators only: comment lines and the blank lines
// between entries. Used by the build (vite.config.ts), so the pages ship messages, not notes.
// A blank line inside a multiline value is part of the value and stays.

export function stripFtl(source: string): string {
  const lines = source.replace(/\r\n/g, "\n").split("\n");
  const out: string[] = [];
  let blanks = 0;
  for (const line of lines) {
    if (line.startsWith("#")) continue;
    if (line.trim() === "") {
      blanks += 1;
      continue;
    }
    // Indented: the value goes on, and the blank lines before it belong to it.
    if (/^\s/.test(line)) for (let i = 0; i < blanks; i++) out.push("");
    blanks = 0;
    out.push(line);
  }
  return `${out.join("\n")}\n`;
}
