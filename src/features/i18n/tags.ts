import type { NewsTag } from "@/features/news/types";

type TagLike = Pick<NewsTag, "name" | "slug">;

/**
 * Consumer-facing labels for the known news tag slugs. The tags API does not
 * take a locale, so without this map localized pages would show English tag
 * chips next to translated headings.
 */
const TAG_NAMES: Record<string, { ja: string; zh: string; ko: string }> = {
  research: { ja: "研究", zh: "研究", ko: "리서치" },
  build: { ja: "構築", zh: "构建", ko: "빌드" },
  product: { ja: "製品アップデート", zh: "产品更新", ko: "제품 업데이트" },
  startups: { ja: "スタートアップ", zh: "初创企业", ko: "스타트업" },
  announcement: { ja: "お知らせ", zh: "公告", ko: "공지사항" },
  docs: { ja: "ドキュメント", zh: "文档", ko: "문서" },
  api: { ja: "API", zh: "API", ko: "API" },
};

/** Return the tag label for the active locale, falling back to the API name. */
export function localizedNewsTag(tag: TagLike, locale: string): string {
  const names = TAG_NAMES[tag.slug];
  if (!names) return tag.name;
  if (locale === "ja") return names.ja;
  if (locale === "zh-CN") return names.zh;
  if (locale === "ko") return names.ko;
  return tag.name;
}
