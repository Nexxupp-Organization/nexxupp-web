"use client";

import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import Image from "next/image";
import Link from "next/link";
import { useSearchParams } from "next/navigation";
import { ApiError } from "@/lib/api-client";
import type { MessageResponse } from "../types";
import { verifyEmail } from "../api";
import styles from "./AuthPage.module.css";

type Status = "pending" | "success" | "error";

// Backend tokens are single-use: dedupe in-flight verifications in a
// module-level cache so a dev StrictMode remount reuses the same request
// instead of burning the token twice (or stranding the UI in pending).
const verificationCache = new Map<string, Promise<MessageResponse>>();

function verifyOnce(token: string): Promise<MessageResponse> {
  const existing = verificationCache.get(token);
  if (existing) return existing;
  const p = verifyEmail(token);
  verificationCache.set(token, p);
  p.catch(() => {
    if (verificationCache.get(token) === p) verificationCache.delete(token);
  });
  return p;
}

/**
 * Email verification landing page target.
 * The backend register flow links here: `{APP_URL}/auth/verify?token=...`.
 */
export default function VerifyEmail() {
  const params = useSearchParams();
  const token = params.get("token");
  const [status, setStatus] = useState<Status>(token ? "pending" : "error");
  const [message, setMessage] = useState<string>(
    token
      ? "Verifying your email…"
      : "This verification link is missing its token."
  );
  // Backend tokens are single-use: the first successful GET consumes the
  // token (see the module-level verificationCache above).
  useEffect(() => {
    if (!token) return;
    let cancelled = false;
    verifyOnce(token)
      .then((res) => {
        if (!cancelled) {
          setStatus("success");
          setMessage(res.message ?? "Email verified. You can sign in now.");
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
                "This link is invalid or expired. Sign up again with the same email to get a fresh link."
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
            {status === "success"
              ? "Email verified"
              : status === "error"
                ? "Verification failed"
                : "Verifying…"}
          </h1>
          <p className={styles.sub} role="status">
            {message}
          </p>

          {status === "error" && (
            <p className={styles.info}>
              Links are single-use and expire after 15 minutes. If you
              already clicked this link, try signing in — your email may
              already be verified. Otherwise sign up again with the same
              email to get a fresh link.
            </p>
          )}

          {status !== "pending" && (
            <>
              <Link
                className={styles.signinLink}
                href="/login"
              >
                {status === "success"
                  ? "Continue to sign in"
                  : "Try signing in"}
              </Link>
              {status === "error" && (
                <p className={styles.reset}>
                  Still not verified?{" "}
                  <Link href="/register">Get a fresh link</Link>
                </p>
              )}
            </>
          )}
        </div>
      </section>
    </motion.div>
  );
}
