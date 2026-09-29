/**
 * News feature types — mirrors the backend `news` DTOs 1:1
 * (snake_case keys and string datetimes, exactly as the API returns them).
 */

export interface NewsTag {
  id: string;
  name: string;
  slug: string;
}

export interface NewsPostSummary {
  id: string;
  title: string;
  slug: string;
  excerpt: string | null;
  cover_image: string | null;
  og_image: string | null;
  /** The single tag (none = untagged). Author is never sent. */
  tag: NewsTag | null;
  read_time_minutes: number;
  status: string;
  canonical_url: string | null;
  meta_robots: string | null;
  published_at: string | null;
  created_at: string;
  locale: string;
  locale_fallback: boolean;
  locales_available?: string[];
}

export interface NewsPost extends NewsPostSummary {
  content: string;
  seo_title: string | null;
  seo_description: string | null;
  /** Computed JSON-LD structured data (Article / NewsArticle). */
  structured_data: Record<string, unknown> | null;
}

export interface PaginatedNewsPosts {
  posts: NewsPostSummary[];
  total: number;
  page: number;
  per_page: number;
  total_pages: number;
}

/** One home grid cell (slot 1 = large feature; 2–6 = side stack). */
export interface HomeNewsSlot {
  /** 1..=6 */
  slot: number;
  post: NewsPostSummary | null;
  /** True when explicitly assigned by an admin (not auto-filled). */
  pinned: boolean;
}

export interface HomeNewsShelf {
  slots: HomeNewsSlot[];
  /** How many published posts currently have a cover image. */
  total_with_cover: number;
}

export interface NewsListParams {
  page?: number;
  per_page?: number;
  locale?: string;
}

export interface NewsSearchParams extends NewsListParams {
  q: string;
}
