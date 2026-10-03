/**
 * Client-side session hint.
 *
 * The backend keeps tokens in HttpOnly cookies; the navbar confirms the
 * session and loads the profile (avatar) via GET /me. This localStorage
 * marker only tells the navbar *when* to attempt that fetch (lazy init
 * covers hard loads; events cover login + cross-tab changes).
 *
 * This is a hint, not proof: cookies can expire while the marker remains.
 * A failed /me fetch falls back to the logged-out state.
 */

const KEY = "nexxupp.session.v1";

export interface SessionHint {
  /** Email or username that completed login. */
  login: string;
  /** Epoch ms when the marker was written. */
  at: number;
}

/** Record a completed login (password-handshake or device-OTP). */
export function markSession(login: string): void {
  try {
    const value: SessionHint = { login: login.trim(), at: Date.now() };
    if (!value.login) return;
    localStorage.setItem(KEY, JSON.stringify(value));
    notify();
  } catch {
    // Private mode etc. — the navbar just keeps showing "Log in".
  }
}

/** Read the session hint, or null when never logged in here. */
export function readSession(): SessionHint | null {
  try {
    const raw = localStorage.getItem(KEY);
    if (!raw) return null;
    const parsed = JSON.parse(raw) as Partial<SessionHint> | null;
    if (
      !parsed ||
      typeof parsed.login !== "string" ||
      !parsed.login.trim()
    ) {
      return null;
    }
    return { login: parsed.login.trim(), at: 0 };
  } catch {
    return null;
  }
}

/** Drop the session hint (used when a logout action signs out). */
export function clearSession(): void {
  try {
    localStorage.removeItem(KEY);
    notify();
  } catch {
    // Nothing to clean up.
  }
}

/**
 * Same-tab broadcast so listeners (navbar) refresh without waiting for
 * a navigation or a cross-tab `storage` event.
 */
function notify(): void {
  if (typeof window !== "undefined") {
    window.dispatchEvent(new Event("nexxupp:session"));
  }
}

/** Ping navbar + session listeners (e.g. after a profile/avatar change). */
export function pingSession(): void {
  notify();
}
