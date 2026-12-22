import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";
import ApiHero from "./ApiHero";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    {
      title: "API \\ Nexxupp",
      description:
        "Cortex is a persistent learning system with memory and precise retrieval.",
    },
    {
      title: "API \\ Nexxupp",
      description:
        "Cortexは、記憶と精密な検索を備えた永続学習システムです。",
    },
    {
      title: "API \\ Nexxupp",
      description: "Cortex 是一个具备记忆与精准检索能力的持久学习系统。",
    },
    {
      title: "API \\ Nexxupp",
      description:
        "Cortex는 기억과 정밀한 검색을 갖춘 영구 학습 시스템입니다.",
    },
    {
      title: "API \\ Nexxupp",
      description:
        "Cortex एक स्थायी लर्निंग सिस्टम है जिसमें याददाश्त और सटीक खोज है।",
    },
    {
      title: "API \\ Nexxupp",
      description:
        "O Cortex é um sistema de aprendizado persistente com memória e recuperação precisa.",
    },
    {
      title: "API \\ Nexxupp",
      description:
        "Cortex ist ein persistentes Lernsystem mit Gedächtnis und präzisem Abruf.",
    },
    {
      title: "API \\ Nexxupp",
      description:
        "Cortex est un système d’apprentissage persistant doté de mémoire et d’une récupération précise.",
    },
    {
      title: "API \\ Nexxupp",
      description:
        "Cortex es un sistema de aprendizaje persistente con memoria y recuperación precisa.",
    }
  );
}

export default function ApiPage() {
  return (
    <main>
      <ApiHero />
    </main>
  );
}
