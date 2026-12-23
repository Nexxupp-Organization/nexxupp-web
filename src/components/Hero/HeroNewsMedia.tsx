"use client";

import { motion } from "framer-motion";
import NewsFeatureSkeleton from "@/components/NewsFeatureSkeleton/NewsFeatureSkeleton";
import { localizePath } from "@/features/i18n/paths";
import { useLocale } from "@/features/i18n/useLocale";
import { useNewsPage } from "@/features/news/NewsPageContext";
import styles from "./HeroNewsMedia.module.css";

/**
 * Big feature panel of the news hero. Shows the pinned home story on "All"
 * and the newest story of the active tag when the filter is applied, so the
 * panel always matches the grid below it.
 */
export default function HeroNewsMedia() {
  const { locale } = useLocale();
  const { selected, heroPost: post, loading } = useNewsPage();

  if (loading) {
    return (
      <div className={styles.loading} aria-hidden="true">
        <NewsFeatureSkeleton bodyClassName={styles.loadingBody} />
      </div>
    );
  }

  if (!post) {
    return (
      <div className={styles.empty}>
        {selected
          ? locale === "ja"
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
            ? "ストーリーはまだありません。"
            : locale === "zh-CN"
              ? "还没有文章。"
              : locale === "ko"
                ? "아직 스토리가 없습니다."
                : locale === "hi"
                  ? "अभी कोई कहानी नहीं है।"
                  : locale === "pt-BR"
                    ? "Ainda não há histórias."
                    : locale === "de"
                      ? "Noch keine Geschichten."
                      : locale === "fr"
                        ? "Aucune histoire pour le moment."
                        : locale === "es"
                          ? "Todavía no hay historias."
                          : "No stories yet."}
      </div>
    );
  }

  return (
    <motion.a
      key={post.id}
      href={localizePath(locale, `/news/${post.slug}`)}
      className={styles.link}
      initial={{ opacity: 0 }}
      animate={{ opacity: 1 }}
      transition={{ duration: 0.6, ease: "easeOut" }}
    >
      {post.cover_image ? (
        // eslint-disable-next-line @next/next/no-img-element -- Cover images are backend-provided URLs from arbitrary hosts.
        <img className={styles.image} src={post.cover_image} alt="" />
      ) : (
        <div className={styles.fallback} aria-hidden="true" />
      )}
      <div className={styles.scrim} aria-hidden="true" />
      <div className={styles.content}>
        <h2 className={styles.title}>{post.title}</h2>
      </div>
    </motion.a>
  );
}
