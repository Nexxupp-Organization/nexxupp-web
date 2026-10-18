import { apiFetch } from "@/lib/api-client";
import type {
  HomeNewsShelf,
  NewsListParams,
  NewsPost,
  NewsSearchParams,
  NewsTag,
  PaginatedNewsPosts,
  PostBlocksResponse,
} from "./types";

interface QueryParams {
  page?: number;
  per_page?: number;
  locale?: string;
  q?: string;
}

function toQuery(params: QueryParams): string {
  const search = new URLSearchParams();
  if (params.page !== undefined) search.set("page", String(params.page));
  if (params.per_page !== undefined)
    search.set("per_page", String(params.per_page));
  if (params.locale !== undefined) search.set("locale", params.locale);
  if (params.q !== undefined) search.set("q", params.q);
  const qs = search.toString();
  return qs ? `?${qs}` : "";
}

/** GET /news/posts — paginated published posts. */
export function getNewsPosts(
  params: NewsListParams = {},
  init?: RequestInit
): Promise<PaginatedNewsPosts> {
  return apiFetch<PaginatedNewsPosts>(`/news/posts${toQuery(params)}`, init);
}

/** GET /news/posts/{slug} — single published post with content + SEO. */
export function getNewsPostBySlug(
  slug: string,
  params: Pick<NewsListParams, "locale"> = {},
  init?: RequestInit
): Promise<NewsPost> {
  return apiFetch<NewsPost>(
    `/news/posts/${encodeURIComponent(slug)}${toQuery(params)}`,
    init
  );
}

/** GET /news/posts/{slug}/blocks — structured blocks with locale fallback. */
export function getNewsPostBlocks(
  slug: string,
  params: Pick<NewsListParams, "locale"> = {},
  init?: RequestInit
): Promise<PostBlocksResponse> {
  return apiFetch<PostBlocksResponse>(
    `/news/posts/${encodeURIComponent(slug)}/blocks${toQuery(params)}`,
    init
  );
}

/** GET /news/home — 6-slot home shelf (pins + auto-fill). */
export function getHomeNews(
  params: Pick<NewsListParams, "locale"> = {},
  init?: RequestInit
): Promise<HomeNewsShelf> {
  return apiFetch<HomeNewsShelf>(`/news/home${toQuery(params)}`, init);
}

/** GET /news/tags — all tags. */
export function getNewsTags(init?: RequestInit): Promise<NewsTag[]> {
  return apiFetch<NewsTag[]>("/news/tags", init);
}

/** GET /news/tags/{tag}/posts — paginated posts for one tag. */
export function getNewsPostsByTag(
  tag: string,
  params: NewsListParams = {},
  init?: RequestInit
): Promise<PaginatedNewsPosts> {
  return apiFetch<PaginatedNewsPosts>(
    `/news/tags/${encodeURIComponent(tag)}/posts${toQuery(params)}`,
    init
  );
}

/** GET /news/search — full-text search (backend requires non-empty `q`). */
export function searchNewsPosts(
  params: NewsSearchParams,
  init?: RequestInit
): Promise<PaginatedNewsPosts> {
  const { q, ...rest } = params;
  return apiFetch<PaginatedNewsPosts>(
    `/news/search${toQuery({ q, ...rest })}`,
    init
  );
}
