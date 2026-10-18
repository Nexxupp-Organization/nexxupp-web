"use client";

import { useEffect, useState } from "react";
import type { CSSProperties } from "react";
import { getHomeNews } from "@/features/news/api";
import type { HomeNewsShelf, NewsPostSummary } from "@/features/news/types";
import styles from "./NewsGrid.module.css";

/**
 * Homepage news grid, driven by the backend 6-slot shelf
 * (`GET /news/home`): slot 1 is the sticky feature panel,
 * slots 2–6 are the scrolling cards.
 *
 * The panel animation is pure CSS (container-query flying balls),
 * exactly as the reference defines it — no JS motion involved.
 */
interface BallDef {
  x: string;
  y: string;
  s: string;
  c: string;
  ax: string;
  ay: string;
  t1: string;
  t2: string;
  p1: string;
  p2: string;
}

const BALLS: BallDef[] = [
  { x: "18cqw", y: "22cqh", s: "13cqw", c: "#8b5cf6", ax: "14cqw", ay: "12cqh", t1: "11s", t2: "8s", p1: "-2s", p2: "-5s" },
  { x: "72cqw", y: "20cqh", s: "11cqw", c: "#f26b00", ax: "16cqw", ay: "14cqh", t1: "13s", t2: "9s", p1: "-6s", p2: "-1s" },
  { x: "46cqw", y: "12cqh", s: "9cqw", c: "#dcdcdc", ax: "20cqw", ay: "10cqh", t1: "9s", t2: "12s", p1: "-4s", p2: "-8s" },
  { x: "78cqw", y: "62cqh", s: "12cqw", c: "#0b63f6", ax: "15cqw", ay: "16cqh", t1: "12s", t2: "10s", p1: "-9s", p2: "-3s" },
  { x: "46cqw", y: "64cqh", s: "14cqw", c: "#00ab4a", ax: "22cqw", ay: "12cqh", t1: "15s", t2: "11s", p1: "-1s", p2: "-7s" },
  { x: "16cqw", y: "66cqh", s: "10cqw", c: "#2b2b2b", ax: "12cqw", ay: "15cqh", t1: "10s", t2: "13s", p1: "-7s", p2: "-2s" },
  { x: "58cqw", y: "38cqh", s: "7cqw", c: "#ec4899", ax: "18cqw", ay: "18cqh", t1: "8s", t2: "10s", p1: "-3s", p2: "-6s" },
  { x: "30cqw", y: "42cqh", s: "6cqw", c: "#facc15", ax: "16cqw", ay: "14cqh", t1: "9s", t2: "7s", p1: "-5s", p2: "-4s" },
  { x: "88cqw", y: "38cqh", s: "8cqw", c: "#8b5cf6", ax: "10cqw", ay: "20cqh", t1: "12s", t2: "14s", p1: "-8s", p2: "-9s" },
];

function ballStyle(b: BallDef): CSSProperties {
  return {
    "--x": b.x,
    "--y": b.y,
    "--s": b.s,
    "--c": b.c,
    "--ax": b.ax,
    "--ay": b.ay,
    "--t1": b.t1,
    "--t2": b.t2,
    "--p1": b.p1,
    "--p2": b.p2,
  } as CSSProperties;
}

// Fallback thumb colors (reference palette) when a post has no cover.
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

function bySlot(shelf: HomeNewsShelf | null, slot: number): NewsPostSummary | null {
  return shelf?.slots.find((s) => s.slot === slot)?.post ?? null;
}

function readTime(post: NewsPostSummary): string {
  return `${post.read_time_minutes} min read`;
}

function tagName(post: NewsPostSummary): string {
  return post.tag?.name ?? "News";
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

function PostCard({ post }: { post: NewsPostSummary }) {
  const fallbackLabel = tagName(post).slice(0, 8);
  return (
    <a className={styles.card} href={`/news/${post.id}`}>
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
            {fallbackLabel}
          </span>
        )}
        <span className={styles.tag}>{tagName(post)}</span>
      </div>
      <div className={styles.content}>
        <h3>{post.title}</h3>
        {post.excerpt && <p className={styles.excerpt}>{post.excerpt}</p>}
        <p className={styles.meta}>
          {readTime(post)}
        </p>
      </div>
    </a>
  );
}

export default function NewsGrid() {
  const [shelf, setShelf] = useState<HomeNewsShelf | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    let cancelled = false;
    getHomeNews()
      .then((res) => {
        if (!cancelled) setShelf(res);
      })
      .catch(() => {
        if (!cancelled) setFailed(true);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  if (failed) return null;
  const feature = bySlot(shelf, 1);
  const rest = [2, 3, 4, 5, 6]
    .map((slot) => bySlot(shelf, slot))
    .filter((p): p is NewsPostSummary => p !== null);
  if (shelf && !feature && rest.length === 0) return null;

  return (
    <section className={styles.section}>
      <div className={styles.head}>
        <h2>Latest</h2>
      </div>
      <div className={styles.grid}>
        <div className={styles.main}>
          <div className={styles.balls} aria-hidden="true">
            {BALLS.map((b, i) => (
              <span key={i} className={styles.ball} style={ballStyle(b)}>
                <i />
              </span>
            ))}
          </div>
          <h2>
            <span>{feature ? feature.title : "Latest stories"}</span>
          </h2>
        </div>

        <div className={styles.side}>
          {shelf === null
            ? Array.from({ length: 5 }).map((_, i) => <SkeletonCard key={i} />)
            : rest.map((post) => <PostCard key={post.id} post={post} />)}
        </div>
      </div>
    </section>
  );
}
