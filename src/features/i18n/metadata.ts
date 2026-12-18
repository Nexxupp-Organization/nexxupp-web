import type { Metadata } from "next";
import { getServerLocale } from "./server";

/** Return the Japanese metadata on `/ja` routes, English otherwise. */
export async function localizedMetadata(
  en: Metadata,
  ja: Metadata
): Promise<Metadata> {
  const locale = await getServerLocale();
  return locale === "ja" ? ja : en;
}
