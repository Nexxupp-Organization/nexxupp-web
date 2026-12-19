import type { Metadata } from "next";
import { getServerLocale } from "./server";

/** Return the metadata matching the active locale, English otherwise. */
export async function localizedMetadata(
  en: Metadata,
  ja: Metadata,
  zh?: Metadata,
  ko?: Metadata
): Promise<Metadata> {
  const locale = await getServerLocale();
  if (locale === "ja") return ja;
  if (locale === "zh-CN" && zh) return zh;
  if (locale === "ko" && ko) return ko;
  return en;
}
