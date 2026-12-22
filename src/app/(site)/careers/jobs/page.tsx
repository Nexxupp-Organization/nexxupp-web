import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";
import { getServerLocale } from "@/features/i18n/server";
import Hero from "@/components/Hero/Hero";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    { title: "Jobs \\ Nexxupp" },
    { title: "求人 \\ Nexxupp" },
    { title: "职位 \\ Nexxupp" },
    { title: "채용 공고 \\ Nexxupp" },
    { title: "नौकरियाँ \\ Nexxupp" },
    { title: "Vagas \\ Nexxupp" },
    { title: "Jobs \\ Nexxupp" },
    { title: "Offres d’emploi \\ Nexxupp" },
    { title: "Empleos \\ Nexxupp" }
  );
}

export default async function JobsPage() {
  const locale = await getServerLocale();
  const isJa = locale === "ja";
  const isZh = locale === "zh-CN";
  const isKo = locale === "ko";
  const isHi = locale === "hi";
  const isPt = locale === "pt-BR";
  const isDe = locale === "de";
  const isFr = locale === "fr";
  const isEs = locale === "es";
  return (
    <main>
      <Hero
        showPanel={false}
        titleLines={[
          isJa
            ? "Nexxuppのキャリア"
            : isZh
              ? "在 Nexxupp 的职业发展"
              : isKo
                ? "Nexxupp에서의 커리어"
                : isHi
                  ? "Nexxupp में करियर"
                  : isPt
                    ? "Carreiras na Nexxupp"
                    : isDe
                      ? "Karriere bei Nexxupp"
                      : isFr
                        ? "Carrières chez Nexxupp"
                        : isEs
                          ? "Carreras en Nexxupp"
                          : "Careers at Nexxupp",
        ]}
        subtitle={
          isJa
            ? "私たちのチームに参加し、AIでより確かな未来を築きましょう。"
            : isZh
              ? "加入我们的团队，与 AI 一起构建更可靠的未来。"
              : isKo
                ? "우리 팀에 합류해 AI와 함께 더 신뢰할 수 있는 미래를 만들어 가세요."
                : isHi
                  ? "हमारी टीम से जुड़ें और AI के साथ एक ज़्यादा भरोसेमंद भविष्य बनाने में मदद करें।"
                  : isPt
                    ? "Junte-se à nossa equipe e ajude a construir um futuro mais confiável com IA."
                    : isDe
                      ? "Werde Teil unseres Teams und hilf mit, mit KI eine verlässlichere Zukunft zu gestalten."
                      : isFr
                        ? "Rejoignez notre équipe et contribuez à bâtir un avenir plus fiable grâce à l’IA."
                        : isEs
                          ? "Únete a nuestro equipo y ayuda a construir un futuro más fiable con IA."
                          : "Join our team and help build a more dependable future with AI."
        }
      />
    </main>
  );
}
