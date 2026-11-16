import type { Metadata } from "next";
import ApiHero from "./ApiHero";

export const metadata: Metadata = {
  title: "API — Nexxupp",
  description:
    "Cortex is a persistent learning system with memory and precise retrieval.",
};

export default function ApiPage() {
  return (
    <main>
      <ApiHero />
    </main>
  );
}
