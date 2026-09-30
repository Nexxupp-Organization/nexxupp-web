"use client";

import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import { getHomeNews } from "@/features/news/api";
import type { NewsPostSummary } from "@/features/news/types";
import styles from "./HeroNewsMedia.module.css";

export default function HeroNewsMedia() {
  const [post, setPost] = useState<NewsPostSummary | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    let cancelled = false;
    getHomeNews()
      .then((shelf) => {
        if (cancelled) return;
        const feature =
          shelf.slots.find((s) => s.slot === 1)?.post ??
          shelf.slots.find((s) => s.post)?.post ??
          null;
        setPost(feature);
      })
      .catch(() => {
        if (!cancelled) setPost(null);
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  if (loading) {
    return <div className={styles.skeleton} aria-hidden="true" />;
  }

  if (!post) return null;

  return (
    <motion.a
      href={`/news/${post.id}`}
      className={styles.link}
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      transition={{ duration: 0.6, ease: "easeOut" }}
    >
      {post.cover_image ? (
        <img
          className={styles.image}
          src={post.cover_image}
          alt=""
        />
      ) : (
        <div className={styles.fallback} aria-hidden="true" />
      )}
      <div className={styles.scrim} aria-hidden="true" />
      <div className={styles.content}>
        {post.tag?.name ? (
          <span className={styles.tag}>{post.tag.name}</span>
        ) : null}
        <h2 className={styles.title}>{post.title}</h2>
        {post.excerpt ? (
          <p className={styles.excerpt}>{post.excerpt}</p>
        ) : null}
        <p className={styles.meta}>{post.read_time_minutes} min read</p>
      </div>
    </motion.a>
  );
}
