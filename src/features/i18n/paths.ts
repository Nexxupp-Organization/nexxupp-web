import {
  DEFAULT_LOCALE,
  LOCALES,
  type LocaleCode,
} from "./locales";

/** Match a path segment against the supported locale codes. */
export function matchLocaleSegment(
  segment: string | null | undefined
): LocaleCode | null {
  if (!segment) return null;
  const lower = segment.toLowerCase();
  const match = LOCALES.find((locale) => locale.code.toLowerCase() === lower);
  return match ? match.code : null;
}

/**
 * Split a pathname into its locale and the unprefixed path.
 * Unprefixed paths belong to the default locale.
 */
export function stripLocalePrefix(pathname: string): {
  locale: LocaleCode;
  pathname: string;
  prefixed: boolean;
} {
  const segments = pathname.split("/");
  const matched = matchLocaleSegment(segments[1]);
  if (!matched) {
    return { locale: DEFAULT_LOCALE, pathname, prefixed: false };
  }
  const rest = `/${segments.slice(2).join("/")}`;
  return { locale: matched, pathname: rest, prefixed: true };
}

/** Resolve the locale encoded in a browser pathname. */
export function localeFromPathname(
  pathname: string | null | undefined
): LocaleCode {
  return stripLocalePrefix(pathname ?? "/").locale;
}

/**
 * Prefix an internal href with the locale, keeping query/hash intact.
 * The default locale is served without a prefix.
 */
export function localizePath(locale: LocaleCode, path: string): string {
  if (!path.startsWith("/") || path.startsWith("//")) return path;
  const match = /^([^?#]*)([?#][\s\S]*)?$/.exec(path);
  const rawPathname = match?.[1] || "/";
  const suffix = match?.[2] ?? "";
  const unprefixed = stripLocalePrefix(rawPathname).pathname;
  if (locale === DEFAULT_LOCALE) return unprefixed + suffix;
  return (unprefixed === "/" ? `/${locale}` : `/${locale}${unprefixed}`) + suffix;
}
