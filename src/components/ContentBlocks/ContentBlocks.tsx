import type {
  ChartBlockData,
  ContentBlock,
  TableBlockData,
  TabsBlockData,
} from "@/features/news/types";
import ChartBlock from "./ChartBlock";
import TabsBlock from "./TabsBlock";
import styles from "./ContentBlocks.module.css";

/* Narrow unknown JSON payloads without ever crashing the article. */

function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === "object" && v !== null && !Array.isArray(v);
}

function str(v: unknown): string | null {
  return typeof v === "string" ? v : null;
}

function strArray(v: unknown): string[] | null {
  if (!Array.isArray(v) || !v.every((x) => typeof x === "string")) return null;
  return v as string[];
}

function asChart(v: unknown): ChartBlockData | null {
  if (!isRecord(v)) return null;
  const chartType = str(v.chart_type);
  const title = str(v.title);
  const series = v.series;
  if ((chartType !== "scatter" && chartType !== "bar" && chartType !== "line") || !title) {
    return null;
  }
  if (!Array.isArray(series) || series.length === 0) return null;
  for (const s of series) {
    if (!isRecord(s) || !str(s.name) || !Array.isArray(s.points)) return null;
    for (const p of s.points) {
      if (!isRecord(p) || typeof p.y !== "number") return null;
    }
  }
  return v as unknown as ChartBlockData;
}

function asTable(v: unknown): TableBlockData | null {
  if (!isRecord(v)) return null;
  const headers = strArray(v.headers);
  if (!headers || !Array.isArray(v.rows)) return null;
  for (const row of v.rows) {
    if (!Array.isArray(row) || row.length !== headers.length) return null;
    if (!row.every((c) => typeof c === "string")) return null;
  }
  return {
    caption: str(v.caption),
    headers,
    rows: v.rows as string[][],
    footnotes: strArray(v.footnotes) ?? [],
  };
}

function asTabs(v: unknown): TabsBlockData | null {
  if (!isRecord(v) || !Array.isArray(v.tabs) || v.tabs.length === 0) return null;
  for (const t of v.tabs) {
    if (!isRecord(t) || !str(t.id) || !str(t.title) || typeof t.content_html !== "string") {
      return null;
    }
  }
  return v as unknown as TabsBlockData;
}

function Heading({ data }: { data: Record<string, unknown> }) {
  const level = typeof data.level === "number" ? Math.min(Math.max(Math.round(data.level), 1), 4) : 2;
  const text = str(data.text) ?? "";
  const anchor = str(data.anchor) || undefined;
  if (!text) return null;
  // Article already has an h1 hero — level 1 renders as h2.
  const Tag = (level <= 2 ? "h2" : level === 3 ? "h3" : "h4") as "h2" | "h3" | "h4";
  return (
    <div className={styles.narrow}>
      <Tag id={anchor} className={styles.heading}>
        {text}
      </Tag>
    </div>
  );
}

