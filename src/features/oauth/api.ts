import { API_BASE_URL, apiFetch } from "@/lib/api-client";
import type {
  DeleteResult,
  OAuthAuthorizeParams,
  OAuthClient,
  OAuthConsentListItem,
  OAuthConsentRequest,
  OAuthConsentResponse,
  OAuthIntrospectRequest,
  OAuthIntrospectResponse,
  OAuthLogoutParams,
  OAuthLogoutResponse,
  OAuthRegisterClientRequest,
  OAuthTokenRequest,
  OAuthTokenResponse,
  OAuthUserinfo,
  OpenIdConfiguration,
  RevokeResult,
} from "./types";

interface OAuthQuery {
  response_type?: string;
  client_id?: string;
  redirect_uri?: string;
  scope?: string;
  state?: string;
  code_challenge?: string;
  code_challenge_method?: string;
  id_token_hint?: string;
  post_logout_redirect_uri?: string;
}

function toQuery(params: OAuthQuery): string {
  const search = new URLSearchParams();
  if (params.response_type !== undefined)
    search.set("response_type", params.response_type);
  if (params.client_id !== undefined)
    search.set("client_id", params.client_id);
  if (params.redirect_uri !== undefined)
    search.set("redirect_uri", params.redirect_uri);
  if (params.scope !== undefined) search.set("scope", params.scope);
  if (params.state !== undefined) search.set("state", params.state);
  if (params.code_challenge !== undefined)
    search.set("code_challenge", params.code_challenge);
  if (params.code_challenge_method !== undefined)
    search.set("code_challenge_method", params.code_challenge_method);
  if (params.id_token_hint !== undefined)
    search.set("id_token_hint", params.id_token_hint);
  if (params.post_logout_redirect_uri !== undefined)
    search.set("post_logout_redirect_uri", params.post_logout_redirect_uri);
  const qs = search.toString();
  return qs ? `?${qs}` : "";
}

/**
 * GET /.well-known/openid-configuration — provider discovery (public).
 * Note: the returned endpoint URLs use the backend's advertised APP_URL,
 * which may differ from this app's API_BASE_URL.
 */
export function getOpenIdConfiguration(
  init?: RequestInit
): Promise<OpenIdConfiguration> {
  return apiFetch<OpenIdConfiguration>(
    "/.well-known/openid-configuration",
    init
  );
}

/**
 * Browser entry point for Login with Nexxupp.
 * Builds the `/oauth/authorize?...` URL — navigate there (not fetch:
 * the endpoint always answers with a redirect).
 */
export function buildAuthorizeUrl(params: OAuthAuthorizeParams): string {
  return `${API_BASE_URL}/oauth/authorize${toQuery(params)}`;
}

/**
 * POST /oauth/consent — approve/deny a third-party login (logged-in user,
 * cookies via `credentials: "include"`). Returns the redirect URL to send
 * the browser to (carries the `code` on approval).
 */
export function submitOAuthConsent(
  body: OAuthConsentRequest,
  init?: RequestInit
): Promise<OAuthConsentResponse> {
  return apiFetch<OAuthConsentResponse>("/oauth/consent", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    credentials: "include",
    body: JSON.stringify(body),
    ...init,
  });
}

/**
 * POST /oauth/token — code/PKCE or refresh-token exchange.
 * Called server-to-server (or via your own backend route) — never expose
 * client secrets in the browser.
 */
export function exchangeOAuthToken(
  body: OAuthTokenRequest,
  init?: RequestInit
): Promise<OAuthTokenResponse> {
  return apiFetch<OAuthTokenResponse>("/oauth/token", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
    ...init,
  });
}

/** POST /oauth/introspect — check whether a token is active. */
export function introspectOAuthToken(
  body: OAuthIntrospectRequest,
  init?: RequestInit
): Promise<OAuthIntrospectResponse> {
  return apiFetch<OAuthIntrospectResponse>("/oauth/introspect", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
    ...init,
  });
}

/**
 * GET /oauth/userinfo — profile of the token holder.
 * Pass the access token as `Authorization: Bearer …` via `init.headers`
 * (or rely on the login session cookies with `credentials: "include"`).
 */
export function getOAuthUserinfo(init?: RequestInit): Promise<OAuthUserinfo> {
  return apiFetch<OAuthUserinfo>("/oauth/userinfo", init);
}

/** POST /oauth/clients — register a third-party app (logged-in user). */
export function registerOAuthClient(
  body: OAuthRegisterClientRequest,
  init?: RequestInit
): Promise<OAuthClient> {
  return apiFetch<OAuthClient>("/oauth/clients", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    credentials: "include",
    body: JSON.stringify(body),
    ...init,
  });
}

/** GET /oauth/clients — list my third-party apps. */
export function listOAuthClients(init?: RequestInit): Promise<OAuthClient[]> {
  return apiFetch<OAuthClient[]>("/oauth/clients", {
    credentials: "include",
    ...init,
  });
}

/** DELETE /oauth/clients/{id} — delete one of my apps. */
export function deleteOAuthClient(
  clientId: string,
  init?: RequestInit
): Promise<DeleteResult> {
  return apiFetch<DeleteResult>(
    `/oauth/clients/${encodeURIComponent(clientId)}`,
    { method: "DELETE", credentials: "include", ...init }
  );
}

/** GET /oauth/consents — list apps I've approved. */
export function listOAuthConsents(
  init?: RequestInit
): Promise<OAuthConsentListItem[]> {
  return apiFetch<OAuthConsentListItem[]>("/oauth/consents", {
    credentials: "include",
    ...init,
  });
}

/** DELETE /oauth/consents/{client_id} — revoke my approval for an app. */
export function revokeOAuthConsent(
  clientId: string,
  init?: RequestInit
): Promise<RevokeResult> {
  return apiFetch<RevokeResult>(
    `/oauth/consents/${encodeURIComponent(clientId)}`,
    { method: "DELETE", credentials: "include", ...init }
  );
}

/**
 * GET /oauth/logout — end the provider session.
 * Builds the URL — navigate there (it may answer with a redirect).
 * Returns the JSON body only when no redirect applies.
 */
export function buildOAuthLogoutUrl(params: OAuthLogoutParams = {}): string {
  return `${API_BASE_URL}/oauth/logout${toQuery(params)}`;
}

export function fetchOAuthLogout(
  params: OAuthLogoutParams = {},
  init?: RequestInit
): Promise<OAuthLogoutResponse> {
  return apiFetch<OAuthLogoutResponse>(
    `/oauth/logout${toQuery(params)}`,
    { credentials: "include", ...init }
  );
}
