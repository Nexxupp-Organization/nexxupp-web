"use client";

import Image from "next/image";
import { motion } from "framer-motion";
import { useLocale } from "@/features/i18n/useLocale";
import { getHeroImageSrc } from "@/components/Hero/HeroImage";
import styles from "./Cta.module.css";

interface CtaProps {
  /** Section copy. Defaults to the site-wide closing tile. */
  title?: string;
  /** Destination of the button. */
  href?: string;
  label?: string;
}

export default function Cta({
  title,
  href = "#download",
  label,
}: CtaProps = {}) {
  const { locale } = useLocale();
  const resolvedTitle =
    title ??
    (locale === "ja"
      ? "NEXXUPPを始めよう"
      : locale === "zh-CN"
        ? "开始使用 NEXXUPP"
        : locale === "ko"
          ? "NEXXUPP 시작하기"
          : locale === "hi"
            ? "NEXXUPP के साथ शुरू करें"
            : locale === "pt-BR"
              ? "Comece com a NEXXUPP"
              : locale === "de"
                ? "Starte mit NEXXUPP"
                : locale === "fr"
                  ? "Commencez avec NEXXUPP"
                  : locale === "es"
                    ? "Empieza con NEXXUPP"
                    : "Get started with NEXXUPP");
  const resolvedLabel =
    label ??
    (locale === "ja"
      ? "ダウンロード"
      : locale === "zh-CN"
        ? "下载"
        : locale === "ko"
          ? "다운로드"
          : locale === "hi"
            ? "डाउनलोड"
            : locale === "pt-BR"
              ? "Baixar"
              : locale === "de"
                ? "Herunterladen"
                : locale === "fr"
                  ? "Télécharger"
                  : locale === "es"
                    ? "Descargar"
                    : "Download");
  return (
    <section className={styles.wrap}>
      <div className={styles.cta}>
        {/* Test background image (same seasonal shot as the hero). Swap the
            img/scrim out to restore the plain tile. */}
        <Image
          className={styles.bg}
          src={getHeroImageSrc()}
          alt=""
          aria-hidden="true"
          fill
          sizes="100vw"
        />
        <div className={styles.scrim} aria-hidden="true" />
        <h2>{resolvedTitle}</h2>
        <motion.a href={href} whileTap={{ scale: 0.97 }}>
          {resolvedLabel}
          <svg
            viewBox="0 0 16 16"
            fill="none"
            stroke="currentColor"
            strokeWidth="1.5"
            strokeLinecap="round"
            strokeLinejoin="round"
            aria-hidden="true"
          >
            <path d="M3 8h10M9 4l4 4-4 4" />
          </svg>
        </motion.a>
      </div>
    </section>
  );
}
