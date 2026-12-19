import type { Metadata } from "next";

interface CortexMode {
  slug: string;
  label: string;
  description: string;
  descriptionJa: string;
  descriptionZh: string;
  descriptionKo: string;
  headline: string;
  headlineJa: string;
  headlineZh: string;
  headlineKo: string;
  subtitle: string;
  subtitleJa: string;
  subtitleZh: string;
  subtitleKo: string;
}

export const CORTEX_MODES: CortexMode[] = [
  {
    slug: "companion",
    label: "Companion",
    description:
      "Cortex Companion is the AI layer that connects your calendar, work station, and files into one context.",
    descriptionJa:
      "Cortex Companionは、カレンダー、ワークステーション、ファイルをひとつのコンテキストに接続するAIレイヤーです。",
    descriptionZh:
      "Cortex Companion 是连接你的日历、工作站和文件，将其整合为统一上下文的 AI 层。",
    descriptionKo:
      "Cortex Companion은 캘린더, 워크스테이션, 파일을 하나의 컨텍스트로 연결하는 AI 레이어입니다.",
    headline:
      "An intelligent assistant with persistent memory and governed evolution.",
    headlineJa:
      "永続的な記憶と統制された進化を備えたインテリジェントアシスタント。",
    headlineZh: "拥有持久记忆与受控进化能力的智能助手。",
    headlineKo: "영구적인 기억과 통제된 진화를 갖춘 지능형 어시스턴트.",
    subtitle:
      "Companion retains context across conversations, learns from your feedback, and improves over time. Every change to its behavior is reviewed and approved by you.",
    subtitleJa:
      "Companionは会話をまたいでコンテキストを保持し、フィードバックから学習し、時間とともに改善します。その動作のあらゆる変更は、あなたが確認し承認します。",
    subtitleZh:
      "Companion 能够跨对话保留上下文，从你的反馈中学习，并随时间不断改进。它行为上的每一次变更都由你审核并批准。",
    subtitleKo:
      "Companion은 대화 전반에 걸쳐 컨텍스트를 유지하고, 피드백을 통해 학습하며, 시간이 지날수록 개선됩니다. 행동의 모든 변경은 사용자가 검토하고 승인합니다.",
  },
  {
    slug: "enterprise",
    label: "Enterprise",
    description:
      "Cortex Enterprise brings the Cortex AI layer to your whole organization.",
    descriptionJa:
      "Cortex Enterpriseは、Cortex AIレイヤーを組織全体に提供します。",
    descriptionZh: "Cortex Enterprise 将 Cortex AI 层带给整个组织。",
    descriptionKo:
      "Cortex Enterprise는 Cortex AI 레이어를 조직 전체에 제공합니다.",
    headline: "Cortex Enterprise for your whole organization",
    headlineJa: "組織全体のためのCortex Enterprise",
    headlineZh: "面向整个组织的 Cortex Enterprise",
    headlineKo: "조직 전체를 위한 Cortex Enterprise",
    subtitle:
      "Cortex Enterprise brings the Cortex AI layer to your whole organization.",
    subtitleJa:
      "Cortex Enterpriseは、Cortex AIレイヤーを組織全体に提供します。",
    subtitleZh: "Cortex Enterprise 将 Cortex AI 层带给整个组织。",
    subtitleKo:
      "Cortex Enterprise는 Cortex AI 레이어를 조직 전체에 제공합니다.",
  },
  {
    slug: "forge",
    label: "Forge",
    description:
      "Cortex Forge lets you build with the Cortex platform and its persistent learning memory.",
    descriptionJa:
      "Cortex Forgeは、Cortexプラットフォームとその永続学習メモリを使って構築できるようにします。",
    descriptionZh:
      "Cortex Forge 让你使用 Cortex 平台及其持久学习记忆进行构建。",
    descriptionKo:
      "Cortex Forge를 사용하면 Cortex 플랫폼과 영구 학습 기억을 기반으로 구축할 수 있습니다.",
    headline: "Build with Forge, a persistent learning system",
    headlineJa: "永続学習システムForgeで構築する",
    headlineZh: "使用持久学习系统 Forge 构建",
    headlineKo: "영구 학습 시스템 Forge로 구축하기",
    subtitle:
      "Cortex Forge lets you build with the Cortex platform and its persistent learning memory.",
    subtitleJa:
      "Cortex Forgeは、Cortexプラットフォームとその永続学習メモリを使って構築できるようにします。",
    subtitleZh:
      "Cortex Forge 让你使用 Cortex 平台及其持久学习记忆进行构建。",
    subtitleKo:
      "Cortex Forge를 사용하면 Cortex 플랫폼과 영구 학습 기억을 기반으로 구축할 수 있습니다.",
  },
  {
    slug: "eon",
    label: "Eon",
    description: "Eon is on the way.",
    descriptionJa: "Eonは近日公開予定です。",
    descriptionZh: "Eon 即将推出。",
    descriptionKo: "Eon이 곧 출시됩니다.",
    headline: "",
    headlineJa: "",
    headlineZh: "",
    headlineKo: "",
    subtitle: "",
    subtitleJa: "",
    subtitleZh: "",
    subtitleKo: "",
  },
];

/** Return the mode copy for the given locale. */
export function localizedCortexMode(mode: CortexMode, locale: string) {
  if (locale === "ja") {
    return {
      ...mode,
      description: mode.descriptionJa,
      headline: mode.headlineJa,
      subtitle: mode.subtitleJa,
    };
  }
  if (locale === "zh-CN") {
    return {
      ...mode,
      description: mode.descriptionZh,
      headline: mode.headlineZh,
      subtitle: mode.subtitleZh,
    };
  }
  if (locale === "ko") {
    return {
      ...mode,
      description: mode.descriptionKo,
      headline: mode.headlineKo,
      subtitle: mode.subtitleKo,
    };
  }
  return mode;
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
