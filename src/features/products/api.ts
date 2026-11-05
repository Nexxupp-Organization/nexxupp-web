import { apiFetch } from "@/lib/api-client";
import type {
  PublicProductDetail,
  PublicProductsListResponse,
} from "./types";

/** GET /products — live public product catalog. */
export function getProducts(
  init?: RequestInit
): Promise<PublicProductsListResponse> {
  return apiFetch<PublicProductsListResponse>("/products", init);
}

/** GET /products/{slug} — one public product with features and media. */
export function getProductBySlug(
  slug: string,
  init?: RequestInit
): Promise<PublicProductDetail> {
  return apiFetch<PublicProductDetail>(
    `/products/${encodeURIComponent(slug)}`,
    init
  );
}
