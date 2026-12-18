"use client";

import { useEffect } from "react";
import { isRtlLocale } from "./locales";
import { useLocale } from "./useLocale";

/** Keeps `<html lang dir>` in sync with the saved locale. */
export default function LocaleSync() {
  const { locale } = useLocale();

  useEffect(() => {
    const root = document.documentElement;
    root.lang = locale;
    root.dir = isRtlLocale(locale) ? "rtl" : "ltr";
  }, [locale]);

  return null;
}
