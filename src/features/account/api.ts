import { authedFetch } from "@/features/auth/api";
import type { UserSettings } from "@/features/auth/types";
import type {
  CheckoutRequest,
  CheckoutResponse,
  CortexKeyResponse,
  UpdateSettingsRequest,
  UsageResponse,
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
