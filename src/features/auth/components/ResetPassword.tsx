"use client";

import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import Image from "next/image";
import Link from "next/link";
import { useSearchParams } from "next/navigation";
import { ApiError } from "@/lib/api-client";
import type { MessageResponse } from "../types";
import { resetPassword, validateResetToken } from "../api";
import styles from "./AuthPage.module.css";

type Status = "pending" | "ready" | "done" | "error";

// Reset tokens are single-use server-side: dedupe in-flight validations in
// a module-level cache so a dev StrictMode remount (or double render)
// reuses the same request instead of burning the token twice.
const validationCache = new Map<string, Promise<MessageResponse>>();

function validateOnce(token: string): Promise<MessageResponse> {
  const existing = validationCache.get(token);
  if (existing) return existing;
  const p = validateResetToken(token);
  validationCache.set(token, p);
  // Failed checks (network error, rate limit) stay retryable on revisit.
  p.catch(() => {
    if (validationCache.get(token) === p) validationCache.delete(token);
  });
  return p;
}

function passwordProblem(value: string): string | null {
  if (value.length < 10) return "Password must be at least 10 characters.";
  if (!/[A-Z]/.test(value)) return "Add at least one uppercase letter.";
  if (!/[a-z]/.test(value)) return "Add at least one lowercase letter.";
  if (!/[0-9]/.test(value)) return "Add at least one number.";
  if (!/[!@#$%^&*()_+\-=[\]{}|;':",./<>?]/.test(value)) {
    return "Add at least one special character.";
  }
  return null;
}

/**
 * Password-reset landing page target.
 * The backend forgot-password flow links here:
 * `{APP_URL}/auth/reset-password?token=...`.
 */
export default function ResetPassword() {
  const params = useSearchParams();
  const token = params.get("token");
  const [status, setStatus] = useState<Status>(token ? "pending" : "error");
  const [message, setMessage] = useState<string>(
    token ? "Checking your reset link…" : "This reset link is missing its token."
  );
  const [password, setPassword] = useState("");
  const [confirm, setConfirm] = useState("");
  const [busy, setBusy] = useState(false);
  const [errors, setErrors] = useState<Record<string, string>>({});

  useEffect(() => {
    if (!token) return;
    let cancelled = false;
    validateOnce(token)
      .then(() => {
        if (!cancelled) {
          setStatus("ready");
          setMessage("Choose a new password for your account.");
        }
      })
      .catch((err: unknown) => {
        if (!cancelled) {
          setStatus("error");
          if (err instanceof ApiError) {
            const body = err.body as { error?: string; message?: string } | null;
            const serverText =
              body && typeof body === "object"
                ? body.error ?? body.message ?? null
                : null;
            setMessage(
              serverText ??
                "This link is invalid or expired. Request a fresh one from the login page."
            );
          } else {
            setMessage("Network error. Check your connection and try again.");
          }
        }
      });
    return () => {
      cancelled = true;
    };
  }, [token]);

  async function onSubmit(e: React.FormEvent) {
    e.preventDefault();
    if (!token) return;
    const next: Record<string, string> = {};
    const problem = passwordProblem(password);
    if (problem) next.password = problem;
    if (confirm !== password) next.confirm = "Passwords don't match.";
    setErrors(next);
    if (Object.keys(next).length) return;

    setBusy(true);
    try {
      const res = await resetPassword({ token, new_password: password });
      setStatus("done");
      setMessage(res.message ?? "Password reset. Sign in with your new password.");
    } catch (err) {
      if (err instanceof ApiError) {
        const body = err.body as { error?: string; message?: string } | null;
        const serverText =
          body && typeof body === "object"
            ? body.error ?? body.message ?? null
            : null;
        if (err.status === 429) {
          setErrors({});
          setMessage("Too many attempts. Wait a bit and try again.");
        } else {
          setMessage(
            serverText ?? "Something went wrong. Request a fresh link and try again."
          );
          if (serverText === "Invalid or expired reset link") setStatus("error");
        }
      } else {
        setMessage("Network error. Check your connection and try again.");
      }
    } finally {
      setBusy(false);
    }
  }

  return (
    <motion.div
      className={styles.card}
      initial={{ opacity: 0, y: 14 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.25, ease: "easeOut" }}
    >
      <section className={styles.left}>
        <Link className={styles.brand} href="/" aria-label="Nexxupp home">
          <Image
            src="/nexxupp-logo.png"
            alt="Nexxupp logo"
            width={265}
            height={63}
            priority
          />
        </Link>

        <div className={styles.form}>
          <h1 className={styles.title}>
            {status === "done"
              ? "Password reset"
              : status === "error"
                ? "Reset link invalid"
                : status === "ready"
                  ? "Choose a new password"
                  : "Checking…"}
          </h1>
          <p className={styles.sub} role="status">
            {message}
          </p>

          {status === "ready" && (
            <form onSubmit={onSubmit} noValidate>
              <div className={styles.field}>
                <label htmlFor="reset-pass">New password</label>
                <input
                  id="reset-pass"
                  type="password"
                  placeholder="Min 10 characters"
                  autoComplete="new-password"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  aria-invalid={!!errors.password}
                  className={errors.password ? styles.err : undefined}
                />
                {errors.password && (
                  <p className={styles.msg}>{errors.password}</p>
                )}
              </div>

              <div className={styles.field}>
                <label htmlFor="reset-confirm">Confirm password</label>
                <input
                  id="reset-confirm"
                  type="password"
                  placeholder="Repeat it"
                  autoComplete="new-password"
                  value={confirm}
                  onChange={(e) => setConfirm(e.target.value)}
                  aria-invalid={!!errors.confirm}
                  className={errors.confirm ? styles.err : undefined}
                />
                {errors.confirm && (
                  <p className={styles.msg}>{errors.confirm}</p>
                )}
              </div>

              <button className={styles.signin} type="submit" disabled={busy}>
                {busy ? "Resetting…" : "Reset password"}
              </button>
            </form>
          )}

          {status === "done" && (
            <Link className={styles.signinLink} href="/login">
              Continue to sign in
            </Link>
          )}

          {status === "error" && (
            <>
              <p className={styles.info}>
                Links are single-use and expire quickly. Request a fresh one
                from the login page.
              </p>
              <Link className={styles.signinLink} href="/login">
                Back to sign in
              </Link>
            </>
          )}
        </div>
      </section>
    </motion.div>
  );
}
