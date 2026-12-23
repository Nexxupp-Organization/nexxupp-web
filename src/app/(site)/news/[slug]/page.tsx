import type { Metadata } from "next";
import { notFound } from "next/navigation";
import LocalizedLink from "@/features/i18n/LocalizedLink";
import Markdown, { type Components } from "react-markdown";
import rehypeRaw from "rehype-raw";
import remarkGfm from "remark-gfm";
import CodeBlock from "@/components/CodeBlock/CodeBlock";
import { normalizeLang } from "@/components/CodeBlock/code-lang";
import ContentBlocks from "@/components/ContentBlocks/ContentBlocks";
import Mermaid from "@/components/Mermaid/Mermaid";
import Footer from "@/components/Footer/Footer";
import {
  getNewsPostBySlug,
  getNewsPosts,
  getNewsPostsByTag,
} from "@/features/news/api";
import type { NewsPost, NewsPostSummary } from "@/features/news/types";
import { localizedNewsTag } from "@/features/i18n/tags";
import { getServerLocale } from "@/features/i18n/server";
import { ApiError } from "@/lib/api-client";
import styles from "./page.module.css";

const REVALIDATE = 60;

const mdComponents: Components = {
  // Drop the plain <pre> wrapper — CodeBlock renders its own chrome.
  pre: ({ children }) => <>{children}</>,
  code: ({ className, children }) => {
    const text = String(children ?? "").replace(/\n$/, "");
    const match = /language-(\w+)/.exec(className || "");
    const lang = normalizeLang(match ? match[1] : null);
    // True inline code (no fence language) keeps the pill style from CSS.
    if (!lang) {
      return <code className={className}>{children}</code>;
    }
    // Mermaid diagrams render as SVG.
    if (lang === "mermaid") {
      return <Mermaid chart={text} />;
    }
    return <CodeBlock language={lang} code={text} />;
  },
};

type Params = { slug: string };

/**
 * Resolve a `/news/[slug]` param to a full post.
 * The public API looks posts up by slug, but existing links
 * (grids, hero, navbar) use the post ID — so fall back to
 * matching the ID through the paginated list, then load by slug.
 */
async function resolvePost(
  ref: string,
  locale: string
): Promise<NewsPost | null> {
  try {
    return await getNewsPostBySlug(
      ref,
      { locale },
      { next: { revalidate: REVALIDATE } }
    );
  } catch (e) {
    if (!(e instanceof ApiError) || e.status !== 404) throw e;
  }
  const list = await getNewsPosts(
    { per_page: 100, locale },
    { next: { revalidate: REVALIDATE } }
  );
  const match = list.posts.find((p) => p.id === ref);
  if (!match) return null;
  try {
    return await getNewsPostBySlug(
      match.slug,
      { locale },
      { next: { revalidate: REVALIDATE } }
    );
  } catch (e) {
    if (e instanceof ApiError && e.status === 404) return null;
    throw e;
  }
}

async function relatedPosts(
  post: NewsPost,
  locale: string
): Promise<NewsPostSummary[]> {
  const opts = { next: { revalidate: REVALIDATE } } as const;
  try {
    const res = post.tag
      ? await getNewsPostsByTag(
          post.tag.slug,
          { per_page: 4, locale },
          opts
        )
      : await getNewsPosts({ per_page: 4, locale }, opts);
    return res.posts.filter((p) => p.id !== post.id).slice(0, 3);
  } catch {
    return [];
  }
}

function formatDate(iso: string | null, locale: string): string | null {
  if (!iso) return null;
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return null;
  return d.toLocaleDateString(
    locale === "ja"
      ? "ja-JP"
      : locale === "zh-CN"
        ? "zh-CN"
        : locale === "ko"
          ? "ko-KR"
          : locale === "hi"
            ? "hi-IN"
            : locale === "pt-BR"
              ? "pt-BR"
              : locale === "de"
                ? "de-DE"
                : locale === "fr"
                  ? "fr-FR"
                  : locale === "es"
                    ? "es-ES"
                    : "en-US",
    {
      year: "numeric",
      month: "long",
      day: "numeric",
    }
  );
}

/** Uppercase the first character only (tag names arrive lowercase). */
function capitalize(value: string): string {
  return value.charAt(0).toUpperCase() + value.slice(1);
}

/** `214` → `"3:34"`. Returns null when the duration is unknown. */
function formatDuration(totalSeconds: number | null | undefined): string | null {
  if (!totalSeconds || totalSeconds <= 0) return null;
  const minutes = Math.floor(totalSeconds / 60);
  const seconds = Math.floor(totalSeconds % 60);
  return `${minutes}:${String(seconds).padStart(2, "0")}`;
}

