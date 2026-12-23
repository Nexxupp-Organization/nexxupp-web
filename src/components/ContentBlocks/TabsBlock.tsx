"use client";

import { useState } from "react";
import { useLocale } from "@/features/i18n/useLocale";
import styles from "./ContentBlocks.module.css";

/** Tabset block (e.g. benchmark switcher). Client island: active tab state. */
export default function TabsBlock({
  tabs,
}: {
  tabs: { id: string; title: string; content_html: string }[];
}) {
  const { locale } = useLocale();
  const [active, setActive] = useState(tabs[0]?.id ?? "");
  const current = tabs.find((t) => t.id === active) ?? tabs[0];
  if (!current) return null;
  return (
    <div className={styles.tabs}>
      <div
        className={styles.tabList}
        role="tablist"
        aria-label={
          locale === "ja"
            ? "記事のセクション"
            : locale === "zh-CN"
              ? "文章章节"
              : locale === "ko"
                ? "기사 섹션"
                : locale === "hi"
                  ? "लेख अनुभाग"
                  : locale === "pt-BR"
                    ? "Seções do artigo"
                    : locale === "de"
                      ? "Artikelabschnitte"
                      : locale === "fr"
                        ? "Sections de l’article"
                        : locale === "es"
                          ? "Secciones del artículo"
                          : "Article sections"
        }
      >
        {tabs.map((t) => (
          <button
            key={t.id}
            role="tab"
            type="button"
            aria-selected={t.id === current.id}
            className={t.id === current.id ? styles.tabActive : styles.tab}
            onClick={() => setActive(t.id)}
          >
            {t.title}
          </button>
        ))}
      </div>
      {/* content_html is sanitized server-side (backend blocks.rs). */}
      <div
        role="tabpanel"
        className={`${styles.tabPanel} ${styles.prose}`}
        dangerouslySetInnerHTML={{ __html: current.content_html }}
      />
    </div>
  );
}
