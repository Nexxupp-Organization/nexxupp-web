import { authedFetch } from "@/features/auth/api";
import type { UserSettings } from "@/features/auth/types";
import { getProductBySlug, getProducts } from "@/features/products/api";
import type {
  PublicProductDetail,
  PublicProductsListResponse,
} from "@/features/products/types";
import type {
  CheckoutRequest,
  CheckoutResponse,
  CortexKeyResponse,
  UpdateSettingsRequest,
  UsageResponse,
  UserProductsResponse,
} from "./types";

function authed<T>(path: string, init?: RequestInit): Promise<T> {
  return authedFetch<T>(path, init);
}

function authedJson<T>(
  path: string,
  method: string,
  body: unknown,
  init?: RequestInit
): Promise<T> {
  return authedFetch<T>(path, {
    method,
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
    ...init,
  });
}

/** GET /products — public product catalog. */
export function listProducts(
  init?: RequestInit
): Promise<PublicProductsListResponse> {
  return getProducts(init);
}

/** GET /products/{slug} — one public product. */
export function getProduct(
  slug: string,
  init?: RequestInit
): Promise<PublicProductDetail> {
  return getProductBySlug(slug, init);
}

/** GET /me/products — catalog annotated with this account's status. */
export function listMyProducts(init?: RequestInit): Promise<UserProductsResponse> {
  return authed<UserProductsResponse>("/me/products", init);
}

/** POST /me/products/{slug}/enable — enable a product for this account. */
export function enableProduct(
  slug: string,
  init?: RequestInit
): Promise<UserProductsResponse> {
  return authed<UserProductsResponse>(
    `/me/products/${encodeURIComponent(slug)}/enable`,
    { method: "POST", ...init }
  );
}

/** POST /me/products/{slug}/delete — remove a product (password-confirmed). */
export function deleteProduct(
  slug: string,
  password_or_code: string,
  init?: RequestInit
): Promise<UserProductsResponse> {
  return authedJson<UserProductsResponse>(
    `/me/products/${encodeURIComponent(slug)}/delete`,
    "POST",
    { password_or_code },
    init
  );
}

/** GET /me/settings — account preferences. */
export function getSettings(init?: RequestInit): Promise<UserSettings> {
  return authed<UserSettings>("/me/settings", init);
}

/** PATCH /me/settings — update account preferences. */
export function updateSettings(
  body: UpdateSettingsRequest,
  init?: RequestInit
): Promise<UserSettings> {
  return authedJson<UserSettings>("/me/settings", "PATCH", body, init);
}

/** GET /me/usage — wallet balance, ledger, spend, storage, Cortex state. */
export function getUsage(init?: RequestInit): Promise<UsageResponse> {
  return authed<UsageResponse>("/me/usage", init);
}

/** POST /me/billing/checkout — start a Stripe checkout session. */
export function createCheckout(
  body: CheckoutRequest,
  init?: RequestInit
): Promise<CheckoutResponse> {
  return authedJson<CheckoutResponse>("/me/billing/checkout", "POST", body, init);
}

/** POST /me/cortex/api-key — mint a Cortex API key for this account. */
export function provisionCortexKey(init?: RequestInit): Promise<CortexKeyResponse> {
  return authed<CortexKeyResponse>("/me/cortex/api-key", {
    method: "POST",
    ...init,
  });
}
