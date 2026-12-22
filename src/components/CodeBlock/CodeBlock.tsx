"use client";

import { useState } from "react";
import { motion } from "framer-motion";
import { useLocale } from "@/features/i18n/useLocale";
import { SyntaxHighlighter, vscDarkPlus } from "./prism";
import styles from "./CodeBlock.module.css";
import ZoomModal from "../ZoomModal/ZoomModal";
import { PLAIN_LANGS, isHighlightLang } from "./code-lang";

interface CodeBlockProps {
  language: string;
  code: string;
}

/**
 * Fenced code block with header (language + copy) and line-number gutter.
 * Plain/diagram languages skip highlighting and the gutter so ASCII
 * alignment stays intact.
 */
export default function CodeBlock({ language, code }: CodeBlockProps) {
  const { locale } = useLocale();
  const isJa = locale === "ja";
  const isZh = locale === "zh-CN";
  const isKo = locale === "ko";
  const [copied, setCopied] = useState(false);
  const [zoomed, setZoomed] = useState(false);
  const highlight = isHighlightLang(language);
  const showGutter = highlight && !PLAIN_LANGS.has(language);
  const lineCount = code.split("\n").length;

  async function copy() {
    try {
      await navigator.clipboard.writeText(code);
    } catch {
      // Fallback for non-secure contexts.
      const ta = document.createElement("textarea");
      ta.value = code;
      ta.style.position = "fixed";
      ta.style.opacity = "0";
      document.body.appendChild(ta);
      ta.select();
      try {
        document.execCommand("copy");
      } catch {
        // Copy unavailable — leave label unchanged.
        document.body.removeChild(ta);
        return;
      }
      document.body.removeChild(ta);
    }
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1500);
  }

  return (
    <div className={styles.block}>
      <div className={styles.header}>
        <span className={styles.language}>{language}</span>
        <div className={styles.actions}>
          <motion.button
            type="button"
            className={styles.expand}
            onClick={() => setZoomed(true)}
            aria-label={
              isJa
                ? "コードブロックをズーム"
                : isZh
                  ? "缩放代码块"
                  : isKo
                    ? "코드 블록 확대"
                    : locale === "hi"
                      ? "कोड ब्लॉक ज़ूम करें"
                      : locale === "pt-BR"
                        ? "Ampliar bloco de código"
                        : locale === "de"
                          ? "Codeblock vergrößern"
                          : locale === "fr"
                            ? "Agrandir le bloc de code"
                            : locale === "es"
                              ? "Ampliar bloque de código"
                              : "Zoom code block"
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
          <motion.button
            type="button"
            className={styles.copy}
            onClick={copy}
            aria-label={
              isJa
                ? "コードをクリップボードにコピー"
                : isZh
                  ? "复制代码到剪贴板"
                  : isKo
                    ? "코드를 클립보드에 복사"
                    : locale === "hi"
                      ? "कोड को क्लिपबोर्ड पर कॉपी करें"
                      : locale === "pt-BR"
                        ? "Copiar código para a área de transferência"
                        : locale === "de"
                          ? "Code in die Zwischenablage kopieren"
                          : locale === "fr"
                            ? "Copier le code dans le presse-papiers"
                            : locale === "es"
                              ? "Copiar código al portapapeles"
                              : "Copy code to clipboard"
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
              <rect x="9" y="9" width="11" height="11" rx="2"></rect>
              <path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"></path>
            </svg>
            <span>
              {copied
                ? isJa
                  ? "コピーしました"
                  : isZh
                    ? "已复制"
                    : isKo
                      ? "복사됨"
                      : locale === "hi"
                        ? "कॉपी हो गया"
                        : locale === "pt-BR"
                          ? "Copiado"
                          : locale === "de"
                            ? "Kopiert"
                            : locale === "fr"
                              ? "Copié"
                              : locale === "es"
                                ? "Copiado"
                                : "Copied"
                : isJa
                  ? "コピー"
                  : isZh
                    ? "复制"
                    : isKo
                      ? "복사"
                      : locale === "hi"
                        ? "कॉपी करें"
                        : locale === "pt-BR"
                          ? "Copiar"
                          : locale === "de"
                            ? "Kopieren"
                            : locale === "fr"
                              ? "Copier"
                              : locale === "es"
                                ? "Copiar"
                                : "Copy"}
            </span>
          </motion.button>
        </div>
      </div>
      <div className={styles.container}>
        {showGutter && (
          <div className={styles.gutter} aria-hidden="true">
            {Array.from({ length: lineCount }, (_, i) => (
              <span key={i + 1}>{i + 1}</span>
            ))}
          </div>
        )}
        {highlight ? (
          <SyntaxHighlighter
            language={language}
            style={vscDarkPlus}
            customStyle={{
              margin: 0,
              padding: "18px 20px",
              background: "transparent",
              border: 0,
              borderRadius: 0,
              boxShadow: "none",
              minWidth: "max-content",
              flex: 1,
              fontSize: 13,
              lineHeight: 1.7,
            }}
            codeTagProps={{ style: { background: "transparent" } }}
            showLineNumbers={false}
          >
            {code}
          </SyntaxHighlighter>
        ) : (
          <pre className={styles.code}>
            <code className={styles.codeInner}>{code}</code>
          </pre>
        )}
      </div>
      <ZoomModal
        open={zoomed}
        onClose={() => setZoomed(false)}
        label={
          isJa
            ? `ズーム表示: ${language} コードブロック`
            : isZh
              ? `缩放视图：${language} 代码块`
              : isKo
                ? `확대 보기: ${language} 코드 블록`
                : locale === "hi"
                  ? `ज़ूम व्यू: ${language} कोड ब्लॉक`
                  : locale === "pt-BR"
                    ? `Visualização ampliada do bloco de código ${language}`
                    : locale === "de"
                      ? `Vergrößerte Ansicht: ${language}-Codeblock`
                      : locale === "fr"
                        ? `Vue agrandie du bloc de code ${language}`
                        : locale === "es"
                          ? `Vista ampliada del bloque de código ${language}`
                          : `Zoomed ${language} code block`
        }
      >
        <div className={styles.zoomBody}>
          {highlight ? (
            <SyntaxHighlighter
              language={language}
              style={vscDarkPlus}
              customStyle={{
                margin: 0,
                padding: 0,
                background: "transparent",
                border: 0,
                fontSize: 14,
                lineHeight: 1.8,
              }}
              codeTagProps={{ style: { background: "transparent" } }}
              showLineNumbers={false}
            >
              {code}
            </SyntaxHighlighter>
          ) : (
            <pre className={styles.zoomCode}>
              <code>{code}</code>
            </pre>
          )}
        </div>
      </ZoomModal>
    </div>
  );
}
