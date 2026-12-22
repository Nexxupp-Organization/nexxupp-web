import type { Metadata } from "next";
import { getServerLocale } from "./server";

/** Return the metadata matching the active locale, English otherwise. */
export async function localizedMetadata(
  en: Metadata,
  ja: Metadata,
  zh?: Metadata,
  ko?: Metadata,
  hi?: Metadata,
  ptBr?: Metadata,
  de?: Metadata,
  fr?: Metadata,
  es?: Metadata
): Promise<Metadata> {
  const locale = await getServerLocale();
  if (locale === "ja") return ja;
  if (locale === "zh-CN" && zh) return zh;
  if (locale === "ko" && ko) return ko;
  if (locale === "hi" && hi) return hi;
  if (locale === "pt-BR" && ptBr) return ptBr;
  if (locale === "de" && de) return de;
  if (locale === "fr" && fr) return fr;
  if (locale === "es" && es) return es;
  return en;
}
