"use client";

import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import Link from "next/link";
import { getHomeNews, getNewsPosts } from "@/features/news/api";
import type { NewsPostSummary } from "@/features/news/types";
import styles from "./NewsList.module.css";

const THUMB_COLORS = [
  "#1a1233",
  "#0c1a2e",
  "#12261a",
  "#2b1608",
  "#2a0f24",
  "#1c1c1c",
];

function thumbColor(id: string): string {
  let h = 0;
  for (let i = 0; i < id.length; i++) h = (h * 31 + id.charCodeAt(i)) >>> 0;
  return THUMB_COLORS[h % THUMB_COLORS.length];
}

function SkeletonCard() {
  return (
    <div className={styles.skCard} aria-hidden="true">
      <span className={styles.skThumb} />
      <span className={styles.skTitle} />
      <span className={styles.skLine} />
    </div>
  );
}

export default function NewsList() {
  const [posts, setPosts] = useState<NewsPostSummary[] | null>(null);

  useEffect(() => {
    let cancelled = false;
    Promise.all([
      getHomeNews().catch(() => null),
      getNewsPosts({ per_page: 9 }).catch(() => null),
    ]).then(([shelf, list]) => {
      if (cancelled) return;
      if (!list) {
        setPosts([]);
        return;
      }
      const featuredId = shelf?.slots.find((s) => s.slot === 1)?.post?.id;
      setPosts(list.posts.filter((p) => p.id !== featuredId));
    });
    return () => {
      cancelled = true;
    };
  }, []);

  return (
    <section className={styles.section}>
      <h2 className={styles.head}>All stories</h2>
      <div className={styles.grid}>
        {posts === null
          ? Array.from({ length: 6 }).map((_, i) => <SkeletonCard key={i} />)
          : posts.map((post, i) => (
              <motion.div
                key={post.id}
                initial={{ opacity: 0, y: 20 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{
                  duration: 0.5,
                  ease: "easeOut",
                  delay: Math.min(i, 5) * 0.07,
                }}
              >
                <Link href={`/news/${post.id}`} className={styles.card}>
                  <div className={styles.thumbWrapper}>
                    {post.cover_image ? (
                      <img
                        className={styles.thumbImg}
                        src={post.cover_image}
                        alt={post.title}
                        loading="lazy"
                      />
                    ) : (
                      <span
                        className={styles.thumb}
                        style={{ background: thumbColor(post.id) }}
                      >
                        {(post.tag?.name ?? "News").slice(0, 8)}
                      </span>
                    )}
                    {post.tag?.name && (
                      <span className={styles.tag}>{post.tag.name}</span>
                    )}
                  </div>
                  <div className={styles.content}>
                    <h3>{post.title}</h3>
                    {post.excerpt && (
                      <p className={styles.excerpt}>{post.excerpt}</p>
                    )}
                    <p className={styles.meta}>
                      {post.read_time_minutes} min read
                    </p>
                  </div>
                </Link>
              </motion.div>
            ))}
      </div>
      {posts !== null && posts.length === 0 && (
        <p className={styles.empty}>No more stories yet.</p>
      )}
    </section>
  );
}
