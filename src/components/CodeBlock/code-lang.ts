const LANG_ALIAS: Record<string, string> = {
  ts: "typescript",
  tsx: "typescript",
  js: "typescript",
  javascript: "typescript",
  sh: "bash",
  shell: "bash",
  yml: "bash",
};

/** Languages with real Prism grammars — highlighted + line numbers. */
export const HIGHLIGHT_LANGS = new Set([
  "typescript",
  "python",
  "go",
  "rust",
  "bash",
]);

/** ASCII diagrams / plain output — no highlighting, no gutter. */
export const PLAIN_LANGS = new Set(["text", "plaintext", "txt", "ascii"]);

export function normalizeLang(raw: string | null): string | null {
  if (!raw) return null;
  return LANG_ALIAS[raw] ?? raw;
}

export function isHighlightLang(lang: string): boolean {
  return HIGHLIGHT_LANGS.has(lang);
}
