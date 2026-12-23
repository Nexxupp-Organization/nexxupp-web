"use client";

import { useId } from "react";
import { motion, useReducedMotion } from "framer-motion";
import NewsCard, { NewsCardSkeleton } from "@/components/NewsCard/NewsCard";
import { PAGE_SIZE, useNewsPage } from "@/features/news/NewsPageContext";
import { useLocale } from "@/features/i18n/useLocale";
import styles from "./NewsList.module.css";

export default function NewsList() {
  const { locale } = useLocale();
  const { selected, heroPost, stories, loading, loadingMore, hasMore, loadMore } =
    useNewsPage();
  const headingId = useId();
  const reduce = useReducedMotion();

  const emptyMessage = selected
    ? heroPost
      ? locale === "ja"
        ? `「${selected.name}」のストーリーはこれで全部です。`
        : locale === "zh-CN"
          ? `“${selected.name}”标签下的文章就是这些了。`
          : locale === "ko"
            ? `“${selected.name}” 태그의 스토리는 지금이 전부입니다.`
            : locale === "hi"
              ? `“${selected.name}” टैग की सभी कहानियाँ बस इतनी ही हैं।`
              : locale === "pt-BR"
                ? `Essas são todas as histórias com a tag “${selected.name}” por enquanto.`
                : locale === "de"
                  ? `Das sind vorerst alle Geschichten mit dem Tag „${selected.name}“.`
                  : locale === "fr"
                    ? `C’est tout pour les histoires avec le tag « ${selected.name} » pour le moment.`
                    : locale === "es"
                      ? `Eso es todo por ahora para las historias con la etiqueta «${selected.name}».`
                      : `That’s all the stories tagged “${selected.name}” for now.`
      : locale === "ja"
        ? `「${selected.name}」のストーリーはまだありません。`
        : locale === "zh-CN"
          ? `“${selected.name}”标签下还没有文章。`
          : locale === "ko"
            ? `“${selected.name}” 태그의 스토리가 아직 없습니다.`
            : locale === "hi"
              ? `“${selected.name}” टैग की अभी कोई कहानी नहीं है।`
              : locale === "pt-BR"
                ? `Ainda não há histórias com a tag “${selected.name}”.`
                : locale === "de"
                  ? `Noch keine Geschichten mit dem Tag „${selected.name}“.`
                  : locale === "fr"
                    ? `Aucune histoire avec le tag « ${selected.name} » pour le moment.`
                    : locale === "es"
                      ? `Todavía no hay historias con la etiqueta «${selected.name}».`
                      : `No stories tagged “${selected.name}” yet.`
    : locale === "ja"
      ? "ストーリーはこれ以上ありません。"
      : locale === "zh-CN"
        ? "暂时没有更多文章了。"
        : locale === "ko"
          ? "아직 더 많은 스토리가 없습니다."
          : locale === "hi"
            ? "अभी और कोई कहानी नहीं है।"
            : locale === "pt-BR"
              ? "Ainda não há mais histórias."
              : locale === "de"
                ? "Noch keine weiteren Geschichten."
                : locale === "fr"
                  ? "Aucune autre histoire pour le moment."
                  : locale === "es"
                    ? "Todavía no hay más historias."
                    : "No more stories yet.";

  return (
    <section className={styles.section} aria-labelledby={headingId}>
      <header className={styles.head}>
        <h2 id={headingId} className={styles.heading}>
          {selected ? (
            <span className={styles.tagName}>{selected.name}</span>
          ) : locale === "ja" ? (
            "すべてのストーリー"
          ) : locale === "zh-CN" ? (
            "全部文章"
          ) : locale === "ko" ? (
            "모든 스토리"
          ) : locale === "hi" ? (
            "सभी कहानियाँ"
          ) : locale === "pt-BR" ? (
            "Todas as histórias"
          ) : locale === "de" ? (
            "Alle Geschichten"
          ) : locale === "fr" ? (
            "Toutes les histoires"
          ) : locale === "es" ? (
            "Todas las historias"
          ) : (
            "All stories"
          )}
        </h2>
      </header>
      <div className={styles.grid}>
        {loading || stories === null
          ? Array.from({ length: PAGE_SIZE }).map((_, i) => (
              <NewsCardSkeleton key={i} pulse={false} />
            ))
          : stories.map((post, i) => (
              <motion.div
                key={post.id}
                initial={reduce ? false : { opacity: 0, y: 20 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{
                  duration: 0.5,
                  ease: "easeOut",
                  delay: Math.min(i, 5) * 0.07,
                }}
              >
                <NewsCard post={post} />
              </motion.div>
            ))}
      </div>
      {!loading && stories !== null && stories.length === 0 && (
        <p className={styles.empty}>{emptyMessage}</p>
      )}
      {!loading && stories !== null && stories.length > 0 && hasMore && (
        <div className={styles.more}>
          <motion.button
            type="button"
            className={styles.viewMore}
            onClick={loadMore}
            disabled={loadingMore}
            whileHover={
              reduce || loadingMore ? undefined : { backgroundColor: "#151515" }
            }
            whileTap={reduce || loadingMore ? undefined : { scale: 0.98 }}
            transition={{ duration: 0.15, ease: "easeOut" }}
          >
            {loadingMore
              ? locale === "ja"
                ? "読み込み中…"
                : locale === "zh-CN"
                  ? "加载中…"
                  : locale === "ko"
                    ? "불러오는 중…"
                    : locale === "hi"
                      ? "लोड हो रहा है…"
                      : locale === "pt-BR"
                        ? "Carregando…"
                        : locale === "de"
                          ? "Wird geladen…"
                          : locale === "fr"
                            ? "Chargement…"
                            : locale === "es"
                              ? "Cargando…"
                              : "Loading…"
              : locale === "ja"
                ? "もっと見る"
                : locale === "zh-CN"
                  ? "查看更多"
                  : locale === "ko"
                    ? "더 보기"
                    : locale === "hi"
                      ? "और देखें"
                      : locale === "pt-BR"
                        ? "Ver mais"
                        : locale === "de"
                          ? "Mehr ansehen"
                          : locale === "fr"
                            ? "Voir plus"
                            : locale === "es"
                              ? "Ver más"
                              : "View more"}
          </motion.button>
        </div>
      )}
    </section>
  );
}
