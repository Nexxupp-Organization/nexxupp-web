import { cookies, headers } from "next/headers";
import {
  LOCALE_COOKIE,
  LOCALE_HEADER,
  normalizeLocale,
  type LocaleCode,
} from "./locales";

/**
 * Resolve the active locale for the current request.
 * The URL prefix (forwarded by the proxy as a header) wins; the saved cookie
 * is only a fallback for requests that bypass the proxy.
 */
export async function getServerLocale(): Promise<LocaleCode> {
  const requestHeaders = await headers();
  const fromUrl = requestHeaders.get(LOCALE_HEADER);
  if (fromUrl) return normalizeLocale(fromUrl);
  const store = await cookies();
  return normalizeLocale(store.get(LOCALE_COOKIE)?.value);
}
