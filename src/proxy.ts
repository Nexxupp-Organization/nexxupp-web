import { NextResponse, type NextRequest } from "next/server";
import {
  DEFAULT_LOCALE,
  LOCALE_HEADER,
} from "./features/i18n/locales";
import { matchLocaleSegment } from "./features/i18n/paths";

/**
 * Locale routing:
 * - Default locale (English) is served without a prefix: `/news`.
 * - Other locales are prefixed: `/ja/news`, `/es/news`.
 *
 * Prefixed requests are rewritten to the unprefixed route while setting the
 * locale header so server components can read the active language.
 */
export function proxy(request: NextRequest) {
  const { pathname } = request.nextUrl;
  const segments = pathname.split("/");
  const first = segments[1] ?? "";
  const matched = matchLocaleSegment(first);

  if (matched) {
    const restPath = `/${segments.slice(2).join("/")}`;
    if (matched === DEFAULT_LOCALE) {
      const url = request.nextUrl.clone();
      url.pathname = restPath === "/" ? "/" : restPath;
      return NextResponse.redirect(url);
    }
    const url = request.nextUrl.clone();
    url.pathname = restPath === "/" ? "/" : restPath;
    const headers = new Headers(request.headers);
    headers.set(LOCALE_HEADER, matched);
    return NextResponse.rewrite(url, { request: { headers } });
  }

  const headers = new Headers(request.headers);
  headers.set(LOCALE_HEADER, DEFAULT_LOCALE);
  return NextResponse.next({ request: { headers } });
}

export const config = {
  matcher: ["/((?!api|_next|.*\\..*).*)"],
};