function Table({ data }: { data: TableBlockData }) {
  return (
    <figure className={styles.tableWrap}>
      {data.caption && <figcaption className={styles.caption}>{data.caption}</figcaption>}
      <div className={styles.tableScroll}>
        <table className={styles.table}>
          <thead>
            <tr>
              {data.headers.map((h, i) => (
                <th key={i}>{h}</th>
              ))}
            </tr>
          </thead>
          <tbody>
            {data.rows.map((row, i) => (
              <tr key={i}>
                {/* Cells are sanitized server-side (backend blocks.rs). */}
                {row.map((cell, j) => (
                  <td key={j} dangerouslySetInnerHTML={{ __html: cell }} />
                ))}
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      {data.footnotes.length > 0 && (
        <ol className={styles.footnotes}>
          {data.footnotes.map((f, i) => (
            <li key={i}>{f}</li>
          ))}
        </ol>
      )}
    </figure>
  );
}

function Quote({ data }: { data: Record<string, unknown> }) {
  const quote = str(data.quote);
  if (!quote) return null;
  const company = str(data.company);
  const author = str(data.author);
  const role = str(data.role);
  return (
    <div className={styles.narrow}>
      <blockquote className={styles.quote}>
        <p className={styles.quoteText}>“{quote}”</p>
        {(company || author) && (
          <footer className={styles.quoteBy}>
            {author && <cite>{author}</cite>}
            {author && role && <span> · {role}</span>}
            {company && <span className={styles.quoteCompany}>{company}</span>}
          </footer>
        )}
      </blockquote>
    </div>
  );
}

function Comparison({ data }: { data: Record<string, unknown> }) {
  const left = str(data.left_html) ?? "";
  const right = str(data.right_html) ?? "";
  if (!left.trim() || !right.trim()) return null;
  return (
    <div className={styles.comparison}>
      <div className={`${styles.compareCol} ${styles.prose}`}>
        {str(data.left_title) && <h3 className={styles.compareTitle}>{str(data.left_title)}</h3>}
        {/* Sanitized server-side (backend blocks.rs). */}
        <div dangerouslySetInnerHTML={{ __html: left }} />
      </div>
      <div className={`${styles.compareCol} ${styles.prose}`}>
        {str(data.right_title) && <h3 className={styles.compareTitle}>{str(data.right_title)}</h3>}
        <div dangerouslySetInnerHTML={{ __html: right }} />
      </div>
    </div>
  );
}

function Media({
  type,
  data,
  locale = "en",
}: {
  type: string;
  data: Record<string, unknown>;
  locale?: string;
}) {
  const url = str(data.url);
  if (!url) return null;
  if (type === "image") {
    const width = typeof data.width === "number" ? Math.min(Math.max(data.width, 1), 4000) : undefined;
    return (
      <figure className={styles.figure}>
        {/* eslint-disable-next-line @next/next/no-img-element */}
        <img src={url} alt={str(data.alt) ?? ""} loading="lazy" style={width ? { maxWidth: width } : undefined} />
        {str(data.caption) && <figcaption className={styles.caption}>{str(data.caption)}</figcaption>}
      </figure>
    );
  }
  if (type === "video") {
    return (
      <figure className={styles.figure}>
        <video src={url} controls poster={str(data.poster) ?? undefined} preload="metadata" />
        {str(data.caption) && <figcaption className={styles.caption}>{str(data.caption)}</figcaption>}
      </figure>
    );
  }
  const height = typeof data.height === "number" ? Math.min(Math.max(data.height, 100), 2000) : 480;
  return (
    <figure className={styles.figure}>
      <iframe
        src={url}
        height={height}
        title={
          str(data.caption) ??
          (locale === "ja"
            ? "埋め込みコンテンツ"
            : locale === "zh-CN"
              ? "嵌入内容"
              : locale === "ko"
                ? "삽입된 콘텐츠"
                : locale === "hi"
                  ? "एम्बेडेड सामग्री"
                  : locale === "pt-BR"
                    ? "Conteúdo incorporado"
                    : locale === "de"
                      ? "Eingebettete Inhalte"
                      : locale === "fr"
                        ? "Contenu intégré"
                        : locale === "es"
                          ? "Contenido incrustado"
                          : "Embedded content")
        }
        loading="lazy"
        sandbox="allow-scripts allow-same-origin allow-forms allow-popups allow-presentation"
      />
      {str(data.caption) && <figcaption className={styles.caption}>{str(data.caption)}</figcaption>}
    </figure>
  );
}

function Cta({ data }: { data: Record<string, unknown> }) {
  const label = str(data.label);
  const url = str(data.url);
  if (!label || !url) return null;
  const variant = str(data.variant) ?? "primary";
  const cls = variant === "secondary" ? styles.ctaSecondary : variant === "ghost" ? styles.ctaGhost : styles.ctaPrimary;
  return (
    <p className={styles.ctaWrap}>
      <a className={cls} href={url}>
        {label}
      </a>
    </p>
  );
}

function Block({
  block,
  locale = "en",
}: {
  block: ContentBlock;
  locale?: string;
}) {
  switch (block.block_type) {
    case "rich_text": {
      const html = isRecord(block.data) ? str(block.data.html) : null;
      if (!html) return null;
      // Sanitized server-side (backend blocks.rs).
      return (
        <div className={styles.narrow}>
          <div className={`${styles.richText} ${styles.prose}`} dangerouslySetInnerHTML={{ __html: html }} />
        </div>
      );
    }
    case "heading":
      return isRecord(block.data) ? <Heading data={block.data} /> : null;
    case "table": {
      const table = asTable(block.data);
      return table ? <Table data={table} /> : null;
    }
    case "chart": {
      const chart = asChart(block.data);
      return chart ? <ChartBlock data={chart} /> : null;
    }
    case "tabs": {
      const tabs = asTabs(block.data);
      return tabs ? <TabsBlock tabs={tabs.tabs} /> : null;
    }
    case "quote":
      return isRecord(block.data) ? <Quote data={block.data} /> : null;
    case "comparison":
      return isRecord(block.data) ? <Comparison data={block.data} /> : null;
    case "image":
    case "video":
    case "embed":
      return isRecord(block.data) ? (
        <Media type={block.block_type} data={block.data} locale={locale} />
      ) : null;
    case "cta":
      return isRecord(block.data) ? (
        <div className={styles.narrow}>
          <Cta data={block.data} />
        </div>
      ) : null;
    case "divider":
      return (
        <div className={styles.narrow}>
          <hr className={styles.divider} />
        </div>
      );
    default:
      return null;
  }
}

/**
 * Rich-article blocks below the markdown body (server component; `chart`
 * and `tabs` render as client islands). Unknown/malformed blocks are
 * skipped so one bad block never breaks the article.
 */
export default function ContentBlocks({
  blocks,
  locale = "en",
}: {
  blocks: ContentBlock[];
  locale?: string;
}) {
  if (!blocks || blocks.length === 0) return null;
  const ordered = [...blocks].sort((a, b) => a.idx - b.idx);
  return (
    <div className={styles.blocks}>
      {ordered.map((b, i) => (
        <Block key={`${b.idx}-${i}`} block={b} locale={locale} />
      ))}
    </div>
  );
}
