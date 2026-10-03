/**
 * Auth feature types — mirrors the backend `auth` DTOs 1:1
 * (login + register only; no OAuth).
 *
 * Note: the backend keeps tokens in HttpOnly cookies, so every call in
 * `./api.ts` sends `credentials: "include"`. Never store tokens in JS.
 */

export interface RegisterRequest {
  email: string;
  /** Min 10 chars (backend also enforces strength rules). */
  password: string;
  /** Optional unique username (3–30 chars, lowercase/numbers/underscore). */
  username?: string;
}

export interface RegisterOutcome {
  message: string;
  /**
   * One-time recovery code, shown exactly once at registration.
   * The server stores only its verifier — if lost it cannot be recovered.
   */
  recovery_code?: string;
  is_resent: boolean;
}

export interface LoginRequest {
  /** Email address or username. */
  login: string;
  password: string;
  /** Optional CAPTCHA token (required after too many failed attempts). */
  captcha_token?: string;
}

export interface UserSettings {
  locale: string;
  theme: string;
  timezone: string;
  week_starts_on: number;
  date_format: string;
  time_format: string;
  email_notifications: boolean;
  default_product_slug?: string;
}

export interface LoginResponse {
  message: string;
  /** Set when MFA is required — complete with the MFA challenge flow. */
  mfa_required?: boolean;
  /**
   * Set when a new-device email OTP is required (password was correct,
   * no cookies issued yet). Complete with `verifyDeviceOtp`.
   */
  device_otp_required?: boolean;
  challenge_token?: string;
  /** Present only on a completed login. */
  settings?: UserSettings;
  /** Base32 KDF salt (accounts created after the encryption migration). */
  kdf_salt?: string;
}

export interface VerifyDeviceOtpRequest {
  challenge_token: string;
  /** 6-digit emailed code. */
  code: string;
}

export interface ResendDeviceOtpRequest {
  challenge_token: string;
}

export interface MessageResponse {
  message: string;
}

export interface CaptchaConfig {
  enable_captcha: boolean;
  captcha_provider: string;
  captcha_site_key: string;
  trigger_after_failed_attempts: number;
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

export interface ForgotPasswordRequest {
  email: string;
}

export interface ResetPasswordRequest {
  token: string;
  /** Min 10 chars + upper/lower/digit/special (enforced server-side). */
  new_password: string;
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

export interface MfaChallengeRequest {
  challenge_token: string;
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
