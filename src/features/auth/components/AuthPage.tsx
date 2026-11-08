"use client";

import { useEffect, useState } from "react";
import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import Image from "next/image";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { ApiError } from "@/lib/api-client";
import {
  forgotPassword,
  getCaptchaConfig,
  loginUser,
  mfaVerify,
  registerUser,
  resendDeviceOtp,
  verifyDeviceOtp,
} from "../api";
import TurnstileWidget from "./TurnstileWidget";
import { markSession } from "../session";
import styles from "./AuthPage.module.css";

export type AuthMode = "login" | "register";
type Step =
  | "form"
  | "otp"
  | "mfa"
  | "registered"
  | "forgot"
  | "forgot-sent";

function serverMessage(err: unknown): string {
  if (err instanceof ApiError) {
    const body = err.body as { error?: string; message?: string } | null;
    const serverText =
      body && typeof body === "object"
        ? body.error ?? body.message ?? null
        : null;
    // 401 is intentionally generic server-side (wrong password, unknown
    // user, or unverified email all map to "Unauthorized"). Explain that
    // instead of surfacing the raw string.
    if (err.status === 401) {
      return "Invalid email/username or password. If you just signed up, verify your email first, then try again.";
    }
    if (err.status === 429) {
      return "Too many attempts. Wait a bit and try again.";
    }
    if (serverText) return serverText;
    return "Something went wrong.";
  }
  return "Network error. Try again.";
}

const USERNAME_RE = /^[a-z0-9_]{3,30}$/;

function EyeIcon({ off }: { off?: boolean }) {
  return off ? (
    <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <path
        d="M3 3l18 18M10.5 5.2c.5-.1 1-.2 1.5-.2 7 0 11 7 11 7a17.6 17.6 0 0 1-3.2 3.4M6.6 6.6C4 8.4 1 12 1 12s4 7 11 7c1.5 0 2.9-.3 4.1-.9"
        stroke="currentColor"
        strokeWidth="1.6"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  ) : (
    <svg viewBox="0 0 24 24" fill="none" aria-hidden="true">
      <path d="M1 12s4-7 11-7 11 7 11 7-4 7-11 7S1 12 1 12z" stroke="currentColor" strokeWidth="1.6" />
      <circle cx="12" cy="12" r="3" stroke="currentColor" strokeWidth="1.6" />
    </svg>
  );
}

function BusySpinner() {
  const reduce = useReducedMotion();
  return (
    <motion.span
      className={styles.spinner}
      aria-hidden="true"
      animate={reduce ? undefined : { rotate: 360 }}
      transition={reduce ? undefined : { duration: 0.7, ease: "linear", repeat: Infinity }}
    />
  );
}

const stepAnim = {
  initial: { opacity: 0, y: 12 },
  animate: { opacity: 1, y: 0 },
  exit: { opacity: 0, y: -8 },
};

const stepTransition = { duration: 0.22, ease: "easeOut" } as const;

function FormError({ message }: { message: string | null }) {
  if (!message) return null;
  return (
    <p className={styles.formError} role="alert">
      {message}
    </p>
  );
}

