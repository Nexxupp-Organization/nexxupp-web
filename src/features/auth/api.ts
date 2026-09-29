import { apiFetch } from "@/lib/api-client";
import type {
  CaptchaConfig,
  ForgotPasswordRequest,
  LoginRequest,
  LoginResponse,
  MessageResponse,
  RefreshResponse,
  RegisterOutcome,
  RegisterRequest,
  ResendDeviceOtpRequest,
  ResetPasswordRequest,
  VerifyDeviceOtpRequest,
} from "./types";

/**
 * POST helper for the cookie-based auth API.
 * Always sends `credentials: "include"` so the backend's HttpOnly
 * access/refresh cookies are stored and returned automatically.
 */
function authPost<T>(
  path: string,
  body: unknown,
  init?: RequestInit
): Promise<T> {
  return apiFetch<T>(path, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    credentials: "include",
    body: JSON.stringify(body),
    ...init,
  });
}

/** POST /auth/register — create an account (check `recovery_code` once). */
export function registerUser(
  body: RegisterRequest,
  init?: RequestInit
): Promise<RegisterOutcome> {
  return authPost<RegisterOutcome>("/auth/register", body, init);
}

/** GET /auth/verify — confirm an email from the registration link token. */
export function verifyEmail(
  token: string,
  init?: RequestInit
): Promise<MessageResponse> {
  return apiFetch<MessageResponse>(
    `/auth/verify?token=${encodeURIComponent(token)}`,
    { credentials: "include", ...init }
  );
}

/**
 * POST /auth/login — log in. Cookies are set by the server on success.
 * Inspect the response: `device_otp_required` → `verifyDeviceOtp`,
 * `mfa_required` → MFA flow (not implemented in this app yet).
 */
export function loginUser(
  body: LoginRequest,
  init?: RequestInit
): Promise<LoginResponse> {
  return authPost<LoginResponse>("/auth/login", body, init);
}

/** POST /auth/login/verify-device — complete a new-device email OTP login. */
export function verifyDeviceOtp(
  body: VerifyDeviceOtpRequest,
  init?: RequestInit
): Promise<LoginResponse> {
  return authPost<LoginResponse>("/auth/login/verify-device", body, init);
}

/** POST /auth/login/resend-code — resend the new-device email OTP. */
export function resendDeviceOtp(
  body: ResendDeviceOtpRequest,
  init?: RequestInit
): Promise<MessageResponse> {
  return authPost<MessageResponse>("/auth/login/resend-code", body, init);
}

/** POST /auth/refresh — rotate tokens via the refresh cookie. */
export function refreshSession(init?: RequestInit): Promise<RefreshResponse> {
  return apiFetch<RefreshResponse>("/auth/refresh", {
    method: "POST",
    credentials: "include",
    ...init,
  });
}

/** GET /auth/captcha-config — Turnstile site key + trigger policy (public). */
export function getCaptchaConfig(init?: RequestInit): Promise<CaptchaConfig> {
  return apiFetch<CaptchaConfig>("/auth/captcha-config", init);
}

/** POST /auth/logout — revoke session server-side and clear cookies. */
export function logoutUser(init?: RequestInit): Promise<MessageResponse> {
  return apiFetch<MessageResponse>("/auth/logout", {
    method: "POST",
    credentials: "include",
    ...init,
  });
}

/** POST /auth/forgot-password — request a reset link (always 200 unless rate-limited). */
export function forgotPassword(
  body: ForgotPasswordRequest,
  init?: RequestInit
): Promise<MessageResponse> {
  return authPost<MessageResponse>("/auth/forgot-password", body, init);
}

/** GET /auth/reset-password — check a reset token before showing the form. */
export function validateResetToken(
  token: string,
  init?: RequestInit
): Promise<MessageResponse> {
  return apiFetch<MessageResponse>(
    `/auth/reset-password?token=${encodeURIComponent(token)}`,
    { credentials: "include", ...init }
  );
}

/** POST /auth/reset-password — set a new password with a reset token. */
export function resetPassword(
  body: ResetPasswordRequest,
  init?: RequestInit
): Promise<MessageResponse> {
  return authPost<MessageResponse>("/auth/reset-password", body, init);
}
