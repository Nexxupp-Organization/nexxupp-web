import type { Metadata } from "next";

interface CortexMode {
  slug: string;
  label: string;
  description: string;
  descriptionJa: string;
  headline: string;
  headlineJa: string;
  subtitle: string;
  subtitleJa: string;
}

export const CORTEX_MODES: CortexMode[] = [
  {
    slug: "companion",
    label: "Companion",
    description:
      "Cortex Companion is the AI layer that connects your calendar, work station, and files into one context.",
    descriptionJa:
      "Cortex Companionは、カレンダー、ワークステーション、ファイルをひとつのコンテキストに接続するAIレイヤーです。",
    headline:
      "An intelligent assistant with persistent memory and governed evolution.",
    headlineJa:
      "永続的な記憶と統制された進化を備えたインテリジェントアシスタント。",
    subtitle:
      "Companion retains context across conversations, learns from your feedback, and improves over time. Every change to its behavior is reviewed and approved by you.",
    subtitleJa:
      "Companionは会話をまたいでコンテキストを保持し、フィードバックから学習し、時間とともに改善します。その動作のあらゆる変更は、あなたが確認し承認します。",
  },
  {
    slug: "enterprise",
    label: "Enterprise",
    description:
      "Cortex Enterprise brings the Cortex AI layer to your whole organization.",
    descriptionJa:
      "Cortex Enterpriseは、Cortex AIレイヤーを組織全体に提供します。",
    headline: "Cortex Enterprise for your whole organization",
    headlineJa: "組織全体のためのCortex Enterprise",
    subtitle:
      "Cortex Enterprise brings the Cortex AI layer to your whole organization.",
    subtitleJa:
      "Cortex Enterpriseは、Cortex AIレイヤーを組織全体に提供します。",
  },
  {
    slug: "forge",
    label: "Forge",
    description:
      "Cortex Forge lets you build with the Cortex platform and its persistent learning memory.",
    descriptionJa:
      "Cortex Forgeは、Cortexプラットフォームとその永続学習メモリを使って構築できるようにします。",
    headline: "Build with Forge, a persistent learning system",
    headlineJa: "永続学習システムForgeで構築する",
    subtitle:
      "Cortex Forge lets you build with the Cortex platform and its persistent learning memory.",
    subtitleJa:
      "Cortex Forgeは、Cortexプラットフォームとその永続学習メモリを使って構築できるようにします。",
  },
  {
    slug: "eon",
    label: "Eon",
    description: "Eon is on the way.",
    descriptionJa: "Eonは近日公開予定です。",
    headline: "",
    headlineJa: "",
    subtitle: "",
    subtitleJa: "",
  },
];

/** Return the mode copy for the given locale. */
export function localizedCortexMode(mode: CortexMode, locale: string) {
  if (locale !== "ja") return mode;
  return {
    ...mode,
    description: mode.descriptionJa,
    headline: mode.headlineJa,
    subtitle: mode.subtitleJa,
  };
}

export function cortexModeHref(slug: string) {
  return `/cortex/${slug}`;
}

export function cortexModeIndex(slug: string): number {
  return CORTEX_MODES.findIndex((mode) => mode.slug === slug);
}

export function cortexModeMetadata(
  index: number,
  locale = "en"
): Metadata {
  const mode = localizedCortexMode(CORTEX_MODES[index], locale);
  return {
    title: `Cortex ${mode.label} \\ Nexxupp`,
    description: mode.description,
  };
}
