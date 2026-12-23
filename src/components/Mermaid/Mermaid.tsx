"use client";

import { useEffect, useId, useState } from "react";
import { motion } from "framer-motion";
import { useLocale } from "@/features/i18n/useLocale";
import ZoomModal from "../ZoomModal/ZoomModal";
import styles from "./Mermaid.module.css";

interface MermaidProps {
  chart: string;
}

/**
 * Renders a fenced ```mermaid block as SVG (client-side only).
 * Falls back to plain code text if rendering fails.
 */
export default function Mermaid({ chart }: MermaidProps) {
  const { locale } = useLocale();
  const isJa = locale === "ja";
  const isZh = locale === "zh-CN";
  const isKo = locale === "ko";
  const rawId = useId().replace(/[^a-zA-Z0-9]/g, "");
  const [svg, setSvg] = useState<string | null>(null);
  const [failed, setFailed] = useState(false);
  const [zoomed, setZoomed] = useState(false);

  useEffect(() => {
    let cancelled = false;
    (async () => {
      try {
        const mermaid = (await import("mermaid")).default;
        mermaid.initialize({
          startOnLoad: false,
          theme: "dark",
          securityLevel: "strict",
          flowchart: { htmlLabels: true },
        });
        const { svg } = await mermaid.render(`mermaid-${rawId}`, chart);
        if (!cancelled) setSvg(svg);
      } catch {
        if (!cancelled) setFailed(true);
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [chart, rawId]);

  if (failed) {
    return (
      <pre className={styles.fallback}>
        <code>{chart}</code>
      </pre>
    );
  }

  return (
    <div className={styles.frame}>
      <div className={styles.header}>
        <span className={styles.title}>
          {isJa
            ? "図"
            : isZh
              ? "图表"
              : isKo
                ? "다이어그램"
                : locale === "hi"
                  ? "आरेख"
                  : locale === "pt-BR"
                    ? "diagrama"
                    : locale === "de"
                      ? "Diagramm"
                      : locale === "fr"
                        ? "diagramme"
                        : locale === "es"
                          ? "diagrama"
                          : "diagram"}
        </span>
        {svg && (
          <motion.button
            type="button"
            className={styles.expand}
            onClick={() => setZoomed(true)}
            aria-label={
              isJa
                ? "図をズーム"
                : isZh
                  ? "缩放图表"
                  : isKo
                    ? "다이어그램 확대"
                    : locale === "hi"
                      ? "आरेख ज़ूम करें"
                      : locale === "pt-BR"
                        ? "Ampliar diagrama"
                        : locale === "de"
                          ? "Diagramm vergrößern"
                          : locale === "fr"
                            ? "Agrandir le diagramme"
                            : locale === "es"
                              ? "Ampliar diagrama"
                              : "Zoom diagram"
            }
            whileHover={{ backgroundColor: "#1c1c1c", color: "#fff" }}
            whileTap={{ scale: 0.96 }}
          >
            <svg
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.8"
              aria-hidden="true"
            >
              <circle cx="11" cy="11" r="7"></circle>
              <path d="M21 21l-4.3-4.3M11 8v6M8 11h6"></path>
            </svg>
            <span>
              {isJa
                ? "ズーム"
                : isZh
                  ? "缩放"
                  : isKo
                    ? "확대"
                    : locale === "hi"
                      ? "ज़ूम"
                      : locale === "pt-BR"
                        ? "Ampliar"
                        : locale === "de"
                          ? "Vergrößern"
                          : locale === "fr"
                            ? "Agrandir"
                            : locale === "es"
                              ? "Ampliar"
                              : "Zoom"}
            </span>
          </motion.button>
        )}
      </div>
      {!svg ? (
        <div className={styles.loading} aria-busy="true">
          {isJa
            ? "図を読み込み中…"
            : isZh
              ? "正在加载图表…"
              : isKo
                ? "다이어그램 불러오는 중…"
                : locale === "hi"
                  ? "आरेख लोड हो रहा है…"
                  : locale === "pt-BR"
                    ? "Carregando diagrama…"
                    : locale === "de"
                      ? "Diagramm wird geladen…"
                      : locale === "fr"
                        ? "Chargement du diagramme…"
                        : locale === "es"
                          ? "Cargando diagrama…"
                          : "Loading diagram…"}
        </div>
      ) : (
        <motion.div
          className={styles.diagram}
          initial={{ opacity: 0 }}
          animate={{ opacity: 1 }}
          transition={{ duration: 0.4, ease: "easeOut" }}
          dangerouslySetInnerHTML={{ __html: svg }}
        />
      )}
      <ZoomModal
        open={zoomed}
        onClose={() => setZoomed(false)}
        label={
          isJa
            ? "ズーム表示の図"
            : isZh
              ? "缩放图表视图"
              : isKo
                ? "확대된 다이어그램"
                : locale === "hi"
                  ? "ज़ूम किया गया आरेख"
                  : locale === "pt-BR"
                    ? "Diagrama ampliado"
                    : locale === "de"
                      ? "Vergrößertes Diagramm"
                      : locale === "fr"
                        ? "Diagramme agrandi"
                        : locale === "es"
                          ? "Diagrama ampliado"
                          : "Zoomed diagram"
        }
      >
        {svg && (
          <div
            className={styles.zoomDiagram}
            dangerouslySetInnerHTML={{ __html: svg }}
          />
        )}
      </ZoomModal>
    </div>
  );
}
