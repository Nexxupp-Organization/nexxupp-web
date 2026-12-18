import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";
import { getServerLocale } from "@/features/i18n/server";
import Hero from "@/components/Hero/Hero";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    { title: "Jobs \\ Nexxupp" },
    { title: "求人 \\ Nexxupp" },
    { title: "职位 \\ Nexxupp" }
  );
}

export default async function JobsPage() {
  const locale = await getServerLocale();
  const isJa = locale === "ja";
  const isZh = locale === "zh-CN";
  return (
    <main>
      <Hero
        showPanel={false}
        titleLines={[
          isJa
            ? "Nexxuppのキャリア"
            : isZh
              ? "在 Nexxupp 的职业发展"
              : "Careers at Nexxupp",
        ]}
        subtitle={
          isJa
            ? "私たちのチームに参加し、AIでより確かな未来を築きましょう。"
            : isZh
              ? "加入我们的团队，与 AI 一起构建更可靠的未来。"
              : "Join our team and help build a more dependable future with AI."
        }
      />
    </main>
  );
}
