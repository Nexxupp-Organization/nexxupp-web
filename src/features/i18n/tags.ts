import type { NewsTag } from "@/features/news/types";

type TagLike = Pick<NewsTag, "name" | "slug">;

/**
 * Consumer-facing labels for the known news tag slugs. The tags API does not
 * take a locale, so without this map localized pages would show English tag
 * chips next to translated headings.
 */
const TAG_NAMES: Record<
  string,
  {
    ja: string;
    zh: string;
    ko: string;
    hi: string;
    pt: string;
    de: string;
    fr: string;
    es: string;
  }
> = {
  research: {
    ja: "研究",
    zh: "研究",
    ko: "리서치",
    hi: "रिसर्च",
    pt: "Pesquisa",
    de: "Forschung",
    fr: "Recherche",
    es: "Investigación",
  },
  build: {
    ja: "構築",
    zh: "构建",
    ko: "빌드",
    hi: "बिल्ड",
    pt: "Construção",
    de: "Entwicklung",
    fr: "Développement",
    es: "Desarrollo",
  },
  product: {
    ja: "製品アップデート",
    zh: "产品更新",
    ko: "제품 업데이트",
    hi: "उत्पाद अपडेट",
    pt: "Atualizações do produto",
    de: "Produkt-Updates",
    fr: "Mises à jour produit",
    es: "Actualizaciones del producto",
  },
  startups: {
    ja: "スタートアップ",
    zh: "初创企业",
    ko: "스타트업",
    hi: "स्टार्टअप्स",
    pt: "Startups",
    de: "Startups",
    fr: "Startups",
    es: "Startups",
  },
  announcement: {
    ja: "お知らせ",
    zh: "公告",
    ko: "공지사항",
    hi: "घोषणाएँ",
    pt: "Anúncios",
    de: "Ankündigungen",
    fr: "Annonces",
    es: "Anuncios",
  },
  docs: {
    ja: "ドキュメント",
    zh: "文档",
    ko: "문서",
    hi: "दस्तावेज़ीकरण",
    pt: "Documentação",
    de: "Dokumentation",
    fr: "Documentation",
    es: "Documentación",
  },
  api: { ja: "API", zh: "API", ko: "API", hi: "API", pt: "API", de: "API", fr: "API", es: "API" },
};

/** Return the tag label for the active locale, falling back to the API name. */
export function localizedNewsTag(tag: TagLike, locale: string): string {
  const names = TAG_NAMES[tag.slug];
  if (!names) return tag.name;
  if (locale === "ja") return names.ja;
  if (locale === "zh-CN") return names.zh;
  if (locale === "ko") return names.ko;
  if (locale === "hi") return names.hi;
  if (locale === "pt-BR") return names.pt;
  if (locale === "de") return names.de;
  if (locale === "fr") return names.fr;
  if (locale === "es") return names.es;
  return tag.name;
}
