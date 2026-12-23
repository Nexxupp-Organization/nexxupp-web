import type { Metadata } from "next";

interface CortexMode {
  slug: string;
  label: string;
  description: string;
  descriptionJa: string;
  descriptionZh: string;
  descriptionKo: string;
  descriptionHi: string;
  descriptionPt: string;
  descriptionDe: string;
  descriptionFr: string;
  descriptionEs: string;
  headline: string;
  headlineJa: string;
  headlineZh: string;
  headlineKo: string;
  headlineHi: string;
  headlinePt: string;
  headlineDe: string;
  headlineFr: string;
  headlineEs: string;
  subtitle: string;
  subtitleJa: string;
  subtitleZh: string;
  subtitleKo: string;
  subtitleHi: string;
  subtitlePt: string;
  subtitleDe: string;
  subtitleFr: string;
  subtitleEs: string;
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
    descriptionHi:
      "Cortex Companion आपके कैलेंडर, वर्कस्टेशन और फ़ाइलों को एक ही कॉन्टेक्स्ट में जोड़ने वाली AI परत है।",
    descriptionPt:
      "O Cortex Companion é a camada de IA que conecta seu calendário, estação de trabalho e arquivos em um único contexto.",
    descriptionDe:
      "Cortex Companion ist die KI-Schicht, die deinen Kalender, deinen Arbeitsplatz und deine Dateien in einem gemeinsamen Kontext verbindet.",
    descriptionFr:
      "Cortex Companion est la couche d’IA qui relie votre calendrier, votre poste de travail et vos fichiers dans un seul contexte.",
    descriptionEs:
      "Cortex Companion es la capa de IA que conecta tu calendario, tu puesto de trabajo y tus archivos en un único contexto.",
    headline:
      "An intelligent assistant with persistent memory and governed evolution.",
    headlineJa:
      "永続的な記憶と統制された進化を備えたインテリジェントアシスタント。",
    headlineZh: "拥有持久记忆与受控进化能力的智能助手。",
    headlineKo: "영구적인 기억과 통제된 진화를 갖춘 지능형 어시스턴트.",
    headlineHi: "स्थायी याददाश्त और नियंत्रित विकास वाला एक बुद्धिमान सहायक।",
    headlinePt:
      "Um assistente inteligente com memória persistente e evolução governada.",
    headlineDe:
      "Ein intelligenter Assistent mit dauerhaftem Gedächtnis und kontrollierter Weiterentwicklung.",
    headlineFr:
      "Un assistant intelligent doté d’une mémoire persistante et d’une évolution encadrée.",
    headlineEs:
      "Un asistente inteligente con memoria persistente y evolución controlada.",
    subtitle:
      "Companion retains context across conversations, learns from your feedback, and improves over time. Every change to its behavior is reviewed and approved by you.",
    subtitleJa:
      "Companionは会話をまたいでコンテキストを保持し、フィードバックから学習し、時間とともに改善します。その動作のあらゆる変更は、あなたが確認し承認します。",
    subtitleZh:
      "Companion 能够跨对话保留上下文，从你的反馈中学习，并随时间不断改进。它行为上的每一次变更都由你审核并批准。",
    subtitleKo:
      "Companion은 대화 전반에 걸쳐 컨텍스트를 유지하고, 피드백을 통해 학습하며, 시간이 지날수록 개선됩니다. 행동의 모든 변경은 사용자가 검토하고 승인합니다.",
    subtitleHi:
      "Companion बातचीत के दौरान संदर्भ बनाए रखता है, आपकी प्रतिक्रिया से सीखता है और समय के साथ बेहतर होता जाता है। उसके व्यवहार में हर बदलाव आपकी समीक्षा और स्वीकृति से होता है।",
    subtitlePt:
      "O Companion mantém o contexto entre conversas, aprende com seu feedback e melhora com o tempo. Toda mudança em seu comportamento é revisada e aprovada por você.",
    subtitleDe:
      "Companion behält den Kontext über Gespräche hinweg, lernt aus deinem Feedback und verbessert sich mit der Zeit. Jede Änderung seines Verhaltens wird von dir überprüft und freigegeben.",
    subtitleFr:
      "Companion conserve le contexte d’une conversation à l’autre, apprend de vos retours et s’améliore au fil du temps. Chaque changement de son comportement est examiné et approuvé par vous.",
    subtitleEs:
      "Companion conserva el contexto entre conversaciones, aprende de tus comentarios y mejora con el tiempo. Cada cambio en su comportamiento lo revisas y apruebas tú.",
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
    descriptionHi:
      "Cortex Enterprise आपके पूरे संगठन तक Cortex AI परत ले आता है।",
    descriptionPt:
      "O Cortex Enterprise leva a camada de IA do Cortex para toda a sua organização.",
    descriptionDe:
      "Cortex Enterprise bringt die Cortex-KI-Schicht in dein gesamtes Unternehmen.",
    descriptionFr:
      "Cortex Enterprise apporte la couche d’IA Cortex à l’ensemble de votre organisation.",
    descriptionEs:
      "Cortex Enterprise lleva la capa de IA de Cortex a toda tu organización.",
    headline: "Cortex Enterprise for your whole organization",
    headlineJa: "組織全体のためのCortex Enterprise",
    headlineZh: "面向整个组织的 Cortex Enterprise",
    headlineKo: "조직 전체를 위한 Cortex Enterprise",
    headlineHi: "आपके पूरे संगठन के लिए Cortex Enterprise",
    headlinePt: "Cortex Enterprise para toda a sua organização",
    headlineDe: "Cortex Enterprise für dein gesamtes Unternehmen",
    headlineFr: "Cortex Enterprise pour toute votre organisation",
    headlineEs: "Cortex Enterprise para toda tu organización",
    subtitle:
      "Cortex Enterprise brings the Cortex AI layer to your whole organization.",
    subtitleJa:
      "Cortex Enterpriseは、Cortex AIレイヤーを組織全体に提供します。",
    subtitleZh: "Cortex Enterprise 将 Cortex AI 层带给整个组织。",
    subtitleKo:
      "Cortex Enterprise는 Cortex AI 레이어를 조직 전체에 제공합니다.",
    subtitleHi:
      "Cortex Enterprise आपके पूरे संगठन तक Cortex AI परत ले आता है।",
    subtitlePt:
      "O Cortex Enterprise leva a camada de IA do Cortex para toda a sua organização.",
    subtitleDe:
      "Cortex Enterprise bringt die Cortex-KI-Schicht in dein gesamtes Unternehmen.",
    subtitleFr:
      "Cortex Enterprise apporte la couche d’IA Cortex à l’ensemble de votre organisation.",
    subtitleEs:
      "Cortex Enterprise lleva la capa de IA de Cortex a toda tu organización.",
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
    descriptionHi:
      "Cortex Forge आपको Cortex प्लेटफ़ॉर्म और उसकी स्थायी लर्निंग मेमोरी के साथ बनाने देता है।",
    descriptionPt:
      "O Cortex Forge permite construir com a plataforma Cortex e sua memória de aprendizado persistente.",
    descriptionDe:
      "Mit Cortex Forge baust du mit der Cortex-Plattform und ihrem dauerhaften Lern-Gedächtnis.",
    descriptionFr:
      "Cortex Forge vous permet de construire avec la plateforme Cortex et sa mémoire d’apprentissage persistante.",
    descriptionEs:
      "Cortex Forge te permite construir con la plataforma Cortex y su memoria de aprendizaje persistente.",
    headline: "Build with Forge, a persistent learning system",
    headlineJa: "永続学習システムForgeで構築する",
    headlineZh: "使用持久学习系统 Forge 构建",
    headlineKo: "영구 학습 시스템 Forge로 구축하기",
    headlineHi: "स्थायी लर्निंग सिस्टम Forge के साथ बनाएँ",
    headlinePt: "Construa com o Forge, um sistema de aprendizado persistente",
    headlineDe: "Baue mit Forge, einem dauerhaften Lernsystem",
    headlineFr: "Construisez avec Forge, un système d’apprentissage persistant",
    headlineEs: "Construye con Forge, un sistema de aprendizaje persistente",
    subtitle:
      "Cortex Forge lets you build with the Cortex platform and its persistent learning memory.",
    subtitleJa:
      "Cortex Forgeは、Cortexプラットフォームとその永続学習メモリを使って構築できるようにします。",
    subtitleZh:
      "Cortex Forge 让你使用 Cortex 平台及其持久学习记忆进行构建。",
    subtitleKo:
      "Cortex Forge를 사용하면 Cortex 플랫폼과 영구 학습 기억을 기반으로 구축할 수 있습니다.",
    subtitleHi:
      "Cortex Forge आपको Cortex प्लेटफ़ॉर्म और उसकी स्थायी लर्निंग मेमोरी के साथ बनाने देता है।",
    subtitlePt:
      "O Cortex Forge permite construir com a plataforma Cortex e sua memória de aprendizado persistente.",
    subtitleDe:
      "Mit Cortex Forge baust du mit der Cortex-Plattform und ihrem dauerhaften Lern-Gedächtnis.",
    subtitleFr:
      "Cortex Forge vous permet de construire avec la plateforme Cortex et sa mémoire d’apprentissage persistante.",
    subtitleEs:
      "Cortex Forge te permite construir con la plataforma Cortex y su memoria de aprendizaje persistente.",
  },
  {
    slug: "eon",
    label: "Eon",
    description: "Eon is on the way.",
    descriptionJa: "Eonは近日公開予定です。",
    descriptionZh: "Eon 即将推出。",
    descriptionKo: "Eon이 곧 출시됩니다.",
    descriptionHi: "Eon जल्द ही आ रहा है।",
    descriptionPt: "O Eon está a caminho.",
    descriptionDe: "Eon ist unterwegs.",
    descriptionFr: "Eon arrive bientôt.",
    descriptionEs: "Eon está en camino.",
    headline: "",
    headlineJa: "",
    headlineZh: "",
    headlineKo: "",
    headlineHi: "",
    headlinePt: "",
    headlineDe: "",
    headlineFr: "",
    headlineEs: "",
    subtitle: "",
    subtitleJa: "",
    subtitleZh: "",
    subtitleKo: "",
    subtitleHi: "",
    subtitlePt: "",
    subtitleDe: "",
    subtitleFr: "",
    subtitleEs: "",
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
  if (locale === "hi") {
    return {
      ...mode,
      description: mode.descriptionHi,
      headline: mode.headlineHi,
      subtitle: mode.subtitleHi,
    };
  }
  if (locale === "pt-BR") {
    return {
      ...mode,
      description: mode.descriptionPt,
      headline: mode.headlinePt,
      subtitle: mode.subtitlePt,
    };
  }
  if (locale === "de") {
    return {
      ...mode,
      description: mode.descriptionDe,
      headline: mode.headlineDe,
      subtitle: mode.subtitleDe,
    };
  }
  if (locale === "fr") {
    return {
      ...mode,
      description: mode.descriptionFr,
      headline: mode.headlineFr,
      subtitle: mode.subtitleFr,
    };
  }
  if (locale === "es") {
    return {
      ...mode,
      description: mode.descriptionEs,
      headline: mode.headlineEs,
      subtitle: mode.subtitleEs,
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
