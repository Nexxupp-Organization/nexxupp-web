"use client";

import { useId } from "react";
import LocalizedLink from "@/features/i18n/LocalizedLink";
import { useLocale } from "@/features/i18n/useLocale";
import type { NewsPostSummary } from "@/features/news/types";
import NewsCard, { NewsCardSkeleton } from "@/components/NewsCard/NewsCard";
import styles from "./NewsSection.module.css";

interface NewsSectionProps {
  /** Section heading, e.g. "Product updates". */
  title: string;
  /** Null while loading (renders skeletons). */
  posts: NewsPostSummary[] | null;
  /** Renders a "View all" link when set. */
  viewAllHref?: string;
  /** Skeleton cards to show while loading. Defaults to 3. */
  skeletonCount?: number;
  /** Pulse the skeletons while loading. Defaults to true. */
  skeletonPulse?: boolean;
  /** Drop the top padding when the section follows another one. */
  flushTop?: boolean;
}

/** Title + 3-column grid of news cards. */
export default function NewsSection({
  title,
  posts,
  viewAllHref,
  skeletonCount = 3,
  skeletonPulse = true,
  flushTop = false,
}: NewsSectionProps) {
  const { locale } = useLocale();
  const headingId = useId();
  return (
    <section
      className={`${styles.section} ${flushTop ? styles.flushTop : ""}`}
      aria-labelledby={headingId}
    >
      <header className={styles.head}>
        <h2 id={headingId} className={styles.heading}>
          {title}
        </h2>
        {viewAllHref && (
          <LocalizedLink href={viewAllHref} className={styles.viewAll}>
            {locale === "ja"
              ? "すべて見る"
              : locale === "zh-CN"
                ? "查看全部"
                : locale === "ko"
                  ? "전체 보기"
                  : locale === "hi"
                    ? "सभी देखें"
                    : locale === "pt-BR"
                      ? "Ver todas"
                      : locale === "de"
                        ? "Alle ansehen"
                        : locale === "fr"
                          ? "Tout voir"
                          : locale === "es"
                            ? "Ver todo"
                            : "View all"}
          </LocalizedLink>
        )}
      </header>
      <div className={styles.grid}>
        {posts === null
          ? Array.from({ length: skeletonCount }).map((_, i) => (
              <NewsCardSkeleton key={i} pulse={skeletonPulse} />
            ))
          : posts.map((post) => <NewsCard key={post.id} post={post} />)}
      </div>
    </section>
  );
}
