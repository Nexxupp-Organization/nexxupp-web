"use client";

import { useEffect, useState } from "react";
import { getNewsPostsByTag } from "@/features/news/api";
import { useLocale } from "@/features/i18n/useLocale";
import type { NewsPostSummary } from "@/features/news/types";
import NewsSection from "@/components/NewsSection/NewsSection";

interface TaggedNewsProps {
  /** Tag slug to show, e.g. "products". */
  tag: string;
  /** Section heading, e.g. "Startups". */
  title: string;
  /** Japanese section heading, used when the active locale is `ja`. */
  titleJa?: string;
  /** Simplified Chinese section heading, used when the active locale is `zh-CN`. */
  titleZh?: string;
  /** Korean section heading, used when the active locale is `ko`. */
  titleKo?: string;
  /** Hindi section heading, used when the active locale is `hi`. */
  titleHi?: string;
  /** Brazilian Portuguese section heading, used when the active locale is `pt-BR`. */
  titlePt?: string;
  /** German section heading, used when the active locale is `de`. */
  titleDe?: string;
  /** French section heading, used when the active locale is `fr`. */
  titleFr?: string;
  /** Spanish section heading, used when the active locale is `es`. */
  titleEs?: string;
  /** Maximum number of cards to load. Defaults to 3. */
  perPage?: number;
  /** Drop the top padding when the section follows another one. */
  flushTop?: boolean;
  /** "View all" destination. Defaults to the full news list. */
  viewAllHref?: string;
}

/** Home section that shows the newest posts for one tag. */
export default function TaggedNews({
  tag,
  title,
  titleJa,
  titleZh,
  titleKo,
  titleHi,
  titlePt,
  titleDe,
  titleFr,
  titleEs,
  perPage = 3,
  flushTop = false,
  viewAllHref = "/news",
}: TaggedNewsProps) {
  const { locale } = useLocale();
  const [result, setResult] = useState<{
    locale: string;
    posts: NewsPostSummary[];
  } | null>(null);

  useEffect(() => {
    let cancelled = false;
    getNewsPostsByTag(tag, { per_page: perPage, locale })
      .then((res) => {
        if (!cancelled) setResult({ locale, posts: res.posts });
      })
      .catch(() => {
        if (!cancelled) setResult({ locale, posts: [] });
      });
    return () => {
      cancelled = true;
    };
  }, [tag, perPage, locale]);

  // Never render an empty homepage block: when the tag has no posts (or the
  // request fails), keep showing the loading skeletons.
  const posts = result && result.locale === locale ? result.posts : null;
  const visiblePosts = posts && posts.length > 0 ? posts : null;

  return (
    <NewsSection
      title={
        locale === "ja" && titleJa
          ? titleJa
          : locale === "zh-CN" && titleZh
            ? titleZh
            : locale === "ko" && titleKo
              ? titleKo
              : locale === "hi" && titleHi
                ? titleHi
                : locale === "pt-BR" && titlePt
                  ? titlePt
                  : locale === "de" && titleDe
                    ? titleDe
                    : locale === "fr" && titleFr
                      ? titleFr
                      : locale === "es" && titleEs
                        ? titleEs
                        : title
      }
      viewAllHref={viewAllHref}
      posts={visiblePosts}
      skeletonPulse={false}
      flushTop={flushTop}
    />
  );
}
