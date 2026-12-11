"use client";

import { useEffect, useState } from "react";
import { motion, useReducedMotion } from "framer-motion";
import Link from "next/link";
import { getHomeNews, getNewsPosts } from "@/features/news/api";
import type { HomeNewsShelf, NewsPostSummary } from "@/features/news/types";
import NewsCard, {
  NewsCardSkeleton,
  gradientFor,
  postedOn,
} from "@/components/NewsCard/NewsCard";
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
      <Link href={`/news/${post.slug}`} className={styles.feature}>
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
              <span className={styles.featureTag}>{post.tag.name}</span>
            )}
            <span>{postedOn(post)}</span>
          </div>
        </div>
      </Link>
    </div>
  );
}

/** Static placeholder shown while the feature post is loading. */
function FeatureSkeleton() {
  return (
    <div className={styles.main} aria-hidden="true">
      <div className={`${styles.featureThumb} ${styles.skThumb}`} />
      <div className={styles.featureBody}>
        <span className={styles.skLine} />
        <span className={styles.skMeta}>
          <span className={styles.skTag} />
          <span className={styles.skDate} />
        </span>
      </div>
    </div>
  );
}

export default function NewsGrid() {
  const [shelf, setShelf] = useState<HomeNewsShelf | null>(null);

  useEffect(() => {
    let cancelled = false;

    async function load() {
      try {
        const home = await getHomeNews();
        if (cancelled) return;

        const missing = home.slots.filter((s) => !s.post).length;
        if (missing === 0) {
          setShelf(home);
          return;
        }

        // The home shelf only auto-fills posts that have a cover image. When
        // there are fewer than six cover posts, fill the remaining slots with
        // the latest published posts so the section is not left empty.
        try {
          const latest = await getNewsPosts({ per_page: 6 });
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
          setShelf({ ...home, slots });
        } catch {
          if (!cancelled) setShelf(home);
        }
      } catch {
        // Keep the skeletons visible instead of hiding the section.
      }
    }

    void load();
    return () => {
      cancelled = true;
    };
  }, []);

  const feature = bySlot(shelf, 1);
  const rest = [2, 3, 4, 5, 6]
    .map((slot) => bySlot(shelf, slot))
    .filter((p): p is NewsPostSummary => p !== null);

  return (
    <section className={styles.section}>
      <div className={styles.head}>
        <h2>Latest</h2>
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
            <FeatureSkeleton />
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
