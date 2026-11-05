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
}

/** Home section that shows the newest posts for one tag. */
export default function TaggedNews({
  tag,
  title,
  perPage = 3,
  flushTop = false,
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

  // No posts for this tag yet — keep the homepage free of an empty block.
  if (posts !== null && posts.length === 0) return null;

  return (
    <NewsSection
      title={title}
      viewAllHref="/news"
      posts={posts}
      flushTop={flushTop}
    />
  );
}
