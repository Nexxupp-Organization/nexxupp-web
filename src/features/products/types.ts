/**
 * Public product catalog types — mirrors the backend `catalog` DTOs 1:1
 * (snake_case keys and string datetimes, exactly as the API returns them).
 */

export type ProductMediaKind = "image" | "video";

export interface ProductMedia {
  id: string;
  product_id: string;
  kind: ProductMediaKind;
  url: string;
  provider: string;
  alt_text: string | null;
  caption: string | null;
  sort_order: number;
  created_at: string;
}

export interface PublicProductSummary {
  slug: string;
  name: string;
  tag: string | null;
  tagline: string | null;
  description: string | null;
  hero_image: string | null;
  card_image: string | null;
  is_live: boolean;
  sort_order: number;
  locale: string;
  locale_fallback: boolean;
}

export interface PublicProductDetail {
  slug: string;
  name: string;
  tag: string | null;
  tagline: string | null;
  description: string | null;
  long_description: string | null;
  features: string[];
  hero_image: string | null;
  card_image: string | null;
  app_url: string | null;
  docs_url: string | null;
  seo_title: string | null;
  seo_description: string | null;
  og_image: string | null;
  is_live: boolean;
  published_at: string | null;
  media: ProductMedia[];
  locale: string;
  locale_fallback: boolean;
}

export interface PublicProductsListResponse {
  products: PublicProductSummary[];
  total: number;
  live_count: number;
}
