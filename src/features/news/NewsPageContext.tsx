"use client";

import {
  createContext,
  useCallback,
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import type { ReactNode } from "react";
import { useLocale } from "@/features/i18n/useLocale";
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
  /** True while the next page is being appended. */
  loadingMore: boolean;
  /** True when another page of stories is available. */
  hasMore: boolean;
  /** Fetch and append the next page of stories. */
  loadMore: () => void;
}

interface Feed {
  tagId: string | null;
  locale: string;
  posts: NewsPostSummary[];
  page: number;
  hasMore: boolean;
}

const NewsPageContext = createContext<NewsPageValue | null>(null);

/**
 * Owns the news page feed: the selected tag, the hero feature story and the
 * grids' stories. Both the hero panel and the card grid read from here, so
 * the big story is always part of the current filter and never repeats in
 * the grid.
 */
export function NewsPageProvider({ children }: { children: ReactNode }) {
  const { locale } = useLocale();
  const [selected, setSelected] = useState<NewsTag | null>(null);
  // Admin-pinned slot-1 story, used for the unfiltered view, keyed by locale
  // so a language switch never shows the previous language while reloading.
  const [feature, setFeature] = useState<{
    locale: string;
    post: NewsPostSummary | null;
  } | null>(null);
  // Feed tagged with the filter it belongs to, so a stale page can never
  // flash under a new chip.
  const [feed, setFeed] = useState<Feed | null>(null);
  const [loadingMore, setLoadingMore] = useState(false);
  // Invalidates in-flight load-more requests when the filter changes.
  const requestId = useRef(0);

  const tagId = selected?.id ?? null;

  const select = useCallback((tag: NewsTag | null) => {
    requestId.current += 1;
    setLoadingMore(false);
    setSelected(tag);
  }, []);

  useEffect(() => {
    let cancelled = false;
    getHomeNews({ locale })
      .then((shelf) => {
        if (cancelled) return;
        setFeature({
          locale,
          post: shelf.slots.find((s) => s.slot === 1)?.post ?? null,
        });
      })
      .catch(() => {
        // Keep the loading placeholders, same as the home page does when its
        // shelf request fails.
      });
    return () => {
      cancelled = true;
    };
  }, [locale]);

  useEffect(() => {
    let cancelled = false;
    const currentRequest = ++requestId.current;
    const request = selected
      ? getNewsPostsByTag(selected.slug, {
          page: 1,
          per_page: FETCH_LIMIT,
          locale,
        })
      : getNewsPosts({ page: 1, per_page: FETCH_LIMIT, locale });
    request
      .then((res) => {
        if (cancelled || requestId.current !== currentRequest) return;
        setFeed({
          tagId,
          locale,
          posts: res.posts,
          page: 1,
          hasMore: res.page < res.total_pages,
        });
      })
      .catch(() => {
        // Keep the feed unresolved so the skeletons stay visible, matching
        // the home page sections on request failure.
      });
    return () => {
      cancelled = true;
    };
  }, [selected, tagId, locale]);

  const loadMore = useCallback(() => {
    if (
      !feed ||
      feed.tagId !== tagId ||
      feed.locale !== locale ||
      loadingMore ||
      !feed.hasMore
    ) {
      return;
    }
    const currentRequest = requestId.current;
    const nextPage = feed.page + 1;
    setLoadingMore(true);
    const request = selected
      ? getNewsPostsByTag(selected.slug, {
          page: nextPage,
          per_page: FETCH_LIMIT,
          locale,
        })
      : getNewsPosts({ page: nextPage, per_page: FETCH_LIMIT, locale });
    request
      .then((res) => {
        if (requestId.current !== currentRequest) return;
        setFeed((prev) => {
          if (
            !prev ||
            prev.tagId !== tagId ||
            prev.locale !== locale ||
            prev.page !== feed.page
          ) {
            return prev;
          }
          const seen = new Set(prev.posts.map((p) => p.id));
          return {
            tagId,
            locale,
            posts: [
              ...prev.posts,
              ...res.posts.filter((p) => !seen.has(p.id)),
            ],
            page: nextPage,
            hasMore: res.page < res.total_pages,
          };
        });
        setLoadingMore(false);
      })
      .catch(() => {
        if (requestId.current !== currentRequest) return;
        // Leave the button available so the request can be retried.
        setLoadingMore(false);
      });
  }, [feed, loadingMore, selected, tagId, locale]);

  const posts =
    feed && feed.tagId === tagId && feed.locale === locale ? feed.posts : null;
  const featurePost =
    feature && feature.locale === locale ? feature.post : null;
  const loading = posts === null || (!selected && feature === null);

  // Filtered: the newest story for the tag becomes the hero. Unfiltered: the
  // pinned slot-1 story does.
  const heroPost = loading ? null : selected ? posts[0] ?? null : featurePost;
  const stories = loading
    ? null
    : selected
      ? posts.slice(1)
      : posts.filter((p) => p.id !== featurePost?.id);
  const hasMore =
    !loading &&
    feed !== null &&
    feed.tagId === tagId &&
    feed.locale === locale &&
    feed.hasMore;

  const value = useMemo(
    () => ({
      selected,
      select,
      heroPost,
      stories,
      loading,
      loadingMore,
      hasMore,
      loadMore,
    }),
    [
      selected,
      select,
      heroPost,
      stories,
      loading,
      loadingMore,
      hasMore,
      loadMore,
    ]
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
