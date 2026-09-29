"use client";

import { useEffect, useRef } from "react";
import styles from "./AuthPage.module.css";

interface TurnstileApi {
  render: (
    el: HTMLElement,
    opts: {
      sitekey: string;
      theme?: string;
      callback?: (token: string) => void;
      "expired-callback"?: () => void;
      "error-callback"?: () => void;
    }
  ) => string;
  remove: (id: string) => void;
}

declare global {
  interface Window {
    turnstile?: TurnstileApi;
  }
}

/**
 * Cloudflare Turnstile widget (dark, matching the app shell). Loads the vendor script on demand,
 * renders once per mount — bump `nonce` to force a fresh widget
 * (e.g. after an "Invalid CAPTCHA" rejection).
 */
export default function TurnstileWidget({
  siteKey,
  onVerify,
  onExpire,
}: {
  siteKey: string;
  onVerify: (token: string) => void;
  onExpire: () => void;
}) {
  const ref = useRef<HTMLDivElement>(null);
  const verifyRef = useRef(onVerify);
  const expireRef = useRef(onExpire);

  useEffect(() => {
    verifyRef.current = onVerify;
    expireRef.current = onExpire;
  });

  useEffect(() => {
    let cancelled = false;
    let widgetId: string | null = null;

    function render() {
      if (cancelled || !ref.current || !window.turnstile || widgetId) return;
      widgetId = window.turnstile.render(ref.current, {
        sitekey: siteKey,
        theme: "dark",
        callback: (token) => verifyRef.current(token),
        "expired-callback": () => expireRef.current(),
        "error-callback": () => expireRef.current(),
      });
    }

    if (window.turnstile) {
      render();
    } else {
      const script = document.createElement("script");
      script.src = "https://challenges.cloudflare.com/turnstile/v0/api.js";
      script.async = true;
      script.defer = true;
      script.onload = render;
      document.head.appendChild(script);
    }

    return () => {
      cancelled = true;
      try {
        if (widgetId) window.turnstile?.remove(widgetId);
      } catch {
        // Widget already gone — nothing to clean up.
      }
    };
    // Remounts (via parent `key`) render a fresh widget.
  }, [siteKey]);

  return <div ref={ref} className={styles.captcha} />;
}
