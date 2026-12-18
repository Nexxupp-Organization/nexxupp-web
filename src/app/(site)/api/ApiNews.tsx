"use client";

import { useEffect, useState } from "react";
import NewsSection from "@/components/NewsSection/NewsSection";
import { getNewsPostsByTag } from "@/features/news/api";
import { useLocale } from "@/features/i18n/useLocale";
import type { NewsPostSummary } from "@/features/news/types";

/** Only these tags feed this section — both must be represented. */
const TAG_SLUGS = ["docs", "api"] as const;
const LIST_SIZE = 3;

function publishedTime(post: NewsPostSummary): number {
  const raw = post.published_at ?? post.created_at;
  const time = new Date(raw).getTime();
  return Number.isNaN(time) ? 0 : time;
}

/**
 * Merge both tag feeds into one newest-first list of three, seeding the
 * newest story from each tag first so docs and api are always both present
 * when they both have posts.
 */
function mixPosts(posts: NewsPostSummary[]): NewsPostSummary[] {
  const unique = new Map<string, NewsPostSummary>();
  for (const post of posts) {
    if (!unique.has(post.id)) unique.set(post.id, post);
  }
  const sorted = [...unique.values()].sort(
    (a, b) => publishedTime(b) - publishedTime(a)
  );

  const picked: NewsPostSummary[] = [];
  for (const slug of TAG_SLUGS) {
    const newest = sorted.find((post) => post.tag?.slug === slug);
    if (newest) picked.push(newest);
  }
  for (const post of sorted) {
    if (picked.length >= LIST_SIZE) break;
    if (!picked.includes(post)) picked.push(post);
  }

  return picked
    .sort((a, b) => publishedTime(b) - publishedTime(a))
    .slice(0, LIST_SIZE);
}

export default function ApiNews() {
  const { locale } = useLocale();
  const [result, setResult] = useState<{
    locale: string;
    posts: NewsPostSummary[];
  } | null>(null);

  useEffect(() => {
    let cancelled = false;
    Promise.all(
      TAG_SLUGS.map((slug) =>
        getNewsPostsByTag(slug, { per_page: LIST_SIZE, locale }).catch(
          () => null
        )
      )
    ).then((feeds) => {
      if (cancelled) return;
      setResult({
        locale,
        posts: mixPosts(feeds.flatMap((feed) => feed?.posts ?? [])),
      });
    });
    return () => {
      cancelled = true;
    };
  }, [locale]);

  // Same rule as the home page sections: never render an empty block — keep
  // the static skeletons up when the feed is missing or empty.
  const posts = result && result.locale === locale ? result.posts : null;
  const visiblePosts = posts && posts.length > 0 ? posts : null;

  return (
    <NewsSection
      title="Docs & API"
      viewAllHref="/news"
      posts={visiblePosts}
      skeletonPulse={false}
      flushTop
    />
  );
}
