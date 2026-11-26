/**
 * Auth feature types — mirrors the backend `auth` DTOs 1:1
 * (user profile + account management; no login).
 *
 * Note: the backend keeps tokens in HttpOnly cookies, so every call in
 * `./api.ts` sends `credentials: "include"`. Never store tokens in JS.
 */

export interface UserSettings {
  locale: string;
  theme: string;
  timezone: string;
  week_starts_on: number;
  date_format: string;
  time_format: string;
  email_notifications: boolean;
}

export interface MessageResponse {
  message: string;
}

export interface RefreshResponse {
  message: string;
  settings?: UserSettings;
}

/** GET /me — the signed-in user's profile (cookies authenticate). */
export interface UserProfile {
  id: string;
  email: string;
  is_verified: boolean;
  username: string | null;
  avatar_url: string | null;
  settings: UserSettings;
}

export interface ChangePasswordRequest {
  current_password: string;
  /** Min 10 chars (backend also enforces strength rules). */
  new_password: string;
}

export interface SessionPasswordRequest {
  password: string;
}

export interface SessionInfo {
  id: string;
  device_id: string | null;
  device: string | null;
  ip: string | null;
  created_at: string;
  is_current: boolean;
}

export interface MfaSetupResponse {
  secret: string;
  otpauth_url: string;
  /** Base64 PNG QR code for authenticator apps (when provided). */
  qr_code?: string;
}

export interface MfaStatusResponse {
  mfa_enabled: boolean;
  backup_codes_remaining: number;
}

export interface MfaCodeRequest {
  code: string;
}

export interface MfaPasswordOrCodeRequest {
  password_or_code: string;
}

export interface DeleteAccountRequest {
  password: string;
  /** Ownership handoff map; without it delete is refused (409) while shared items have members. */
  transfers?: unknown;
}
