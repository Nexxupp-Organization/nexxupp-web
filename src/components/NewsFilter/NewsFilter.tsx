"use client";

import { useEffect, useRef, useState } from "react";
import { useRouter } from "next/navigation";
import { AnimatePresence, motion } from "framer-motion";
import { getNewsTags } from "@/features/news/api";
import type { NewsTag } from "@/features/news/types";
import { useNewsPage } from "@/features/news/NewsPageContext";
import styles from "./NewsFilter.module.css";

export default function NewsFilter() {
  const [tags, setTags] = useState<NewsTag[] | null>(null);
  const [open, setOpen] = useState(false);
  const { selected, select } = useNewsPage();
  const wrapRef = useRef<HTMLDivElement>(null);
  const appliedInitial = useRef(false);
  const router = useRouter();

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
    if (!open) return;
    function onKey(e: KeyboardEvent) {
      if (e.key === "Escape") setOpen(false);
    }
    function onPointer(e: MouseEvent) {
      if (wrapRef.current && !wrapRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    }
    window.addEventListener("keydown", onKey);
    window.addEventListener("mousedown", onPointer);
    return () => {
      window.removeEventListener("keydown", onKey);
      window.removeEventListener("mousedown", onPointer);
    };
  }, [open]);

  useEffect(() => {
    if (appliedInitial.current || !tags) return;
    appliedInitial.current = true;
    // Deep link: /news?tag=<slug> preselects that tag once tags load.
    const slug = new URLSearchParams(window.location.search).get("tag");
    if (!slug) return;
    const match = tags.find((tag) => tag.slug === slug);
    if (match) select(match);
  }, [tags, select]);

  function pick(tag: NewsTag | null) {
    select(tag);
    setOpen(false);
    // Keep the URL shareable: /news?tag=<slug>, or /news for "All".
    router.replace(
      tag ? `/news?tag=${encodeURIComponent(tag.slug)}` : "/news",
      { scroll: false }
    );
  }

  return (
    <div className={styles.wrap} ref={wrapRef}>
      <button
        type="button"
        className={styles.trigger}
        aria-haspopup="listbox"
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
      >
        <svg
          className={styles.icon}
          width="14"
          height="14"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <path d="M4 21v-7M4 10V3M12 21v-9M12 8V3M20 21v-5M20 12V3" />
          <path d="M1 14h6M9 8h6M17 16h6" />
        </svg>
        {selected ? (
          <span className={styles.triggerName}>{selected.name}</span>
        ) : (
          "Filter"
        )}
      </button>

      <AnimatePresence>
        {open && (
          <motion.div
            className={styles.dropdown}
            role="listbox"
            aria-label="Filter by tag"
            initial={{ opacity: 0, y: -4 }}
            animate={{ opacity: 1, y: 0 }}
            exit={{ opacity: 0, y: -4 }}
            transition={{ duration: 0.15 }}
          >
            {tags === null ? (
              <>
                {Array.from({ length: 3 }).map((_, i) => (
                  <div key={i} className={styles.skRow} aria-hidden="true">
                    <span className={`${styles.sk} ${styles.skLine}`} />
                  </div>
                ))}
              </>
            ) : tags.length === 0 ? (
              <div className={styles.noResults}>No tags yet.</div>
            ) : (
              <>
                <button
                  type="button"
                  role="option"
                  aria-selected={selected === null}
                  className={styles.item}
                  data-active={selected === null}
                  onClick={() => pick(null)}
                >
                  <span className={styles.itemText}>All</span>
                  {selected === null && (
                    <span className={styles.check} aria-hidden="true">
                      ✓
                    </span>
                  )}
                </button>
                {tags.map((tag) => {
                  const active = selected?.id === tag.id;
                  return (
                    <button
                      key={tag.id}
                      type="button"
                      role="option"
                      aria-selected={active}
                      className={styles.item}
                      data-active={active}
                      onClick={() => pick(tag)}
                    >
                      <span className={styles.itemText}>{tag.name}</span>
                      {active && (
                        <span className={styles.check} aria-hidden="true">
                          ✓
                        </span>
                      )}
                    </button>
                  );
                })}
              </>
            )}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
