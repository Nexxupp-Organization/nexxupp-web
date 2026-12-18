"use client";

import Link from "next/link";
import { motion } from "framer-motion";
import { localizePath } from "@/features/i18n/paths";
import { useLocale } from "@/features/i18n/useLocale";
import styles from "./ModeSelector.module.css";

const MotionLink = motion.create(Link);

interface ModeSelectorProps {
  modes: string[];
  value: number;
  onChange?: (index: number) => void;
  /** Optional per-mode hrefs. When provided, each mode renders as a link. */
  hrefs?: string[];
  /** Accessible name for the group. */
  label?: string;
  /** Shared-layout id for the active disc. */
  layoutId?: string;
}

export default function ModeSelector({
  modes,
  value,
  onChange,
  hrefs,
  label = "API type",
  layoutId = "api-mode-disc",
}: ModeSelectorProps) {
  const { locale } = useLocale();
  return (
    <div className={styles.pill} role="group" aria-label={label}>
      {modes.map((mode, i) => {
        const content = (
          <>
            {i === value && (
              <motion.span
                className={styles.circle}
                layoutId={layoutId}
                transition={{ type: "spring", stiffness: 400, damping: 40 }}
              />
            )}
            <span className={styles.modeLabel}>{mode}</span>
          </>
        );

        const animation = {
          initial: false,
          animate: { color: i === value ? "#fff" : "#b5b5b5" },
          transition: { duration: 0.15 },
        };

        if (hrefs?.[i]) {
          return (
            <MotionLink
              key={mode}
              href={localizePath(locale, hrefs[i])}
              className={styles.modeBtn}
              aria-current={i === value ? "page" : undefined}
              {...animation}
            >
              {content}
            </MotionLink>
          );
        }

        return (
          <motion.button
            key={mode}
            type="button"
            className={styles.modeBtn}
            aria-pressed={i === value}
            onClick={() => onChange?.(i)}
            {...animation}
          >
            {content}
          </motion.button>
        );
      })}
    </div>
  );
}
