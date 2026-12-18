import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";
import { getServerLocale } from "@/features/i18n/server";
import Hero from "@/components/Hero/Hero";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    { title: "Jobs \\ Nexxupp" },
    { title: "求人 \\ Nexxupp" }
  );
}

export default async function JobsPage() {
  const locale = await getServerLocale();
  const isJa = locale === "ja";
  return (
    <main>
      <Hero
        showPanel={false}
        titleLines={[isJa ? "Nexxuppのキャリア" : "Careers at Nexxupp"]}
        subtitle={
          isJa
            ? "私たちのチームに参加し、AIでより確かな未来を築きましょう。"
            : "Join our team and help build a more dependable future with AI."
        }
      />
    </main>
  );
}
