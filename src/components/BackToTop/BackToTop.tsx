"use client";

import { useEffect, useState } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { useLocale } from "@/features/i18n/useLocale";
import styles from "./BackToTop.module.css";

// Appears once the page is scrolled past the first screen's worth of content.
const SHOW_AFTER = 400;

/**
 * Floating "back to top" control, pinned to the right edge on every page.
 * Mounted in the root layout so it is always available.
 */
export default function BackToTop() {
  const { locale } = useLocale();
  const [visible, setVisible] = useState(false);

  useEffect(() => {
    const onScroll = () => setVisible(window.scrollY > SHOW_AFTER);
    // Run once so a restored scroll position (reload, back nav) starts right.
    onScroll();
    window.addEventListener("scroll", onScroll, { passive: true });
    return () => window.removeEventListener("scroll", onScroll);
  }, []);

  const toTop = () => {
    const reduce = window.matchMedia(
      "(prefers-reduced-motion: reduce)"
    ).matches;
    window.scrollTo({ top: 0, behavior: reduce ? "auto" : "smooth" });
  };

  return (
    <AnimatePresence>
      {visible && (
        <motion.button
          type="button"
          className={styles.button}
          aria-label={
            locale === "ko"
              ? "맨 위로"
              : locale === "hi"
                ? "ऊपर जाएँ"
                : locale === "pt-BR"
                  ? "Voltar ao topo"
                  : locale === "de"
                    ? "Nach oben"
                    : locale === "fr"
                      ? "Retour en haut"
                      : locale === "es"
                        ? "Volver arriba"
                        : "Back to top"
          }
          onClick={toTop}
          initial={{ opacity: 0, y: 12 }}
          animate={{ opacity: 1, y: 0 }}
          exit={{ opacity: 0, y: 12 }}
          transition={{ duration: 0.2, ease: "easeOut" }}
          whileHover={{ scale: 1.06 }}
          whileTap={{ scale: 0.94 }}
        >
          <svg
            viewBox="0 0 12 12"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.4"
            aria-hidden="true"
          >
            <path d="M6 10V2M2.5 5.5L6 2l3.5 3.5" />
          </svg>
        </motion.button>
      )}
    </AnimatePresence>
  );
}
