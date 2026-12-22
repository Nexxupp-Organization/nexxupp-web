"use client";

import { useState } from "react";
import { motion, useReducedMotion } from "framer-motion";
import LocalizedLink from "@/features/i18n/LocalizedLink";
import { localizedNewsTag } from "@/features/i18n/tags";
import { useLocale } from "@/features/i18n/useLocale";
import type { NewsPostSummary } from "@/features/news/types";
import styles from "./NewsCard.module.css";

// Every post without a cover gets a stable gradient picked from its id,
// so the square tile never renders as a flat empty box.
const GRADIENTS = [
  "linear-gradient(135deg, #d9d2c5, #3a342c 55%, #000)",
  "radial-gradient(circle at 50% 50%, #14532d, #020805 75%)",
  "linear-gradient(135deg, #1a1233, #080510 70%)",
  "linear-gradient(135deg, #0c1a2e, #02060a 70%)",
  "linear-gradient(135deg, #2b1608, #0a0502 70%)",
  "linear-gradient(135deg, #2a0f24, #0a0309 70%)",
];

export function gradientFor(id: string): string {
  let h = 0;
  for (let i = 0; i < id.length; i++) h = (h * 31 + id.charCodeAt(i)) >>> 0;
  return GRADIENTS[h % GRADIENTS.length];
}

const DATE_FORMATS: Record<string, Intl.DateTimeFormat> = {
  en: new Intl.DateTimeFormat("en-US", {
    month: "short",
    day: "numeric",
    year: "numeric",
  }),
  ja: new Intl.DateTimeFormat("ja-JP", {
    month: "short",
    day: "numeric",
    year: "numeric",
  }),
  "zh-CN": new Intl.DateTimeFormat("zh-CN", {
    month: "short",
    day: "numeric",
    year: "numeric",
  }),
  ko: new Intl.DateTimeFormat("ko-KR", {
    month: "short",
    day: "numeric",
    year: "numeric",
  }),
  "pt-BR": new Intl.DateTimeFormat("pt-BR", {
    day: "numeric",
    month: "short",
    year: "numeric",
  }),
  de: new Intl.DateTimeFormat("de-DE", {
    day: "numeric",
    month: "short",
    year: "numeric",
  }),
  fr: new Intl.DateTimeFormat("fr-FR", {
    day: "numeric",
    month: "short",
    year: "numeric",
  }),
  es: new Intl.DateTimeFormat("es-ES", {
    day: "numeric",
    month: "short",
    year: "numeric",
  }),
};

export function postedOn(post: NewsPostSummary, locale = "en"): string {
  const raw = post.published_at ?? post.created_at;
  const date = new Date(raw);
  if (Number.isNaN(date.getTime())) return "";
  const format = DATE_FORMATS[locale] ?? DATE_FORMATS.en;
  return format.format(date);
}

/** Square-image news card: cover (or gradient), title, date. */
export default function NewsCard({ post }: { post: NewsPostSummary }) {
  const { locale } = useLocale();
  const [hovered, setHovered] = useState(false);
  const reduce = useReducedMotion();
  const gradient = gradientFor(post.id);
  return (
    <div
      className={styles.cardWrap}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      onFocus={() => setHovered(true)}
      onBlur={() => setHovered(false)}
    >
      <LocalizedLink href={`/news/${post.slug}`} className={styles.card}>
        <div className={styles.thumb}>
          <motion.div
            className={styles.thumbInner}
            style={{
              backgroundImage: post.cover_image
                ? `url("${post.cover_image}"), ${gradient}`
                : gradient,
            }}
            animate={{ scale: hovered && !reduce ? 1.04 : 1 }}
            transition={{ duration: 0.4, ease: "easeOut" }}
          />
        </div>
        <h3 className={styles.title}>{post.title}</h3>
        <div className={styles.meta}>
          {post.tag?.name && (
            <span className={styles.tag}>
              {localizedNewsTag(post.tag, locale)}
            </span>
          )}
          <span className={styles.date}>{postedOn(post, locale)}</span>
        </div>
      </LocalizedLink>
    </div>
  );
}

/** Matching loading placeholder. */
export function NewsCardSkeleton({ pulse = true }: { pulse?: boolean }) {
  const reduce = useReducedMotion();
  return (
    <motion.div
      className={styles.skCard}
      aria-hidden="true"
      initial={false}
      animate={pulse && !reduce ? { opacity: [0.45, 0.9, 0.45] } : undefined}
      transition={{ duration: 1.6, ease: "easeInOut", repeat: Infinity }}
    >
      <span className={styles.skThumb} />
      <span className={styles.skTitle} />
      <span className={styles.skMeta}>
        <span className={styles.skDate} />
        <span className={styles.skTag} />
      </span>
    </motion.div>
  );
}
