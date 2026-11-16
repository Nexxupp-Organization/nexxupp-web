"use client";

import { useEffect, useState } from "react";
import { getNewsPostsByTag } from "@/features/news/api";
import type { NewsPostSummary } from "@/features/news/types";
import NewsSection from "@/components/NewsSection/NewsSection";

interface TaggedNewsProps {
  /** Tag slug to show, e.g. "products". */
  tag: string;
  /** Section heading, e.g. "Startups". */
  title: string;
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
  perPage = 3,
  flushTop = false,
  viewAllHref = "/news",
}: TaggedNewsProps) {
  const [posts, setPosts] = useState<NewsPostSummary[] | null>(null);

  useEffect(() => {
    let cancelled = false;
    getNewsPostsByTag(tag, { per_page: perPage })
      .then((res) => {
        if (!cancelled) setPosts(res.posts);
      })
      .catch(() => {
        if (!cancelled) setPosts([]);
      });
    return () => {
      cancelled = true;
    };
  }, [tag, perPage]);

  // Never render an empty homepage block: when the tag has no posts (or the
  // request fails), keep showing the loading skeletons.
  const visiblePosts = posts && posts.length > 0 ? posts : null;

  return (
    <NewsSection
      title={title}
      viewAllHref={viewAllHref}
      posts={visiblePosts}
      skeletonPulse={false}
      flushTop={flushTop}
    />
  );
}