export default function AuthPage({ mode }: { mode: AuthMode }) {
  const router = useRouter();
  const reduceMotion = useReducedMotion();
  const [step, setStep] = useState<Step>("form");
  const [identifier, setIdentifier] = useState("");
  const [email, setEmail] = useState("");
  const [resetEmail, setResetEmail] = useState("");
  const [username, setUsername] = useState("");
  const [password, setPassword] = useState("");
  const [showPassword, setShowPassword] = useState(false);
  const [code, setCode] = useState("");
  const [challenge, setChallenge] = useState<string | null>(null);
  const [recoveryCode, setRecoveryCode] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [busy, setBusy] = useState(false);
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [formError, setFormError] = useState<string | null>(null);
  const [info, setInfo] = useState<string | null>(null);
  const [captchaSiteKey, setCaptchaSiteKey] = useState<string | null>(null);
  const [captchaRequired, setCaptchaRequired] = useState(false);
  const [captchaToken, setCaptchaToken] = useState<string | null>(null);
  const [captchaNonce, setCaptchaNonce] = useState(0);

  // Turnstile policy for the login form (public endpoint, cached in state).
  // Shown eagerly once the site key is known — the backend only demands a
  // token after failed attempts, but waiting for the first "CAPTCHA
  // required" rejection just to reveal the widget is bad UX. A spare token
  // is ignored when the backend doesn't require one.
  useEffect(() => {
    if (mode !== "login") return;
    let cancelled = false;
    getCaptchaConfig()
      .then((cfg) => {
        if (!cancelled && cfg.enable_captcha && cfg.captcha_site_key) {
          setCaptchaSiteKey(cfg.captcha_site_key);
          setCaptchaRequired(true);
        }
      })
      .catch(() => {
        // Policy unknown — the login error will say if a captcha is needed.
      });
    return () => {
      cancelled = true;
    };
  }, [mode]);

  function captchaError(err: unknown): boolean {
    if (!(err instanceof ApiError) || err.status !== 400) return false;
    const body = err.body as { error?: string } | null;
    const code = body && typeof body === "object" ? body.error : null;
    if (code === "CAPTCHA required") {
      setCaptchaRequired(true);
      setFormError("Complete the captcha below, then try again.");
      return true;
    }
    if (code === "Invalid CAPTCHA") {
      setCaptchaToken(null);
      setCaptchaNonce((n) => n + 1);
      setFormError("Captcha expired or invalid — try again.");
      return true;
    }
    return false;
  }

  async function onLogin(e: React.FormEvent) {
    e.preventDefault();
    const next: Record<string, string> = {};
    if (!identifier.trim()) next.identifier = "Enter your email or username.";
    if (!password) next.password = "Enter your password.";
    setErrors(next);
    if (Object.keys(next).length) return;

    setBusy(true);
    setFormError(null);
    try {
      const res = await loginUser({
        login: identifier.trim(),
        password,
        captcha_token: captchaToken ?? undefined,
      });
      if (res.device_otp_required && res.challenge_token) {
        setChallenge(res.challenge_token);
        setStep("otp");
      } else if (res.mfa_required && res.challenge_token) {
        setChallenge(res.challenge_token);
        setCode("");
        setErrors({});
        setInfo(null);
        setStep("mfa");
      } else if (res.mfa_required) {
        setFormError(
          "This account needs a two-factor code, but no challenge was returned. Try again."
        );
      } else {
        markSession(identifier.trim());
        router.push("/");
      }
    } catch (err) {
      if (!captchaError(err)) setFormError(serverMessage(err));
      // Turnstile tokens are single-use: if one was sent and login still
      // failed, the backend may have consumed it — force a fresh widget
      // so the retry doesn't die with "Invalid CAPTCHA".
      if (captchaToken) {
        setCaptchaToken(null);
        setCaptchaNonce((n) => n + 1);
      }
    } finally {
      setBusy(false);
    }
  }

  async function onRegister(e: React.FormEvent) {
    e.preventDefault();
    const next: Record<string, string> = {};
    if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email.trim())) {
      next.email = "Enter a valid email address.";
    }
    if (username.trim() && !USERNAME_RE.test(username.trim())) {
      next.username =
        "3–30 chars: lowercase letters, numbers, underscore.";
    }
    if (password.length < 10) {
      next.password = "Password must be at least 10 characters.";
    }
    setErrors(next);
    if (Object.keys(next).length) return;

    setBusy(true);
    setFormError(null);
    try {
      const res = await registerUser({
        email: email.trim(),
        password,
        username: username.trim() ? username.trim() : undefined,
      });
      setRecoveryCode(res.recovery_code ?? null);
      setCopied(false);
      setInfo(res.message);
      setStep("registered");
    } catch (err) {
      setFormError(serverMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function onOtp(e: React.FormEvent) {
    e.preventDefault();
    if (!/^\d{6}$/.test(code.trim())) {
      setErrors({ code: "Enter the 6-digit code from your email." });
      return;
    }
    if (!challenge) return;
    setErrors({});
    setBusy(true);
    setFormError(null);
    try {
      await verifyDeviceOtp({ challenge_token: challenge, code: code.trim() });
      markSession(identifier.trim());
      router.push("/");
    } catch (err) {
      setFormError(serverMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function onMfa(e: React.FormEvent) {
    e.preventDefault();
    const value = code.trim();
    if (!/^\d{6}$/.test(value) && !/^[A-Za-z0-9]{8}$/.test(value)) {
      setErrors({
        code: "Enter the 6-digit authenticator code or an 8-character backup code.",
      });
      return;
    }
    if (!challenge) return;
    setErrors({});
    setBusy(true);
    setFormError(null);
    try {
      await mfaVerify({ challenge_token: challenge, code: value });
      markSession(identifier.trim());
      router.push("/");
    } catch (err) {
      setFormError(serverMessage(err));
    } finally {
      setBusy(false);
    }
  }

  function backToLogin() {
    setChallenge(null);
    setCode("");
    setErrors({});
    setFormError(null);
    setInfo(null);
    setStep("form");
  }

  async function onResend() {
    if (!challenge || busy) return;
    setBusy(true);
    setFormError(null);
    try {
      await resendDeviceOtp({ challenge_token: challenge });
      setInfo("Code resent. Check your email.");
    } catch (err) {
      setFormError(serverMessage(err));
    } finally {
      setBusy(false);
    }
  }

  async function onForgot(e: React.FormEvent) {
    e.preventDefault();
    const value = resetEmail.trim();
    if (!/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(value)) {
      setErrors({ resetEmail: "Enter a valid email address." });
      return;
    }
    setErrors({});
    setBusy(true);
    setFormError(null);
    try {
      const res = await forgotPassword({ email: value });
      setInfo(res.message);
      setStep("forgot-sent");
    } catch (err) {
      setFormError(serverMessage(err));
    } finally {
      setBusy(false);
    }
  }

  function showForgot(e: React.MouseEvent) {
    e.preventDefault();
    setErrors({});
    setFormError(null);
    setInfo(null);
    setResetEmail(identifier.includes("@") ? identifier.trim() : "");
    setStep("forgot");
  }

  async function copyRecovery() {
    if (!recoveryCode) return;
    try {
      await navigator.clipboard.writeText(recoveryCode);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      // Clipboard unavailable — user can still select the code manually.
    }
  }

  const isLogin = mode === "login";

  function passwordEye() {
    return (
      <button
        type="button"
        className={styles.eye}
        onClick={() => setShowPassword((v) => !v)}
        aria-label={showPassword ? "Hide password" : "Show password"}
        aria-pressed={showPassword}
      >
        <EyeIcon off={showPassword} />
      </button>
    );
  }

  return (
    <motion.div
      className={styles.card}
      initial={reduceMotion ? false : { opacity: 0, y: 14 }}
      animate={{ opacity: 1, y: 0 }}
      transition={{ duration: 0.3, ease: "easeOut" }}
    >
      <section className={styles.left}>
        <div className={styles.form}>
          <Link className={styles.brand} href="/" aria-label="Nexxupp home">
            <Image
              src="/nexxupp-logo.png"
              alt="Nexxupp"
              width={265}
              height={63}
              priority
            />
          </Link>

          {step === "form" && (
            <nav className={styles.tabs} aria-label="Account">
              <Link
                className={styles.tab}
                href="/login"
                aria-current={isLogin ? "page" : undefined}
              >
                Log in
              </Link>
              <Link
                className={styles.tab}
                href="/register"
                aria-current={isLogin ? undefined : "page"}
              >
                Sign up
              </Link>
            </nav>
          )}

          <AnimatePresence mode="wait" initial={false}>
            {step === "mfa" ? (
              <motion.form
                key="mfa"
                onSubmit={onMfa}
                noValidate
                {...stepAnim}
                transition={stepTransition}
              >
                <h1 className={styles.title}>Two-factor authentication</h1>
                <p className={styles.sub}>
                  Enter the 6-digit code from your authenticator app, or one of
                  your backup codes.
                </p>

                <div className={styles.field}>
                  <label htmlFor="auth-mfa-code">Authentication code</label>
                  <input
                    id="auth-mfa-code"
                    type="text"
                    inputMode="text"
                    placeholder="123456 or backup code"
                    autoComplete="one-time-code"
                    autoFocus
                    value={code}
                    onChange={(e) => setCode(e.target.value)}
                    aria-invalid={!!errors.code}
                    className={`${errors.code ? styles.err : ""} ${styles.otp}`}
                  />
                </div>
                {errors.code && <p className={styles.msg}>{errors.code}</p>}

                <FormError message={formError} />

                <button className={styles.signin} type="submit" disabled={busy}>
                  {busy && <BusySpinner />}
                  {busy ? "Verifying…" : "Verify"}
                </button>
                <p className={styles.foot}>
                  Lost your device?
                  <button
                    type="button"
                    className={styles.textBtn}
                    onClick={backToLogin}
                    disabled={busy}
                  >
                    Back to log in
                  </button>
                </p>
              </motion.form>
            ) : step === "otp" ? (
              <motion.form
                key="otp"
                onSubmit={onOtp}
                noValidate
                {...stepAnim}
                transition={stepTransition}
              >
                <h1 className={styles.title}>Check your email</h1>
                <p className={styles.sub}>
                  New device — enter the 6-digit code we sent you.
                </p>

                <div className={styles.field}>
                  <label htmlFor="auth-code">Verification code</label>
                  <input
                    id="auth-code"
                    type="text"
                    inputMode="numeric"
                    placeholder="123456"
                    autoComplete="one-time-code"
                    value={code}
                    onChange={(e) => setCode(e.target.value)}
                    aria-invalid={!!errors.code}
                    className={`${errors.code ? styles.err : ""} ${styles.otp}`}
                  />
                </div>
                {errors.code && (
                  <p className={styles.msg}>{errors.code}</p>
                )}

                <FormError message={formError} />
                {info && <p className={styles.info}>{info}</p>}

                <button className={styles.signin} type="submit" disabled={busy}>
                  {busy && <BusySpinner />}
                  {busy ? "Verifying…" : "Verify"}
                </button>
                <p className={styles.foot}>
                  No code?
                  <button
                    type="button"
                    className={styles.textBtn}
                    onClick={onResend}
                    disabled={busy}
                  >
                    Resend it
                  </button>
                </p>
              </motion.form>
            ) : step === "registered" ? (
              <motion.div
                key="registered"
                {...stepAnim}
                transition={stepTransition}
              >
                <h1 className={styles.title}>Account created</h1>
                <p className={styles.sub}>
                  {info ?? "Verify your email, then log in."}
                </p>

                {recoveryCode && (
                  <>
                    <p className={styles.codeWarn}>
                      Save this recovery code now — it is shown exactly once
                      and can never be recovered.
                    </p>
                    <div className={styles.codeBox} role="status">
                      <span>{recoveryCode}</span>
                      <button
                        type="button"
                        className={styles.copyBtn}
                        onClick={copyRecovery}
                      >
                        {copied ? "Copied" : "Copy"}
                      </button>
                    </div>
                  </>
                )}

                <Link className={styles.signinLink} href="/login">
                  Continue to log in
                </Link>
              </motion.div>
            ) : step === "forgot" || step === "forgot-sent" ? (
              <motion.div
                key="forgot"
                {...stepAnim}
                transition={stepTransition}
              >
                <h1 className={styles.title}>
                  {step === "forgot-sent" ? "Check your email" : "Reset password"}
                </h1>
                <p className={styles.sub}>
                  {step === "forgot-sent"
                    ? (info ?? "Check your email for the reset link.")
                    : "Enter your account email and we'll send you a reset link."}
                </p>

                {step === "forgot" ? (
                  <form onSubmit={onForgot} noValidate>
                    <div className={styles.field}>
                      <label htmlFor="auth-reset-email">Email address</label>
                      <input
                        id="auth-reset-email"
                        type="email"
                        placeholder="you@example.com"
                        autoComplete="email"
                        value={resetEmail}
                        onChange={(e) => setResetEmail(e.target.value)}
                        aria-invalid={!!errors.resetEmail}
                        className={errors.resetEmail ? styles.err : undefined}
                      />
                    </div>
                    {errors.resetEmail && (
                      <p className={styles.msg}>{errors.resetEmail}</p>
                    )}

                    <FormError message={formError} />

                    <button
                      className={styles.signin}
                      type="submit"
                      disabled={busy}
                    >
                      {busy && <BusySpinner />}
                      {busy ? "Sending…" : "Send reset link"}
                    </button>
                    <p className={styles.foot}>
                      Remembered it?
                      <button
                        type="button"
                        className={styles.textBtn}
                        onClick={() => {
                          setErrors({});
                          setFormError(null);
                          setInfo(null);
                          setStep("form");
                        }}
                      >
                        Back to log in
                      </button>
                    </p>
                  </form>
                ) : (
                  <>
                    <FormError message={formError} />
                    <Link className={styles.signinLink} href="/login">
                      Back to log in
                    </Link>
                    <p className={styles.foot}>
                      No email? Check spam, or
                      <button
                        type="button"
                        className={styles.textBtn}
                        onClick={() => {
                          setErrors({});
                          setFormError(null);
                          setInfo(null);
                          setStep("forgot");
                        }}
                      >
                        try again
                      </button>
                    </p>
                  </>
                )}
              </motion.div>
            ) : isLogin ? (
              <motion.form
                key="login"
                onSubmit={onLogin}
                noValidate
                {...stepAnim}
                transition={stepTransition}
              >
                <h1 className={styles.title}>Log in</h1>
                <p className={styles.sub}>Welcome back.</p>

                <div className={styles.field}>
                  <label htmlFor="auth-id">Email or username</label>
                  <input
                    id="auth-id"
                    type="text"
                    placeholder="you@example.com"
                    autoComplete="username"
                    value={identifier}
                    onChange={(e) => setIdentifier(e.target.value)}
                    aria-invalid={!!errors.identifier}
                    className={errors.identifier ? styles.err : undefined}
                  />
                </div>
                {errors.identifier && (
                  <p className={styles.msg}>{errors.identifier}</p>
                )}

                <div className={styles.field}>
                  <label htmlFor="auth-pass">Password</label>
                  <input
                    id="auth-pass"
                    type={showPassword ? "text" : "password"}
                    placeholder="Your password"
                    autoComplete="current-password"
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    aria-invalid={!!errors.password}
                    className={errors.password ? styles.err : undefined}
                  />
                  {passwordEye()}
                </div>
                {errors.password && (
                  <p className={styles.msg}>{errors.password}</p>
                )}

                <button
                  type="button"
                  className={styles.reset}
                  onClick={showForgot}
                >
                  Reset password
                </button>

                {captchaRequired && captchaSiteKey && (
                  <TurnstileWidget
                    key={captchaNonce}
                    siteKey={captchaSiteKey}
                    onVerify={setCaptchaToken}
                    onExpire={() => setCaptchaToken(null)}
                  />
                )}

                <FormError message={formError} />

                <button className={styles.signin} type="submit" disabled={busy}>
                  {busy && <BusySpinner />}
                  {busy ? "Continuing…" : "Continue"}
                </button>
              </motion.form>
            ) : (
              <motion.form
                key="register"
                onSubmit={onRegister}
                noValidate
                {...stepAnim}
                transition={stepTransition}
              >
                <h1 className={styles.title}>Sign up</h1>
                <p className={styles.sub}>One account for news and keys.</p>

                <div className={styles.field}>
                  <label htmlFor="auth-email">Email address</label>
                  <input
                    id="auth-email"
                    type="email"
                    placeholder="you@example.com"
                    autoComplete="email"
                    value={email}
                    onChange={(e) => setEmail(e.target.value)}
                    aria-invalid={!!errors.email}
                    className={errors.email ? styles.err : undefined}
                  />
                </div>
                {errors.email && <p className={styles.msg}>{errors.email}</p>}

                <div className={styles.field}>
                  <label htmlFor="auth-username">
                    Username <span className={styles.opt}>(optional)</span>
                  </label>
                  <input
                    id="auth-username"
                    type="text"
                    placeholder="yourname"
                    autoComplete="username"
                    value={username}
                    onChange={(e) => setUsername(e.target.value)}
                    aria-invalid={!!errors.username}
                    className={errors.username ? styles.err : undefined}
                  />
                </div>
                {errors.username && (
                  <p className={styles.msg}>{errors.username}</p>
                )}

                <div className={styles.field}>
                  <label htmlFor="auth-newpass">Password</label>
                  <input
                    id="auth-newpass"
                    type={showPassword ? "text" : "password"}
                    placeholder="Min 10 characters"
                    autoComplete="new-password"
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    aria-invalid={!!errors.password}
                    className={errors.password ? styles.err : undefined}
                  />
                  {passwordEye()}
                </div>
                {errors.password && (
                  <p className={styles.msg}>{errors.password}</p>
                )}

                <FormError message={formError} />

                <button className={styles.signin} type="submit" disabled={busy}>
                  {busy && <BusySpinner />}
                  {busy ? "Creating…" : "Sign up"}
                </button>
              </motion.form>
            )}
          </AnimatePresence>
        </div>
      </section>
    </motion.div>
  );
}
