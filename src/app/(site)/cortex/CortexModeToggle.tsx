"use client";

import ModeSelector from "@/components/ModeSelector/ModeSelector";
import { useLocale } from "@/features/i18n/useLocale";
import { CORTEX_MODES, cortexModeHref } from "./modes";

export default function CortexModeToggle({ active }: { active: number }) {
  const { locale } = useLocale();
  return (
    <ModeSelector
      modes={CORTEX_MODES.map((mode) => mode.label)}
      hrefs={CORTEX_MODES.map((mode) => cortexModeHref(mode.slug))}
      value={active}
      label={
        locale === "ja"
          ? "Cortex製品"
          : locale === "zh-CN"
            ? "Cortex 产品"
            : locale === "ko"
              ? "Cortex 제품"
              : locale === "hi"
                ? "Cortex उत्पाद"
                : locale === "pt-BR"
                  ? "Produtos Cortex"
                  : locale === "de"
                    ? "Cortex-Produkte"
                    : locale === "fr"
                      ? "Produits Cortex"
                      : locale === "es"
                        ? "Productos Cortex"
                        : "Cortex product"
      }
    />
  );
}
