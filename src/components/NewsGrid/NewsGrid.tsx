"use client";

import { useEffect, useState } from "react";
import { motion, useReducedMotion } from "framer-motion";
import LocalizedLink from "@/features/i18n/LocalizedLink";
import { getHomeNews, getNewsPosts } from "@/features/news/api";
import { localizedNewsTag } from "@/features/i18n/tags";
import { useLocale } from "@/features/i18n/useLocale";
import type { HomeNewsShelf, NewsPostSummary } from "@/features/news/types";
import NewsCard, {
  NewsCardSkeleton,
  gradientFor,
  postedOn,
} from "@/components/NewsCard/NewsCard";
import NewsFeatureSkeleton from "@/components/NewsFeatureSkeleton/NewsFeatureSkeleton";
import styles from "./NewsGrid.module.css";

/**
 * Homepage news grid, driven by the backend 6-slot shelf
 * (`GET /news/home`): slot 1 is the sticky feature card,
 * slots 2–6 are the scrolling cards.
 */
function bySlot(shelf: HomeNewsShelf | null, slot: number): NewsPostSummary | null {
  return shelf?.slots.find((s) => s.slot === slot)?.post ?? null;
}

/** Large feature card: cover (or gradient), title, tag, date. */
function FeatureCard({ post }: { post: NewsPostSummary }) {
  const { locale } = useLocale();
  const [hovered, setHovered] = useState(false);
  const reduce = useReducedMotion();
  const gradient = gradientFor(post.id);

  return (
    <div
      className={styles.main}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      onFocus={() => setHovered(true)}
      onBlur={() => setHovered(false)}
    >
      <LocalizedLink href={`/news/${post.slug}`} className={styles.feature}>
        <div className={styles.featureThumb}>
          <motion.div
            className={styles.featureMedia}
            style={{
              backgroundImage: post.cover_image
                ? `url("${post.cover_image}"), ${gradient}`
                : gradient,
            }}
            animate={{ scale: hovered && !reduce ? 1.04 : 1 }}
            transition={{ duration: 0.4, ease: "easeOut" }}
          />
        </div>
        <div className={styles.featureBody}>
          <h2 className={styles.featureTitle}>{post.title}</h2>
          <div className={styles.featureMeta}>
            {post.tag?.name && (
              <span className={styles.featureTag}>
                {localizedNewsTag(post.tag, locale)}
              </span>
            )}
            <span>{postedOn(post, locale)}</span>
          </div>
        </div>
      </LocalizedLink>
    </div>
  );
}

export default function NewsGrid() {
  const { locale } = useLocale();
  const [result, setResult] = useState<{
    locale: string;
    shelf: HomeNewsShelf;
  } | null>(null);
  const shelf = result && result.locale === locale ? result.shelf : null;

  useEffect(() => {
    let cancelled = false;

    async function load() {
      try {
        const home = await getHomeNews({ locale });
        if (cancelled) return;

        const missing = home.slots.filter((s) => !s.post).length;
        if (missing === 0) {
          setResult({ locale, shelf: home });
          return;
        }

        // The home shelf only auto-fills posts that have a cover image. When
        // there are fewer than six cover posts, fill the remaining slots with
        // the latest published posts so the section is not left empty.
        try {
          const latest = await getNewsPosts({ per_page: 6, locale });
          if (cancelled) return;
          const used = new Set(
            home.slots
              .map((s) => s.post?.id)
              .filter((id): id is string => Boolean(id))
          );
          const fillers = latest.posts
            .filter((p) => !used.has(p.id))
            .slice(0, missing);
          let next = 0;
          const slots = home.slots.map((s) =>
            s.post ? s : { ...s, post: fillers[next++] ?? null }
          );
          setResult({ locale, shelf: { ...home, slots } });
        } catch {
          if (!cancelled) setResult({ locale, shelf: home });
        }
      } catch {
        // Keep the skeletons visible instead of hiding the section.
      }
    }

    void load();
    return () => {
      cancelled = true;
    };
  }, [locale]);

  const feature = bySlot(shelf, 1);
  const rest = [2, 3, 4, 5, 6]
    .map((slot) => bySlot(shelf, slot))
    .filter((p): p is NewsPostSummary => p !== null);

  return (
    <section className={styles.section}>
      <div className={styles.head}>
        <h2>
          {locale === "ja"
            ? "最新"
            : locale === "zh-CN"
              ? "最新"
              : locale === "ko"
                ? "최신"
                : locale === "hi"
                  ? "नवीनतम"
                  : locale === "pt-BR"
                    ? "Últimas"
                    : locale === "de"
                      ? "Neueste"
                      : locale === "fr"
                        ? "Dernières"
                        : locale === "es"
                          ? "Lo último"
                          : "Latest"}
        </h2>
      </div>
      <div className={styles.grid}>
        {feature ? (
          <>
            <FeatureCard post={feature} />
            <div className={styles.mobileFeature}>
              <NewsCard post={feature} />
            </div>
          </>
        ) : (
          <>
            <div className={styles.main}>
            <NewsFeatureSkeleton />
          </div>
            <div className={styles.mobileFeature}>
              <NewsCardSkeleton pulse={false} />
            </div>
          </>
        )}

        <div className={styles.side}>
          {rest.length === 0
            ? Array.from({ length: 5 }).map((_, i) => (
                <NewsCardSkeleton key={i} pulse={false} />
              ))
            : rest.map((post) => <NewsCard key={post.id} post={post} />)}
        </div>
      </div>
    </section>
  );
}