export async function generateMetadata({
  params,
}: {
  params: Promise<Params>;
}): Promise<Metadata> {
  const { slug } = await params;
  const locale = await getServerLocale();
  const post = await resolvePost(slug, locale).catch(() => null);
  if (!post) {
    return {
      title:
        locale === "ja"
          ? "記事が見つかりません \\ Nexxupp"
          : locale === "zh-CN"
            ? "找不到文章 \\ Nexxupp"
            : locale === "ko"
              ? "게시물을 찾을 수 없습니다 \\ Nexxupp"
              : locale === "hi"
                ? "पोस्ट नहीं मिली \\ Nexxupp"
                : locale === "pt-BR"
                  ? "Artigo não encontrado \\ Nexxupp"
                  : locale === "de"
                    ? "Artikel nicht gefunden \\ Nexxupp"
                    : locale === "fr"
                      ? "Article introuvable \\ Nexxupp"
                      : locale === "es"
                        ? "Artículo no encontrado \\ Nexxupp"
                        : "Post not found \\ Nexxupp",
    };
  }
  const title = `${post.seo_title || post.title} \\ Nexxupp`;
  const description = post.seo_description || post.excerpt || undefined;
  const images = post.og_image || post.cover_image ? [post.og_image ?? post.cover_image!] : undefined;
  return {
    title,
    description,
    openGraph: { title, description, images },
  };
}

