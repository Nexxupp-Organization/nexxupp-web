"use client";

import { useEffect, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import { getNewsTags } from "@/features/news/api";
import type { NewsTag } from "@/features/news/types";
import { localizePath } from "@/features/i18n/paths";
import { localizedNewsTag } from "@/features/i18n/tags";
import { useLocale } from "@/features/i18n/useLocale";
import { useNewsPage } from "@/features/news/NewsPageContext";
import ModeSelector from "@/components/ModeSelector/ModeSelector";
import styles from "./NewsFilter.module.css";

/**
 * Tag filter for the news index. Uses the same segmented pill as the Cortex
 * product switcher so filtering reads consistently across the site.
 */
export default function NewsFilter() {
  const [tags, setTags] = useState<NewsTag[] | null>(null);
  const { selected, select } = useNewsPage();
  const { locale } = useLocale();
  const appliedInitial = useRef(false);
  const router = useRouter();

  useEffect(() => {
    let cancelled = false;
    getNewsTags()
      .then((res) => {
        if (!cancelled) setTags(res);
      })
      .catch(() => {
        // Keep the pill skeleton visible on failure, like the other loaders.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (appliedInitial.current || !tags) return;
    appliedInitial.current = true;
    // Deep link: /news?tag=<slug> preselects that tag once tags load.
    const slug = new URLSearchParams(window.location.search).get("tag");
    if (!slug) return;
    const match = tags.find((tag) => tag.slug === slug);
    if (match) select(match);
  }, [tags, select]);

  function pick(index: number) {
    if (!tags) return;
    const tag = index === 0 ? null : tags[index - 1];
    select(tag);
    // Keep the URL shareable: /news?tag=<slug>, or /news for "All".
    router.replace(
      localizePath(
        locale,
        tag ? `/news?tag=${encodeURIComponent(tag.slug)}` : "/news"
      ),
      { scroll: false }
    );
  }

  const modes = tags
    ? [
        locale === "ja"
          ? "すべて"
          : locale === "zh-CN"
            ? "全部"
            : locale === "ko"
              ? "전체"
              : locale === "hi"
                ? "सभी"
                : locale === "pt-BR"
                  ? "Todas"
                  : locale === "de"
                    ? "Alle"
                    : locale === "fr"
                      ? "Toutes"
                      : locale === "es"
                        ? "Todas"
                        : "All",
        ...tags.map((tag) => localizedNewsTag(tag, locale)),
      ]
    : [];
  const selectedIndex =
    selected && tags ? tags.findIndex((tag) => tag.id === selected.id) : -1;
  const value = selectedIndex >= 0 ? selectedIndex + 1 : 0;

  return (
    <div className={styles.wrap}>
      {tags === null ? (
        <div className={styles.skeleton} aria-hidden="true" />
      ) : tags.length === 0 ? (
        <div className={styles.noResults}>
          {locale === "ja"
            ? "タグはまだありません。"
            : locale === "zh-CN"
              ? "还没有标签。"
              : locale === "ko"
                ? "아직 태그가 없습니다."
                : locale === "hi"
                  ? "अभी कोई टैग नहीं।"
                  : locale === "pt-BR"
                    ? "Ainda não há tags."
                    : locale === "de"
                      ? "Noch keine Tags."
                      : locale === "fr"
                        ? "Aucun tag pour le moment."
                        : locale === "es"
                          ? "Todavía no hay etiquetas."
                          : "No tags yet."}
        </div>
      ) : (
        <div className={styles.scroller}>
          <ModeSelector
            modes={modes}
            value={value}
            onChange={pick}
            label={
              locale === "ja"
                ? "タグで絞り込む"
                : locale === "zh-CN"
                  ? "按标签筛选"
                  : locale === "ko"
                    ? "태그로 필터링"
                    : locale === "hi"
                      ? "टैग से फ़िल्टर करें"
                      : locale === "pt-BR"
                        ? "Filtrar por tag"
                        : locale === "de"
                          ? "Nach Tag filtern"
                          : locale === "fr"
                            ? "Filtrer par tag"
                            : locale === "es"
                              ? "Filtrar por etiqueta"
                              : "Filter by tag"
            }
            layoutId="news-filter-disc"
          />
        </div>
      )}
    </div>
  );
}
