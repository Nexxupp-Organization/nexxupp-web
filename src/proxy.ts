import { NextResponse, type NextRequest } from "next/server";
import {
  DEFAULT_LOCALE,
  LOCALE_COOKIE,
  LOCALE_HEADER,
  normalizeLocale,
} from "./features/i18n/locales";
import { localizePath, matchLocaleSegment } from "./features/i18n/paths";

const COOKIE_MAX_AGE = 31536000;

function readCookieLocale(value: string | undefined) {
  if (!value) return DEFAULT_LOCALE;
  let decoded = value;
  try {
    decoded = decodeURIComponent(value);
  } catch {
    // Use the raw value if it is not valid percent-encoding.
  }
  return normalizeLocale(decoded);
}

/**
 * Locale routing:
 * - Default locale (English) is served without a prefix: `/news`.
 * - Other locales are prefixed: `/ja/news`, `/es/news`.
 *
 * Prefixed requests are rewritten to the unprefixed route while setting the
 * locale header so server components can read the active language. The
 * selected locale is saved in a cookie, so reopening an unprefixed URL
 * redirects to the saved language.
 */
export function proxy(request: NextRequest) {
  const { pathname } = request.nextUrl;
  const segments = pathname.split("/");
  const first = segments[1] ?? "";
  const matched = matchLocaleSegment(first);

  if (matched) {
    const restPath = `/${segments.slice(2).join("/")}`;
    const url = request.nextUrl.clone();
    url.pathname = restPath === "/" ? "/" : restPath;

    if (matched === DEFAULT_LOCALE) {
      const response = NextResponse.redirect(url);
      response.cookies.set(LOCALE_COOKIE, matched, {
        path: "/",
        maxAge: COOKIE_MAX_AGE,
        sameSite: "lax",
      });
      return response;
    }

    const headers = new Headers(request.headers);
    headers.set(LOCALE_HEADER, matched);
    const response = NextResponse.rewrite(url, { request: { headers } });
    response.cookies.set(LOCALE_COOKIE, matched, {
      path: "/",
      maxAge: COOKIE_MAX_AGE,
      sameSite: "lax",
    });
    return response;
  }

  const isNavigation = request.method === "GET" || request.method === "HEAD";
  const saved = readCookieLocale(request.cookies.get(LOCALE_COOKIE)?.value);
  if (isNavigation && saved !== DEFAULT_LOCALE) {
    const url = request.nextUrl.clone();
    url.pathname = localizePath(saved, pathname);
    return NextResponse.redirect(url);
  }

  const headers = new Headers(request.headers);
  headers.set(LOCALE_HEADER, DEFAULT_LOCALE);
  return NextResponse.next({ request: { headers } });
}

export const config = {
  matcher: ["/((?!api|_next|.*\\..*).*)"],
};
