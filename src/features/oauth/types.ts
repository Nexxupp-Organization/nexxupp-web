/**
 * OAuth feature types — Login with Nexxupp (OIDC provider for third-party apps).
 * Mirrors the backend `oauth` DTOs 1:1. Calendar BFF routes are NOT included
 * (product-specific Google-calendar integration, not the provider flow).
 */

export interface OAuthAuthorizeParams {
  response_type?: string;
  client_id?: string;
  redirect_uri?: string;
  scope?: string;
  state?: string;
  code_challenge?: string;
  code_challenge_method?: string;
}

export interface OAuthConsentRequest {
  client_id: string;
  redirect_uri: string;
  scope: string;
  state: string;
  code_challenge: string;
  code_challenge_method: string;
  approved: boolean;
}

export interface OAuthConsentResponse {
  redirect_url: string;
}

export interface OAuthConsentListItem {
  client_id: string;
  client_name: string;
  scopes: string[];
  granted_at: string;
}

export interface OAuthTokenRequest {
  grant_type: string;
  client_id: string;
  code?: string;
  redirect_uri?: string;
  code_verifier?: string;
  refresh_token?: string;
}

export interface OAuthTokenResponse {
  access_token: string;
  token_type: string;
  expires_in: number;
  refresh_token: string;
  scope: string;
  id_token: string;
}

export interface OAuthRegisterClientRequest {
  name: string;
  redirect_uris: string[];
}

export interface OAuthClient {
  client_id: string;
  name: string;
  redirect_uris: string[];
  scopes: string[];
  is_first_party: boolean;
}

export interface OAuthUserinfo {
  sub: string;
  email: string;
  name?: string;
  preferred_username?: string;
  picture?: string;
  email_verified: boolean;
  locale?: string;
  zoneinfo?: string;
}

export interface OAuthIntrospectRequest {
  token: string;
}

export interface OAuthIntrospectResponse {
  active: boolean;
  sub?: string;
  scope?: string;
  client_id?: string;
}

export interface OAuthLogoutParams {
  id_token_hint?: string;
  post_logout_redirect_uri?: string;
  client_id?: string;
  state?: string;
}

export interface OAuthLogoutResponse {
  redirect_url?: string;
}

export interface OpenIdConfiguration {
  issuer: string;
  authorization_endpoint: string;
  token_endpoint: string;
  userinfo_endpoint: string;
  end_session_endpoint: string;
  response_types_supported: string[];
  grant_types_supported: string[];
  scopes_supported: string[];
  code_challenge_methods_supported: string[];
  token_endpoint_auth_methods_supported: string[];
}

export interface DeleteResult {
  deleted: boolean;
}

export interface RevokeResult {
  revoked: boolean;
}
