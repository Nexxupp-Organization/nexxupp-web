import { ApiError, apiFetch } from "@/lib/api-client";
import type {
  CaptchaConfig,
  ChangePasswordRequest,
  DeleteAccountRequest,
  ForgotPasswordRequest,
  LoginRequest,
  LoginResponse,
  MessageResponse,
  MfaChallengeRequest,
  MfaCodeRequest,
  MfaPasswordOrCodeRequest,
  MfaSetupResponse,
  MfaStatusResponse,
  RefreshResponse,
  RegisterOutcome,
  RegisterRequest,
  ResendDeviceOtpRequest,
  ResetPasswordRequest,
  SessionInfo,
  SessionPasswordRequest,
  UserProfile,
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
 * `mfa_required` → `mfaVerify` (authenticator or backup code).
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

/**
 * Authed fetch with one silent refresh-and-retry. Access tokens live ~15
 * minutes; when one expires mid-session this rotates via the refresh cookie
 * instead of surfacing a 401. If the refresh also fails, the 401 stands.
 *
 * The refresh is single-flight: backend refresh tokens are single-use with
 * reuse detection that wipes all sessions, so concurrent 401s (e.g. six
 * panels mounting at once) MUST share one refresh call instead of racing.
 */
let inflightRefresh: Promise<void> | null = null;

function sharedRefresh(): Promise<void> {
  if (!inflightRefresh) {
    inflightRefresh = refreshSession().then(() => undefined);
    // Clear the slot on settle without creating an unhandled rejection.
    void inflightRefresh.then(
      () => {
        inflightRefresh = null;
      },
      () => {
        inflightRefresh = null;
      }
    );
  }
  return inflightRefresh;
}

export async function authedFetch<T>(
  path: string,
  init?: RequestInit
): Promise<T> {
  try {
    return await apiFetch<T>(path, { credentials: "include", ...init });
  } catch (err: unknown) {
    if (!(err instanceof ApiError) || err.status !== 401) throw err;
    try {
      await sharedRefresh();
    } catch {
      throw err;
    }
    return apiFetch<T>(path, { credentials: "include", ...init });
  }
}

/** GET /me — signed-in profile (avatar_url included when set). */
export function getMyProfile(init?: RequestInit): Promise<UserProfile> {
  return authedFetch<UserProfile>("/me", init);
}

/** PATCH /me — update username and/or remove avatar. */
export function updateMyProfile(
  body: { username?: string; remove_avatar?: boolean },
  init?: RequestInit
): Promise<UserProfile> {
  return authedFetch<UserProfile>("/me", {
    method: "PATCH",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(body),
    ...init,
  });
}

/** POST /me/avatar — upload a new avatar (multipart `file`, ≤5MB raster). */
export function uploadMyAvatar(
  file: Blob,
  init?: RequestInit
): Promise<UserProfile> {
  const form = new FormData();
  form.append("file", file);
  return authedFetch<UserProfile>("/me/avatar", {
    method: "POST",
    body: form,
    ...init,
  });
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

/** POST /auth/change-password — change password while signed in. */
export function changePassword(
  body: ChangePasswordRequest,
  init?: RequestInit
): Promise<MessageResponse> {
  return authPost<MessageResponse>("/auth/change-password", body, init);
}

/** GET /auth/sessions — active sessions for this account. */
export function getSessions(init?: RequestInit): Promise<SessionInfo[]> {
  return apiFetch<SessionInfo[]>("/auth/sessions", {
    credentials: "include",
    ...init,
  });
}

/** DELETE /auth/sessions/{id} — revoke one session (password-confirmed). */
export function logoutSession(
  sessionId: string,
  body: SessionPasswordRequest,
  init?: RequestInit
): Promise<MessageResponse> {
  return apiFetch<MessageResponse>(
    `/auth/sessions/${encodeURIComponent(sessionId)}`,
    {
      method: "DELETE",
      headers: { "Content-Type": "application/json" },
      credentials: "include",
      body: JSON.stringify(body),
      ...init,
    }
  );
}

/** DELETE /auth/sessions — revoke all sessions (password-confirmed). */
export function logoutAllSessions(
  body: SessionPasswordRequest,
  init?: RequestInit
): Promise<MessageResponse> {
  return apiFetch<MessageResponse>("/auth/sessions", {
    method: "DELETE",
    headers: { "Content-Type": "application/json" },
    credentials: "include",
    body: JSON.stringify(body),
    ...init,
  });
}

/** POST /auth/mfa/setup — start authenticator enrollment (secret + QR). */
export function mfaSetup(init?: RequestInit): Promise<MfaSetupResponse> {
  return authPost<MfaSetupResponse>("/auth/mfa/setup", {}, init);
}

/** POST /auth/mfa/enable — complete enrollment with a TOTP code. */
export function mfaEnable(
  body: MfaCodeRequest,
  init?: RequestInit
): Promise<MessageResponse> {
  return authPost<MessageResponse>("/auth/mfa/enable", body, init);
}

/** POST /auth/mfa/verify — answer an MFA login challenge. */
export function mfaVerify(
  body: MfaChallengeRequest,
  init?: RequestInit
): Promise<LoginResponse> {
  return authPost<LoginResponse>("/auth/mfa/verify", body, init);
}

/** POST /auth/mfa/disable — turn MFA off (password or TOTP code). */
export function mfaDisable(
  body: MfaPasswordOrCodeRequest,
  init?: RequestInit
): Promise<MessageResponse> {
  return authPost<MessageResponse>("/auth/mfa/disable", body, init);
}

/** GET /auth/mfa/status — whether MFA is on + backup codes remaining. */
export function mfaStatus(init?: RequestInit): Promise<MfaStatusResponse> {
  return apiFetch<MfaStatusResponse>("/auth/mfa/status", {
    credentials: "include",
    ...init,
  });
}

/** POST /auth/mfa/backup-codes/regenerate — rotate backup codes. */
export function mfaRegenerateBackupCodes(
  body: MfaPasswordOrCodeRequest,
  init?: RequestInit
): Promise<MessageResponse> {
  return authPost<MessageResponse>(
    "/auth/mfa/backup-codes/regenerate",
    body,
    init
  );
}

/** GET /me/export — full account data export. */
export function exportAccount(init?: RequestInit): Promise<unknown> {
  return apiFetch<unknown>("/me/export", {
    credentials: "include",
    ...init,
  });
}

/** GET /me/deletion-dossier — what deletion would scope and wipe. */
export function getDeletionDossier(init?: RequestInit): Promise<unknown> {
  return apiFetch<unknown>("/me/deletion-dossier", {
    credentials: "include",
    ...init,
  });
}

/** DELETE /me — delete the account (password + ownership handoff). */
export function deleteAccount(
  body: DeleteAccountRequest,
  init?: RequestInit
): Promise<MessageResponse> {
  return apiFetch<MessageResponse>("/me", {
    method: "DELETE",
    headers: { "Content-Type": "application/json" },
    credentials: "include",
    body: JSON.stringify(body),
    ...init,
  });
}
