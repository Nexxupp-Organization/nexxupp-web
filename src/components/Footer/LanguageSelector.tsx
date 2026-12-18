"use client";

import { useEffect, useId, useRef, useState } from "react";
import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import { usePathname, useRouter } from "next/navigation";
import { LOCALES } from "@/features/i18n/locales";
import { localizePath, stripLocalePrefix } from "@/features/i18n/paths";
import { useLocale } from "@/features/i18n/useLocale";
import styles from "./LanguageSelector.module.css";

export default function LanguageSelector() {
  const { locale, setLocale } = useLocale();
  const pathname = usePathname();
  const router = useRouter();
  const reduce = useReducedMotion();
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const menuId = useId();
  const current = LOCALES.find((item) => item.code === locale) ?? LOCALES[0];

  useEffect(() => {
    if (!open) return;
    function onPointerDown(event: MouseEvent) {
      if (rootRef.current && !rootRef.current.contains(event.target as Node)) {
        setOpen(false);
      }
    }
    function onKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        setOpen(false);
        triggerRef.current?.focus();
      }
    }
    document.addEventListener("mousedown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("mousedown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, [open]);

  function choose(code: (typeof LOCALES)[number]["code"]) {
    setOpen(false);
    if (code === locale) return;
    setLocale(code);
    // Navigate to the same page under the selected locale's URL prefix.
    const rest = stripLocalePrefix(pathname ?? "/").pathname;
    const suffix = window.location.search + window.location.hash;
    router.push(localizePath(code, rest) + suffix);
  }

  return (
    <div className={styles.root} ref={rootRef}>
      <motion.button
        ref={triggerRef}
        type="button"
        className={styles.trigger}
        aria-haspopup="listbox"
        aria-expanded={open}
        aria-controls={open ? menuId : undefined}
        aria-label={
          locale === "ja"
            ? `言語を変更、現在: ${current.label}`
            : `Change language, current: ${current.label}`
        }
        onClick={() => setOpen((value) => !value)}
        whileHover={reduce ? undefined : { backgroundColor: "#151515" }}
        whileTap={reduce ? undefined : { scale: 0.98 }}
        transition={{ duration: 0.15, ease: "easeOut" }}
      >
        <svg
          className={styles.globe}
          viewBox="0 0 16 16"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.2"
          aria-hidden="true"
        >
          <circle cx="8" cy="8" r="6.25" />
          <path d="M1.75 8h12.5M8 1.75c1.7 1.9 2.5 4 2.5 6.25S9.7 12.35 8 14.25M8 1.75C6.3 3.65 5.5 5.75 5.5 8s.8 4.35 2.5 6.25" />
        </svg>
        <span className={styles.label}>{current.label}</span>
        <motion.svg
          className={styles.chevron}
          viewBox="0 0 10 10"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
          aria-hidden="true"
          animate={{ rotate: open ? 180 : 0 }}
          transition={{ duration: reduce ? 0 : 0.18, ease: "easeOut" }}
        >
          <path d="M2 3.5L5 6.5l3-3" />
        </motion.svg>
      </motion.button>

      <AnimatePresence>
        {open && (
          <motion.div
            id={menuId}
            className={styles.menu}
            role="listbox"
            aria-label={locale === "ja" ? "言語" : "Language"}
            initial={reduce ? false : { opacity: 0, y: 6, scale: 0.98 }}
            animate={{ opacity: 1, y: 0, scale: 1 }}
            exit={
              reduce ? undefined : { opacity: 0, y: 6, scale: 0.98 }
            }
            transition={{ duration: 0.16, ease: "easeOut" }}
          >
            {LOCALES.map((item) => {
              const selected = item.code === locale;
              return (
                <motion.button
                  key={item.code}
                  type="button"
                  role="option"
                  aria-selected={selected}
                  className={styles.option}
                  data-selected={selected ? "true" : undefined}
                  onClick={() => choose(item.code)}
                  whileHover={reduce ? undefined : { backgroundColor: "#1a1a1a" }}
                  transition={{ duration: 0.12, ease: "easeOut" }}
                >
                  <span className={styles.optionLabel}>{item.label}</span>
                  {selected ? (
                    <svg
                      className={styles.check}
                      viewBox="0 0 12 12"
                      fill="none"
                      stroke="currentColor"
                      strokeWidth="1.4"
                      aria-hidden="true"
                    >
                      <path d="M2.25 6.25L4.75 8.75L9.75 3.5" />
                    </svg>
                  ) : (
                    <span className={styles.code}>{item.code}</span>
                  )}
                </motion.button>
              );
            })}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
