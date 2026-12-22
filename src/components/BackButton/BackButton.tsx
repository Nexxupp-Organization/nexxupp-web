"use client";

import { motion } from "framer-motion";
import { useRouter } from "next/navigation";
import { localizePath } from "@/features/i18n/paths";
import { useLocale } from "@/features/i18n/useLocale";
import styles from "./BackButton.module.css";

/** Returns to the previous page, falling back to the home page on a cold load. */
export default function BackButton() {
  const router = useRouter();
  const { locale } = useLocale();

  const goBack = () => {
    // A direct visit (new tab, bookmark, search result) has no history to
    // return to, so `back()` would leave the site.
    if (window.history.length > 1) router.back();
    else router.push(localizePath(locale, "/"));
  };

  return (
    <motion.button
      type="button"
      className={styles.button}
      onClick={goBack}
      whileHover={{ scale: 1.03 }}
      whileTap={{ scale: 0.97 }}
    >
      <svg
        viewBox="0 0 12 12"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.4"
        aria-hidden="true"
      >
        <path d="M10 6H2M5.5 2.5L2 6l3.5 3.5" />
      </svg>
      {locale === "ko"
        ? "뒤로 가기"
        : locale === "hi"
          ? "वापस जाएँ"
          : locale === "pt-BR"
            ? "Voltar"
            : locale === "de"
              ? "Zurück"
              : locale === "fr"
                ? "Retour"
                : locale === "es"
                  ? "Volver"
                  : "Go back"}
    </motion.button>
  );
}
