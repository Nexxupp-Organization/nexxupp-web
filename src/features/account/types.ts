/**
 * Account feature types — mirrors the backend `/me/*` DTOs 1:1
 * (settings, product catalog + membership, billing wallet, developer keys).
 */

export type ProductUserStatus = "available" | "enabled" | "deleted";

export interface ProductCatalogItem {
  slug: string;
  name: string;
  description: string | null;
  tag?: string | null;
  card_image?: string | null;
  status: ProductUserStatus;
  enabled_at?: string | null;
  deleted_at?: string | null;
}

export interface UserProductsResponse {
  /** True when nothing is enabled yet (show the enable screen). */
  needs_setup: boolean;
  enabled_count: number;
  products: ProductCatalogItem[];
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

export interface UpdateSettingsRequest {
  locale?: string;
  theme?: string;
  timezone?: string;
  week_starts_on?: number;
  date_format?: string;
  time_format?: string;
  email_notifications?: boolean;
}

export interface LedgerEntry {
  id: string;
  user_id: string;
  delta_milli: number;
  reason: string;
  product_slug: string | null;
  ref_id: string | null;
  station_id: string | null;
  created_at: string;
}

export interface SpendByProductRow {
  product_slug: string | null;
  spent_milli: number;
  turns: number;
}

export interface CortexUsage {
  account_partition_registered: boolean;
  balance_milli: number | null;
}

export interface UsageResponse {
  balance_milli: number;
  balance: number;
  tier: string;
  billing_status: string;
  recent: LedgerEntry[];
  spend_by_product: SpendByProductRow[];
  turns_today: number;
  turns_all_time: number;
  stations_owned: number;
  stations_shared: number;
  storage_bytes_used: number;
  storage_quota_bytes: number;
  cortex: CortexUsage | null;
}

export interface CheckoutRequest {
  /** `base`, `topup_*`, `custom` (+ amount_rupees), `storage_50`, `storage_200`. */
  pack: string;
  /** Whole rupees for `pack = "custom"` (₹50–₹100000). */
  amount_rupees?: number;
}

export interface CheckoutResponse {
  session_id: string;
  url: string;
}

export interface CortexKeyResponse {
  api_key: string;
}
