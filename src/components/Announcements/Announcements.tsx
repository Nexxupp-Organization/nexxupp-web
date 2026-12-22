"use client";

import { useEffect, useId, useState } from "react";
import { motion, useReducedMotion } from "framer-motion";
import LocalizedLink from "@/features/i18n/LocalizedLink";
import { getNewsPostsByTag } from "@/features/news/api";
import { localizedNewsTag } from "@/features/i18n/tags";
import { useLocale } from "@/features/i18n/useLocale";
import type { NewsPostSummary } from "@/features/news/types";
import { gradientFor, postedOn } from "@/components/NewsCard/NewsCard";
import styles from "./Announcements.module.css";

/** Tag slug shown by this section. */
const TAG = "announcement";
/** Cards per row × rows. */
const COUNT = 6;

/**
 * Announcements section — horizontal cards (square thumbnail + title/meta)
 * laid out two per row, as the reference design defines it. Hover motion is
 * Framer Motion (image zoom/brighten, title fade), matching NewsCard.
 */
function AnnouncementCard({ post }: { post: NewsPostSummary }) {
  const { locale } = useLocale();
  const [hovered, setHovered] = useState(false);
  const reduce = useReducedMotion();
  const gradient = gradientFor(post.id);
  const active = hovered && !reduce;

  return (
    <LocalizedLink
      href={`/news/${post.slug}`}
      className={styles.card}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      onFocus={() => setHovered(true)}
      onBlur={() => setHovered(false)}
    >
      <div className={styles.thumb}>
        <motion.div
          className={styles.thumbInner}
          style={{
            backgroundImage: post.cover_image
              ? `url("${post.cover_image}"), ${gradient}`
              : gradient,
          }}
          animate={{
            scale: active ? 1.03 : 1,
            filter: active ? "brightness(1.08)" : "brightness(1)",
          }}
          transition={{ duration: 0.35, ease: "easeOut" }}
        />
        <span className={styles.grain} aria-hidden="true" />
      </div>
      <div className={styles.info}>
        <motion.h3
          className={styles.title}
          animate={{ opacity: active ? 0.75 : 1 }}
          transition={{ duration: 0.2 }}
        >
          {post.title}
        </motion.h3>
        <div className={styles.meta}>
          {post.tag?.name && (
            <span className={styles.tag}>
              {localizedNewsTag(post.tag, locale)}
            </span>
          )}
          <span className={styles.date}>{postedOn(post, locale)}</span>
        </div>
      </div>
    </LocalizedLink>
  );
}

/** Matching loading placeholder — thumbnail box plus text bars. */
function AnnouncementSkeleton({ pulse = true }: { pulse?: boolean }) {
  const reduce = useReducedMotion();
  return (
    <motion.div
      className={styles.card}
      aria-hidden="true"
      initial={false}
      animate={pulse && !reduce ? { opacity: [0.45, 0.9, 0.45] } : undefined}
      transition={{ duration: 1.6, ease: "easeInOut", repeat: Infinity }}
    >
      <span className={styles.skThumb} />
      <span className={styles.info}>
        <span className={styles.skTitle} />
        <span className={styles.skTitleShort} />
        <span className={styles.skMeta}>
          <span className={styles.skTag} />
          <span className={styles.skDate} />
        </span>
      </span>
    </motion.div>
  );
}

interface AnnouncementsProps {
  /** Drop the top padding when the section follows another one. */
  flushTop?: boolean;
}

export default function Announcements({ flushTop = false }: AnnouncementsProps) {
  const { locale } = useLocale();
  const [result, setResult] = useState<{
    locale: string;
    posts: NewsPostSummary[];
  } | null>(null);
  const headingId = useId();

  useEffect(() => {
    let cancelled = false;
    getNewsPostsByTag(TAG, { per_page: COUNT, locale })
      .then((res) => {
        if (!cancelled) setResult({ locale, posts: res.posts });
      })
      .catch(() => {
        if (!cancelled) setResult({ locale, posts: [] });
      });
    return () => {
      cancelled = true;
    };
  }, [locale]);

  // Same convention as the other home sections: never render an empty block —
  // keep the skeleton grid while there is no content to show.
  const posts = result && result.locale === locale ? result.posts : null;
  const visiblePosts = posts && posts.length > 0 ? posts : null;

  return (
    <section
      className={`${styles.section} ${flushTop ? styles.flushTop : ""}`}
      aria-labelledby={headingId}
    >
      <header className={styles.head}>
        <h2 id={headingId} className={styles.heading}>
          {locale === "ja"
            ? "お知らせ"
            : locale === "zh-CN"
              ? "公告"
              : locale === "ko"
                ? "공지사항"
                : locale === "hi"
                  ? "घोषणाएँ"
                  : locale === "pt-BR"
                    ? "Anúncios"
                    : locale === "de"
                      ? "Ankündigungen"
                      : locale === "fr"
                        ? "Annonces"
                        : locale === "es"
                          ? "Anuncios"
                          : "Announcements"}
        </h2>
        <LocalizedLink href={`/news?tag=${TAG}`} className={styles.viewAll}>
          {locale === "ja"
            ? "すべて見る"
            : locale === "zh-CN"
              ? "查看全部"
              : locale === "ko"
                ? "전체 보기"
                : locale === "hi"
                  ? "सभी देखें"
                  : locale === "pt-BR"
                    ? "Ver todas"
                    : locale === "de"
                      ? "Alle ansehen"
                      : locale === "fr"
                        ? "Tout voir"
                        : locale === "es"
                          ? "Ver todo"
                          : "View all"}
        </LocalizedLink>
      </header>
      <div className={styles.grid}>
        {visiblePosts === null
          ? Array.from({ length: COUNT }).map((_, i) => (
              <AnnouncementSkeleton key={i} pulse={false} />
            ))
          : visiblePosts.map((post) => (
              <AnnouncementCard key={post.id} post={post} />
            ))}
      </div>
    </section>
  );
}
