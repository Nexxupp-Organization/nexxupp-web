"use client";

import {
  createContext,
  useContext,
  useEffect,
  useMemo,
  useState,
} from "react";
import type { ReactNode } from "react";
import { getHomeNews, getNewsPosts, getNewsPostsByTag } from "./api";
import type { NewsPostSummary, NewsTag } from "./types";

/** Cards per grid page — three full rows. */
export const PAGE_SIZE = 9;
/** One extra so the hero story can be dropped without leaving a gap. */
const FETCH_LIMIT = PAGE_SIZE + 1;

interface NewsPageValue {
  /** Active tag, or null for "All". */
  selected: NewsTag | null;
  select: (tag: NewsTag | null) => void;
  /** Story in the big hero panel for the current filter. */
  heroPost: NewsPostSummary | null;
  /** Grid stories for the current filter (hero story excluded). */
  stories: NewsPostSummary[] | null;
  /** True while the feed for the current filter is still loading. */
  loading: boolean;
}

const NewsPageContext = createContext<NewsPageValue | null>(null);

/**
 * Owns the news page feed: the selected tag, the hero feature story and the
 * grids' stories. Both the hero panel and the card grid read from here, so
 * the big story is always part of the current filter and never repeats in
 * the grid.
 */
export function NewsPageProvider({ children }: { children: ReactNode }) {
  const [selected, setSelected] = useState<NewsTag | null>(null);
  // Admin-pinned slot-1 story, used for the unfiltered view.
  const [feature, setFeature] = useState<NewsPostSummary | null>(null);
  const [featureLoaded, setFeatureLoaded] = useState(false);
  // Feed tagged with the filter it belongs to, so a stale page can never
  // flash under a new chip.
  const [feed, setFeed] = useState<{
    tagId: string | null;
    posts: NewsPostSummary[];
  } | null>(null);

  const tagId = selected?.id ?? null;

  useEffect(() => {
    let cancelled = false;
    getHomeNews()
      .then((shelf) => {
        if (cancelled) return;
        setFeature(shelf.slots.find((s) => s.slot === 1)?.post ?? null);
        setFeatureLoaded(true);
      })
      .catch(() => {
        // Keep the loading placeholders, same as the home page does when its
        // shelf request fails.
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    let cancelled = false;
    const request = selected
      ? getNewsPostsByTag(selected.slug, { per_page: FETCH_LIMIT })
      : getNewsPosts({ per_page: FETCH_LIMIT });
    request
      .then((res) => {
        if (!cancelled) setFeed({ tagId, posts: res.posts });
      })
      .catch(() => {
        // Keep the feed unresolved so the skeletons stay visible, matching
        // the home page sections on request failure.
      });
    return () => {
      cancelled = true;
    };
  }, [selected, tagId]);

  const posts = feed && feed.tagId === tagId ? feed.posts : null;
  const loading = posts === null || (!selected && !featureLoaded);

  // Filtered: the newest story for the tag becomes the hero. Unfiltered: the
  // pinned slot-1 story does.
  const heroPost = loading ? null : selected ? posts[0] ?? null : feature;
  const stories = loading
    ? null
    : selected
      ? posts.slice(1, FETCH_LIMIT)
      : posts.filter((p) => p.id !== feature?.id).slice(0, PAGE_SIZE);

  const value = useMemo(
    () => ({ selected, select: setSelected, heroPost, stories, loading }),
    [selected, heroPost, stories, loading]
  );

  return (
    <NewsPageContext.Provider value={value}>
      {children}
    </NewsPageContext.Provider>
  );
}

export function useNewsPage(): NewsPageValue {
  const value = useContext(NewsPageContext);
  if (!value) {
    throw new Error("useNewsPage must be used inside <NewsPageProvider>");
  }
  return value;
}
