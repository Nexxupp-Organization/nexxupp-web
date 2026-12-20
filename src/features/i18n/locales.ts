/**
 * Locales supported by the Nexxupp backend
 * (`nexxupp_kernel::locale::SUPPORTED_LOCALES`).
 */
export const LOCALES = [
  { code: "en", label: "English" },
  { code: "es", label: "Español" },
  { code: "fr", label: "Français" },
  { code: "de", label: "Deutsch" },
  { code: "pt-BR", label: "Português (Brasil)" },
  { code: "hi", label: "हिन्दी" },
  { code: "ja", label: "日本語" },
  { code: "ar", label: "العربية" },
  { code: "zh-CN", label: "简体中文" },
  { code: "ko", label: "한국어" },
] as const;

export type LocaleCode = (typeof LOCALES)[number]["code"];

export const DEFAULT_LOCALE: LocaleCode = "en";
export const LOCALE_COOKIE = "nexxupp_locale";
/** Request header set by the proxy so server components know the URL locale. */
export const LOCALE_HEADER = "x-nexxupp-locale";

export function normalizeLocale(value: string | null | undefined): LocaleCode {
  const match = LOCALES.find((locale) => locale.code === value);
  return match ? match.code : DEFAULT_LOCALE;
}

/** Locales with translated site chrome and page copy. */
export const TRANSLATED_LOCALES = ["en", "ja", "zh-CN", "ko"] as const;

export function hasTranslatedUi(locale: LocaleCode): boolean {
  return (TRANSLATED_LOCALES as readonly string[]).includes(locale);
}

export function isRtlLocale(locale: LocaleCode): boolean {
  return locale === "ar";
}

/**
 * Only apply RTL when the active locale also has translated UI. Pending
 * locales (like `ar`) fall back to English, and rendering English right-to-left
 * makes the page look inverted.
 */
export function usesRtlDirection(locale: LocaleCode): boolean {
  return hasTranslatedUi(locale) && isRtlLocale(locale);
}
