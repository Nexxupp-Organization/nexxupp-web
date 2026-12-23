"use client";

import { useEffect, type ReactNode } from "react";
import { AnimatePresence, motion } from "framer-motion";
import { useLocale } from "@/features/i18n/useLocale";
import styles from "./ZoomModal.module.css";

interface ZoomModalProps {
  open: boolean;
  onClose: () => void;
  label: string;
  children: ReactNode;
}

/**
 * Fullscreen zoom overlay: backdrop click, X button, or Escape closes it.
 * Body scroll is locked while open. All animation via Framer Motion.
 */
export default function ZoomModal({
  open,
  onClose,
  label,
  children,
}: ZoomModalProps) {
  const { locale } = useLocale();
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    document.addEventListener("keydown", onKey);
    const prev = document.body.style.overflow;
    document.body.style.overflow = "hidden";
    return () => {
      document.removeEventListener("keydown", onKey);
      document.body.style.overflow = prev;
    };
  }, [open, onClose]);

  return (
    <AnimatePresence>
      {open && (
        <motion.div
          className={styles.overlay}
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          exit={{ opacity: 0 }}
          transition={{ duration: 0.2, ease: "easeOut" }}
          onClick={onClose}
          role="dialog"
          aria-modal="true"
          aria-label={label}
        >
          <motion.div
            className={styles.panel}
            initial={{ opacity: 0, scale: 0.96 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.96 }}
            transition={{ duration: 0.25, ease: "easeOut" }}
            onClick={(e) => e.stopPropagation()}
          >
            <motion.button
              type="button"
              className={styles.close}
              onClick={onClose}
              aria-label={
                locale === "ja"
                  ? "ズーム表示を閉じる"
                  : locale === "zh-CN"
                    ? "关闭缩放视图"
                    : locale === "ko"
                      ? "확대 보기 닫기"
                      : locale === "hi"
                        ? "ज़ूम व्यू बंद करें"
                        : locale === "pt-BR"
                          ? "Fechar visualização ampliada"
                          : locale === "de"
                            ? "Vergrößerte Ansicht schließen"
                            : locale === "fr"
                              ? "Fermer la vue agrandie"
                              : locale === "es"
                                ? "Cerrar vista ampliada"
                                : "Close zoomed view"
              }
              whileHover={{ backgroundColor: "#1c1c1c", color: "#fff" }}
              whileTap={{ scale: 0.94 }}
            >
              <svg
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                aria-hidden="true"
              >
                <path d="M6 6l12 12M18 6L6 18" />
              </svg>
            </motion.button>
            <div className={styles.content}>{children}</div>
          </motion.div>
        </motion.div>
      )}
    </AnimatePresence>
  );
}
