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
  /** Rich-article blocks (tables, charts, tabs, …). Absent on old API. */
  content_blocks?: ContentBlock[];
  /** Locale the blocks were resolved in (`en` when falling back). */
  content_blocks_locale?: string;
  /** True when blocks fell back to English for the requested locale. */
  content_blocks_fallback?: boolean;
  /** Post-level narration ("listen to this article"). Absent on old API. */
  audio?: NewsPostAudio | null;
}

/** Mirrors the backend's additive `audio` field on `GET /news/posts/{slug}`. */
export interface NewsPostAudio {
  url: string;
  title: string | null;
  duration_seconds: number | null;
}

/* ---------- Rich-article content blocks (mirrors backend blocks.rs) ---------- */

export type ContentBlockType =
  | "rich_text"
  | "heading"
  | "table"
  | "chart"
  | "tabs"
  | "quote"
  | "comparison"
  | "image"
  | "video"
  | "embed"
  | "cta"
  | "divider";

export interface ContentBlock {
  idx: number;
  block_type: string;
  data: Record<string, unknown>;
}

export interface ChartPoint {
  x: number | null;
  y: number;
  label?: string | null;
  x_label?: string | null;
}

export interface ChartSeries {
  name: string;
  color?: string | null;
  points: ChartPoint[];
}

export interface ChartBlockData {
  chart_type: "scatter" | "bar" | "line";
  title: string;
  x_label?: string | null;
  y_label?: string | null;
  x_log: boolean;
  y_log: boolean;
  series: ChartSeries[];
}

export interface TableBlockData {
  caption?: string | null;
  headers: string[];
  rows: string[][];
  footnotes: string[];
}

export interface TabsBlockData {
  tabs: { id: string; title: string; content_html: string }[];
}

export interface PostBlocksResponse {
  post_id: string;
  locale: string;
  locale_fallback: boolean;
  blocks: ContentBlock[];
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
