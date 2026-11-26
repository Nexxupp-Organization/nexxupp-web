"use client";

import { useEffect, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import { motion, useReducedMotion, type Transition } from "framer-motion";
import { getNewsTags } from "@/features/news/api";
import type { NewsTag } from "@/features/news/types";
import { useNewsPage } from "@/features/news/NewsPageContext";
import styles from "./NewsFilter.module.css";

/** Opening: first tag leaves first, long smooth ease-out. */
const EASE_OPEN: [number, number, number, number] = [0.16, 1, 0.3, 1];
/** Closing: last tag leaves first, soft ease-in-out. */
const EASE_CLOSE: [number, number, number, number] = [0.65, 0, 0.35, 1];
/** Stagger step between pills, in seconds. */
const STAGGER = 0.07;

interface Pill {
  key: string;
  label: string;
  tag: NewsTag;
}

/**
 * Filter toggle + tag pills that fan out from behind the toggle button.
 * Every pill sits side by side; hidden pills are stacked at the toggle's
 * position (translateX) until the bar is opened.
 */
export default function NewsFilter() {
  const [tags, setTags] = useState<NewsTag[] | null>(null);
  const [open, setOpen] = useState(false);
  const [shifts, setShifts] = useState<number[]>([]);
  const { selected, select } = useNewsPage();
  const appliedInitial = useRef(false);
  const toggleRef = useRef<HTMLButtonElement>(null);
  const tagRefs = useRef<Array<HTMLButtonElement | null>>([]);
  const router = useRouter();
  const reduce = useReducedMotion();

  const pills: Pill[] = tags
    ? tags.map((t) => ({ key: t.id, label: t.name, tag: t }))
    : [];
  const pillCount = pills.length;
  // Closed bar shows the active tag instead of the static "Filter" label
  // ("Filter" stays when nothing is filtered); while open the pills
  // themselves show the selection, so the toggle reads "Filter" (keeping
  // the bar's width — and the pills' offsets — stable while the user picks).
  const toggleLabel = open ? "Filter" : (selected?.name ?? "Filter");

  useEffect(() => {
    let cancelled = false;
    getNewsTags()
      .then((res) => {
        if (!cancelled) setTags(res);
      })
      .catch(() => {
        if (!cancelled) setTags([]);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (appliedInitial.current || !tags) return;
    appliedInitial.current = true;
    // Deep link: /news?tag=<slug> preselects that tag once tags load.
    const slug = new URLSearchParams(window.location.search).get("tag");
    if (!slug) return;
    const match = tags.find((tag) => tag.slug === slug);
    if (match) select(match);
  }, [tags, select]);

  // Distance each pill must travel to sit behind the Filter button.
  // offsetLeft is layout-based, so it stays correct while pills are shifted.
  // Runs after every render: the toggle label (and therefore the pills'
  // starting offset) changes with the selection, and shifts must follow.
  useEffect(() => {
    if (pillCount === 0) return;
    let alive = true;
    const measure = () => {
      const toggle = toggleRef.current;
      if (!alive || !toggle) return;
      const next = tagRefs.current.map((el) =>
        el ? toggle.offsetLeft - el.offsetLeft : 0
      );
      setShifts((prev) =>
        prev.length === next.length && prev.every((v, i) => v === next[i])
          ? prev
          : next
      );
    };
    measure();
    window.addEventListener("resize", measure);
    if (document.fonts) {
      document.fonts.ready.then(measure).catch(() => undefined);
    }
    return () => {
      alive = false;
      window.removeEventListener("resize", measure);
    };
  });

  function pick(tag: NewsTag | null) {
    select(tag);
    // Keep the URL shareable: /news?tag=<slug>, or /news for "All".
    router.replace(
      tag ? `/news?tag=${encodeURIComponent(tag.slug)}` : "/news",
      { scroll: false }
    );
  }

  return (
    <div className={styles.wrap}>
      <div
        className={styles.bar}
        id="news-filter-bar"
        role="group"
        aria-label="Filter by tag"
      >
        <button
          ref={toggleRef}
          type="button"
          className={`${styles.pill} ${styles.toggle}`}
          aria-expanded={open}
          aria-controls="news-filter-bar"
          onClick={() => setOpen((v) => !v)}
        >
          <motion.svg
            width="16"
            height="16"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            strokeLinecap="round"
            aria-hidden="true"
            animate={{ rotate: open ? 90 : 0 }}
            transition={{ duration: reduce ? 0 : 0.4, ease: "easeInOut" }}
          >
            <path d="M4 6h16M7 12h10M10 18h4" />
          </motion.svg>
          <span className={styles.pillText}>{toggleLabel}</span>
        </button>

        {pills.map((pill, i) => {
          const active = selected?.id === pill.tag.id;
          const shift = shifts[i] ?? 0;
          // Opening: first pill leaves first. Closing: last pill leaves first.
          const delay = open ? i * STAGGER : (pillCount - 1 - i) * STAGGER;
          const transform: Transition = reduce
            ? { duration: 0 }
            : {
                duration: open ? 0.8 : 0.6,
                ease: open ? EASE_OPEN : EASE_CLOSE,
                delay,
              };
          const opacity: Transition = reduce
            ? { duration: 0.1 }
            : {
                duration: open ? 0.4 : 0.35,
                ease: open ? "easeOut" : "easeIn",
                delay: delay + (open ? 0 : 0.2),
              };
          return (
            <motion.button
              key={pill.key}
              ref={(el) => {
                tagRefs.current[i] = el;
              }}
              type="button"
              className={`${styles.pill} ${styles.tag}`}
              data-active={active}
              aria-pressed={active}
              inert={!open}
              style={{ zIndex: pillCount - i }}
              onClick={() => pick(active ? null : pill.tag)}
              initial={{ x: 0, scale: 0.9, opacity: 0 }}
              animate={{
                x: open ? 0 : shift,
                scale: open ? 1 : 0.9,
                opacity: open ? 1 : 0,
              }}
              transition={{ x: transform, scale: transform, opacity }}
            >
              <span className={styles.pillText}>{pill.label}</span>
            </motion.button>
          );
        })}
      </div>

      {tags !== null && tags.length === 0 && (
        <div className={styles.noResults}>No tags yet.</div>
      )}
    </div>
  );
}
