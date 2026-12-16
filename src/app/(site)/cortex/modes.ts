import type { Metadata } from "next";

interface CortexMode {
  slug: string;
  label: string;
  description: string;
  headline: string;
  subtitle: string;
}

export const CORTEX_MODES: CortexMode[] = [
  {
    slug: "companion",
    label: "Companion",
    description:
      "Cortex Companion is the AI layer that connects your calendar, work station, and files into one context.",
    headline:
      "An intelligent assistant with persistent memory and governed evolution.",
    subtitle:
      "Companion retains context across conversations, learns from your feedback, and improves over time. Every change to its behavior is reviewed and approved by you.",
  },
  {
    slug: "enterprise",
    label: "Enterprise",
    description:
      "Cortex Enterprise brings the Cortex AI layer to your whole organization.",
    headline: "Cortex Enterprise for your whole organization",
    subtitle:
      "Cortex Enterprise brings the Cortex AI layer to your whole organization.",
  },
  {
    slug: "eon",
    label: "Eon",
    description: "Eon is on the way.",
    headline: "Eon",
    subtitle: "Eon is on the way.",
  },
  {
    slug: "forge",
    label: "Forge",
    description:
      "Cortex Forge lets you build with the Cortex platform and its persistent learning memory.",
    headline: "Build with Forge, a persistent learning system",
    subtitle:
      "Cortex Forge lets you build with the Cortex platform and its persistent learning memory.",
  },
];

export function cortexModeHref(slug: string) {
  return `/cortex/${slug}`;
}

export function cortexModeIndex(slug: string): number {
  return CORTEX_MODES.findIndex((mode) => mode.slug === slug);
}

export function cortexModeMetadata(index: number): Metadata {
  const mode = CORTEX_MODES[index];
  return {
    title: `Cortex ${mode.label} \\ Nexxupp`,
    description: mode.description,
  };
}
