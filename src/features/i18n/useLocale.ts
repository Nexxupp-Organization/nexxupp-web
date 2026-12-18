"use client";

import { usePathname } from "next/navigation";
import {
  LOCALE_COOKIE,
  normalizeLocale,
  type LocaleCode,
} from "./locales";
import { localeFromPathname } from "./paths";

const STORAGE_KEY = "nexxupp.locale";
const CHANGE_EVENT = "nexxupp-locale-change";

/** Save the language preference for future visits. */
export function setLocale(locale: LocaleCode): void {
  const normalized = normalizeLocale(locale);
  document.cookie = `${LOCALE_COOKIE}=${encodeURIComponent(normalized)}; path=/; max-age=31536000; SameSite=Lax`;
  try {
    window.localStorage.setItem(STORAGE_KEY, normalized);
  } catch {
    // Cookie already persists the choice.
  }
  window.dispatchEvent(new Event(CHANGE_EVENT));
}

export function useLocale(): {
  locale: LocaleCode;
  setLocale: (locale: LocaleCode) => void;
} {
  const pathname = usePathname();
  const locale = localeFromPathname(pathname);
  return { locale, setLocale };
}