export default async function NewsPostPage({
  params,
}: {
  params: Promise<Params>;
}) {
  const { slug } = await params;
  const locale = await getServerLocale();
  const post = await resolvePost(slug, locale).catch(() => null);
  if (!post) notFound();
  const isJa = locale === "ja";
  const isZh = locale === "zh-CN";
  const isKo = locale === "ko";
  const isHi = locale === "hi";
  const isPt = locale === "pt-BR";
  const isDe = locale === "de";
  const isFr = locale === "fr";
  const isEs = locale === "es";
  const localizedTag = (tag: { name: string; slug: string }) =>
    isJa || isZh || isKo || isHi || isPt || isDe || isFr || isEs
      ? localizedNewsTag(tag, locale)
      : capitalize(tag.name);

  const published = formatDate(post.published_at, locale);
  const minRead = (minutes: number) =>
    isJa
      ? `${minutes}分で読了`
      : isZh
        ? `${minutes} 分钟阅读`
        : isKo
          ? `${minutes}분 읽기`
          : isHi
            ? `${minutes} मिनट पढ़ें`
            : isPt
              ? `${minutes} min de leitura`
              : isDe
                ? `${minutes} Min. Lesezeit`
                : isFr
                  ? `${minutes} min de lecture`
                  : isEs
                    ? `${minutes} min de lectura`
                    : `${minutes} min read`;
  const meta = [
    published,
    post.tag ? localizedTag(post.tag) : null,
    minRead(post.read_time_minutes),
  ].filter((v): v is string => Boolean(v));
  const audioDuration = formatDuration(post.audio?.duration_seconds);
  const related = await relatedPosts(post, locale);

  return (
    <main className={styles.page}>
      <div className={styles.hero}>
        <div>
          <h1 className={styles.title}>{post.title}</h1>
          {post.excerpt && <p className={styles.lede}>{post.excerpt}</p>}
          <p className={styles.meta}>
            {meta.map((item, i) => (
              <span key={i}>{item}</span>
            ))}
          </p>
        </div>
        {post.audio && (
          <div className={styles.audioWrap}>
            <div className={styles.audioCard}>
              <div className={styles.audioHead}>
                <span className={styles.audioTitle}>
                  {post.audio.title ||
                    (isJa
                      ? "この記事を聴く"
                      : isZh
                        ? "收听本文"
                        : isKo
                          ? "이 기사 듣기"
                          : isHi
                            ? "यह लेख सुनें"
                            : isPt
                              ? "Ouvir este artigo"
                              : isDe
                                ? "Diesen Artikel anhören"
                                : isFr
                                  ? "Écouter cet article"
                                  : isEs
                                    ? "Escuchar este artículo"
                                    : "Listen to this article")}
                </span>
                {audioDuration && (
                  <span className={styles.audioDuration}>{audioDuration}</span>
                )}
              </div>
              <audio
                className={styles.audioPlayer}
                src={post.audio.url}
                controls
                preload="metadata"
              />
            </div>
          </div>
        )}
        {post.cover_image && (
          <div className={styles.coverWrap}>
            {/* eslint-disable-next-line @next/next/no-img-element -- Cover images are backend-provided URLs from arbitrary hosts. */}
            <img className={styles.cover} src={post.cover_image} alt="" />
          </div>
        )}
      </div>

      <article className={styles.body}>
        <Markdown
          remarkPlugins={[remarkGfm]}
          rehypePlugins={[rehypeRaw]}
          components={mdComponents}
        >
          {post.content}
        </Markdown>
      </article>

      {post.content_blocks && post.content_blocks.length > 0 && (
        <section
          className={styles.blocksSection}
          aria-label={
            isJa
              ? "チャートとデータ"
              : isZh
                ? "图表与数据"
                : isKo
                  ? "차트 및 데이터"
                  : isHi
                    ? "चार्ट और डेटा"
                    : isPt
                      ? "Gráficos e dados"
                      : isDe
                        ? "Grafiken und Daten"
                        : isFr
                          ? "Graphiques et données"
                          : isEs
                            ? "Gráficos y datos"
                            : "Charts and data"
          }
        >
          {post.content_blocks_fallback && (
            <p className={styles.blocksFallback}>
              {isJa
                ? "以下のチャートと表は英語で表示されています。"
                : isZh
                  ? "以下图表与表格以英文显示。"
                  : isKo
                    ? "아래 차트와 표는 영어로 표시됩니다."
                    : isHi
                      ? "नीचे दिए गए चार्ट और टेबल अंग्रेज़ी में दिखाए गए हैं।"
                      : isPt
                        ? "Os gráficos e tabelas abaixo estão em inglês."
                        : isDe
                          ? "Die Grafiken und Tabellen unten werden auf Englisch angezeigt."
                          : isFr
                            ? "Les graphiques et tableaux ci-dessous sont affichés en anglais."
                            : isEs
                              ? "Los gráficos y tablas de abajo se muestran en inglés."
                              : "Charts and tables below are shown in English."}
            </p>
          )}
          <ContentBlocks blocks={post.content_blocks} locale={locale} />
        </section>
      )}

      {related.length > 0 && (
        <section className={styles.related}>
          <h2 className={styles.relatedTitle}>
            {isJa
              ? post.tag?.name
                ? `${localizedTag(post.tag)}のその他の記事`
                : "その他のストーリー"
              : isZh
                ? post.tag?.name
                  ? `${localizedTag(post.tag)}的相关文章`
                  : "更多文章"
                : isKo
                  ? post.tag?.name
                    ? `${localizedTag(post.tag)}의 다른 기사`
                    : "더 많은 기사"
                  : isHi
                    ? post.tag?.name
                      ? `${localizedTag(post.tag)} की अन्य कहानियाँ`
                      : "और कहानियाँ"
                    : isPt
                      ? post.tag?.name
                        ? `Mais em ${localizedTag(post.tag)}`
                        : "Mais histórias"
                      : isDe
                        ? post.tag?.name
                          ? `Mehr aus ${localizedTag(post.tag)}`
                          : "Weitere Geschichten"
                        : isFr
                          ? post.tag?.name
                            ? `Plus dans ${localizedTag(post.tag)}`
                            : "Plus d’histoires"
                          : isEs
                            ? post.tag?.name
                              ? `Más de ${localizedTag(post.tag)}`
                              : "Más historias"
                            : `More${post.tag?.name ? ` in ${capitalize(post.tag.name)}` : " stories"}`}
          </h2>
          <div className={styles.grid}>
            {related.map((rel) => {
              const date = formatDate(
                rel.published_at ?? rel.created_at,
                locale
              );
              return (
                <LocalizedLink
                  key={rel.id}
                  href={`/news/${rel.slug}`}
                  className={styles.card}
                >
                  <div className={styles.thumbWrapper}>
                    {rel.cover_image ? (
                      // eslint-disable-next-line @next/next/no-img-element -- Cover images are backend-provided URLs from arbitrary hosts.
                      <img
                        className={styles.thumbImg}
                        src={rel.cover_image}
                        alt={rel.title}
                        loading="lazy"
                      />
                    ) : (
                      <span className={styles.thumbFallback} aria-hidden="true" />
                    )}
                  </div>
                  <div className={styles.cardBody}>
                    <h3>{rel.title}</h3>
                    {rel.excerpt && (
                      <p className={styles.cardExcerpt}>{rel.excerpt}</p>
                    )}
                    <p className={styles.cardMeta}>
                      {date && <span>{date}</span>}
                      {rel.tag?.name && (
                        <span>{localizedTag(rel.tag)}</span>
                      )}
                      <span>{minRead(rel.read_time_minutes)}</span>
                    </p>
                  </div>
                </LocalizedLink>
              );
            })}
          </div>
        </section>
      )}

      {post.structured_data && (
        <script
          type="application/ld+json"
          dangerouslySetInnerHTML={{
            __html: JSON.stringify(post.structured_data),
          }}
        />
      )}
      <Footer />
    </main>
  );
}
