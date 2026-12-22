"use client";

import { useEffect, useId, useRef, useState, useSyncExternalStore } from "react";
import { createPortal } from "react-dom";
import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import { usePathname, useRouter } from "next/navigation";
import { LOCALES } from "@/features/i18n/locales";
import { localizePath, stripLocalePrefix } from "@/features/i18n/paths";
import { useLocale } from "@/features/i18n/useLocale";
import styles from "./LanguageSelector.module.css";

interface LanguageSelectorProps {
  /** Render the option list as a floating popup on `document.body` (mobile nav). */
  portal?: boolean;
  /** Called after a language is chosen, e.g. to close the parent menu. */
  onSelect?: () => void;
}

interface PortalPosition {
  left: number;
  top?: number;
  bottom?: number;
  width: number;
  maxHeight: number;
}

const PORTAL_WIDTH = 220;
const VIEWPORT_MARGIN = 8;
const TRIGGER_GAP = 8;
const PORTAL_MAX_HEIGHT = 360;
const emptySubscribe = () => () => {};

function computePortalPosition(
  trigger: HTMLButtonElement | null
): PortalPosition {
  const viewportWidth = window.innerWidth;
  const viewportHeight = window.innerHeight;
  const width = Math.max(
    0,
    Math.min(PORTAL_WIDTH, viewportWidth - VIEWPORT_MARGIN * 2)
  );

  if (!trigger) {
    const maxHeight = Math.min(
      PORTAL_MAX_HEIGHT,
      viewportHeight - VIEWPORT_MARGIN * 2
    );
    return { left: VIEWPORT_MARGIN, top: VIEWPORT_MARGIN, width, maxHeight };
  }

  const rect = trigger.getBoundingClientRect();
  const left = Math.min(
    Math.max(VIEWPORT_MARGIN, rect.left),
    Math.max(VIEWPORT_MARGIN, viewportWidth - width - VIEWPORT_MARGIN)
  );
  // Space available on each side, keeping the popup inside the viewport and
  // clear of the trigger.
  const spaceBelow =
    viewportHeight - rect.bottom - TRIGGER_GAP - VIEWPORT_MARGIN;
  const spaceAbove = rect.top - TRIGGER_GAP - VIEWPORT_MARGIN;
  const available = Math.max(0, spaceBelow, spaceAbove);
  const maxHeight = Math.min(PORTAL_MAX_HEIGHT, available);
  const openBelow = spaceBelow >= spaceAbove;

  return openBelow
    ? {
        left,
        top: Math.min(
          rect.bottom + TRIGGER_GAP,
          viewportHeight - maxHeight - VIEWPORT_MARGIN
        ),
        width,
        maxHeight,
      }
    : {
        left,
        bottom: Math.min(
          viewportHeight - rect.top + TRIGGER_GAP,
          viewportHeight - maxHeight - VIEWPORT_MARGIN
        ),
        width,
        maxHeight,
      };
}

export default function LanguageSelector({
  portal = false,
  onSelect,
}: LanguageSelectorProps = {}) {
  const { locale, setLocale } = useLocale();
  const pathname = usePathname();
  const router = useRouter();
  const reduce = useReducedMotion();
  const [open, setOpen] = useState(false);
  const mounted = useSyncExternalStore(
    emptySubscribe,
    () => true,
    () => false
  );
  const [portalPos, setPortalPos] = useState<PortalPosition | null>(null);
  const rootRef = useRef<HTMLDivElement>(null);
  const triggerRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLDivElement>(null);
  const menuId = useId();
  const current = LOCALES.find((item) => item.code === locale) ?? LOCALES[0];

  useEffect(() => {
    if (!open) return;
    function onPointerDown(event: MouseEvent) {
      const target = event.target as Node;
      if (rootRef.current?.contains(target)) return;
      if (menuRef.current?.contains(target)) return;
      setOpen(false);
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

  // Keep the floating popup anchored to its trigger, and dismiss it if the
  // surrounding nav panel scrolls out from under it.
  useEffect(() => {
    if (!open || !portal) return;
    function onResize() {
      setPortalPos(computePortalPosition(triggerRef.current));
    }
    function onViewportChange() {
      setPortalPos(computePortalPosition(triggerRef.current));
    }
    function onScroll(event: Event) {
      if (menuRef.current?.contains(event.target as Node)) return;
      setOpen(false);
    }
    window.addEventListener("resize", onResize);
    window.addEventListener("orientationchange", onResize);
    window.visualViewport?.addEventListener("resize", onViewportChange);
    window.addEventListener("scroll", onScroll, true);
    return () => {
      window.removeEventListener("resize", onResize);
      window.removeEventListener("orientationchange", onResize);
      window.visualViewport?.removeEventListener("resize", onViewportChange);
      window.removeEventListener("scroll", onScroll, true);
    };
  }, [open, portal]);

  function toggleOpen() {
    if (!open && portal) setPortalPos(computePortalPosition(triggerRef.current));
    setOpen((value) => !value);
  }

  function choose(code: (typeof LOCALES)[number]["code"]) {
    setOpen(false);
    if (code === locale) {
      onSelect?.();
      return;
    }
    setLocale(code);
    // Navigate to the same page under the selected locale's URL prefix.
    const rest = stripLocalePrefix(pathname ?? "/").pathname;
    const suffix = window.location.search + window.location.hash;
    router.push(localizePath(code, rest) + suffix);
    onSelect?.();
  }

  const panel = (
    <AnimatePresence>
      {open && (
        <motion.div
          ref={menuRef}
          id={menuId}
          className={`${styles.menu} ${portal ? styles.menuPortal : ""}`}
          data-language-popup={portal ? "" : undefined}
          style={portal ? portalPos ?? undefined : undefined}
          role="listbox"
          aria-label={
            locale === "ja"
              ? "言語"
              : locale === "zh-CN"
                ? "语言"
                : locale === "ko"
                  ? "언어"
                  : locale === "hi"
                    ? "भाषा"
                    : locale === "pt-BR"
                      ? "Idioma"
                      : locale === "de"
                        ? "Sprache"
                        : locale === "fr"
                          ? "Langue"
                          : locale === "es"
                            ? "Idioma"
                            : "Language"
          }
          initial={reduce ? false : { opacity: 0, y: 6, scale: 0.98 }}
          animate={{ opacity: 1, y: 0, scale: 1 }}
          exit={reduce ? undefined : { opacity: 0, y: 6, scale: 0.98 }}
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
  );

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
            : locale === "zh-CN"
              ? `更改语言，当前：${current.label}`
              : locale === "ko"
                ? `언어 변경, 현재: ${current.label}`
                : locale === "hi"
                  ? `भाषा बदलें, वर्तमान: ${current.label}`
                  : locale === "pt-BR"
                    ? `Alterar idioma, atual: ${current.label}`
                    : locale === "de"
                      ? `Sprache ändern, aktuell: ${current.label}`
                      : locale === "fr"
                        ? `Changer de langue, actuelle : ${current.label}`
                        : locale === "es"
                          ? `Cambiar idioma, actual: ${current.label}`
                          : `Change language, current: ${current.label}`
        }
        onClick={toggleOpen}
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

      {portal ? (mounted ? createPortal(panel, document.body) : null) : panel}
    </div>
  );
}
