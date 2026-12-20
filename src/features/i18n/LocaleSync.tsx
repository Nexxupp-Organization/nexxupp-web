"use client";

import { useEffect } from "react";
import { useLocale } from "./useLocale";

/** Keeps `<html lang>` in sync with the saved locale. */
export default function LocaleSync() {
  const { locale } = useLocale();

  useEffect(() => {
    const root = document.documentElement;
    root.lang = locale;
  }, [locale]);

  return null;
}
