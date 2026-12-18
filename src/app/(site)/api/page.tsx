import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";
import ApiHero from "./ApiHero";
import Footer from "@/components/Footer/Footer";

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
    }
  );
}

export default function ApiPage() {
  return (
    <main>
      <ApiHero />
      <Footer />
    </main>
  );
}
