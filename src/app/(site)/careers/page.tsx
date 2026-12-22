import type { Metadata } from "next";
import LocalizedLink from "@/features/i18n/LocalizedLink";
import { localizedMetadata } from "@/features/i18n/metadata";
import { getServerLocale } from "@/features/i18n/server";
import Hero from "@/components/Hero/Hero";
import HeroImage from "@/components/Hero/HeroImage";
import Footer from "@/components/Footer/Footer";
import CareersSections from "./CareersSections";
import { CAREERS_HERO_IMAGE } from "./heroImage";
import styles from "./page.module.css";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    { title: "Careers \\ Nexxupp" },
    { title: "採用情報 \\ Nexxupp" },
    { title: "招聘 \\ Nexxupp" },
    { title: "채용 \\ Nexxupp" },
    { title: "करियर \\ Nexxupp" },
    { title: "Carreiras \\ Nexxupp" },
    { title: "Karriere \\ Nexxupp" },
    { title: "Carrières \\ Nexxupp" },
    { title: "Carreras \\ Nexxupp" }
  );
}

export default async function CareersPage() {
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
        fillViewport
        titleLines={
          isJa
            ? [
                "意義あるAIづくりで",
                <br key="break" />,
                "キャリアを伸ばす。",
              ]
            : isZh
              ? [
                  "打造有意义的 AI，",
                  <br key="break" />,
                  "成就你的职业生涯。",
                ]
              : isKo
                ? [
                    "의미 있는 AI를 만들며",
                    <br key="break" />,
                    "커리어를 키워가세요.",
                  ]
                : isHi
                  ? [
                      "सार्थक AI बनाते हुए",
                      <br key="break" />,
                      "अपना करियर आगे बढ़ाएँ।",
                    ]
                  : isPt
                    ? [
                        "Desenvolva sua carreira construindo",
                        <br key="break" />,
                        "IA que faz a diferença.",
                      ]
                    : isDe
                      ? [
                          "Entwickle deine Karriere, indem du",
                          <br key="break" />,
                          "sinnvolle KI baust.",
                        ]
                      : isFr
                        ? [
                            "Développez votre carrière en créant",
                            <br key="break" />,
                            "une IA qui compte.",
                          ]
                        : isEs
                          ? [
                              "Haz crecer tu carrera construyendo",
                              <br key="break" />,
                              "IA que importa.",
                            ]
                          : [
                    "Grow your career building",
                    <br key="break" />,
                    "AI that matters.",
                  ]
        }
        subtitle={
          isJa
            ? "Nexxuppでは、好奇心旺盛で意欲的な人材が集まり、信頼できるAIを構築しています。リモートファーストのチームとして、オーナーシップを持ち、どこからでも有意義な課題を解決し、AIの未来を形づくりながら共に成長します。"
            : isZh
              ? "在 Nexxupp，我们汇聚充满好奇心与抱负的人才，共同打造可靠的 AI。作为一支远程优先的团队，我们主动担责，在任何地方解决有意义的难题，并在塑造 AI 未来的过程中共同成长。"
              : isKo
                ? "Nexxupp에서는 호기심 많고 야심찬 인재들이 모여 신뢰할 수 있는 AI를 구축합니다. 원격 우선 팀으로서 주도권을 갖고 어디서든 의미 있는 문제를 해결하며, AI의 미래를 함께 만들어가며 성장합니다."
                : isHi
                  ? "Nexxupp में हम जिज्ञासु और महत्वाकांक्षी लोगों को एक साथ लाकर भरोसेमंद AI बना रहे हैं। रिमोट-फ़र्स्ट टीम के रूप में हम ज़िम्मेदारी लेते हैं, कहीं से भी सार्थक समस्याओं का समाधान करते हैं और AI के भविष्य को संवारते हुए साथ मिलकर आगे बढ़ते हैं।"
                : isPt
                  ? "Na Nexxupp, reunimos pessoas curiosas e ambiciosas para construir uma IA confiável. Como uma equipe que prioriza o trabalho remoto, assumimos a responsabilidade, resolvemos problemas significativos de qualquer lugar e crescemos juntos enquanto moldamos o futuro da IA."
                  : isDe
                    ? "Bei Nexxupp bringen wir neugierige, ehrgeizige Menschen zusammen, um verlässliche KI zu bauen. Als Remote-First-Team übernehmen wir Verantwortung, lösen von überall aus bedeutende Probleme und wachsen gemeinsam, während wir die Zukunft der KI gestalten."
                    : isFr
                      ? "Chez Nexxupp, nous réunissons des personnes curieuses et ambitieuses pour construire une IA fiable. En tant qu’équipe privilégiant le télétravail, nous prenons nos responsabilités, résolvons des problèmes importants depuis n’importe où et grandissons ensemble tout en façonnant l’avenir de l’IA."
                      : isEs
                        ? "En Nexxupp reunimos a personas curiosas y ambiciosas para construir una IA fiable. Como equipo que prioriza el trabajo remoto, asumimos la responsabilidad, resolvemos problemas importantes desde cualquier lugar y crecemos juntos mientras damos forma al futuro de la IA."
                        : "At Nexxupp, we’re bringing together curious, ambitious people to build dependable AI. As a remote-first team, we take ownership, solve meaningful problems from anywhere, and grow together while shaping the future of AI."
        }
        media={
          <HeroImage
            src={CAREERS_HERO_IMAGE}
            overlay={
              <span className={styles.overlayContent}>
                <span>
                  {isJa
                    ? "次の未来を、私たちと一緒に創る。"
                    : isZh
                      ? "与我们一起创造下一个未来。"
                      : isKo
                        ? "우리와 함께 다음 미래를 만들어 보세요."
                        : isHi
                          ? "हमारे साथ अगला भविष्य बनाएँ।"
                          : isPt
                            ? "Construa o que vem a seguir com a gente."
                            : isDe
                              ? "Baue mit uns das, was als Nächstes kommt."
                              : isFr
                                ? "Construisez avec nous ce qui vient ensuite."
                                : isEs
                                  ? "Construye lo que viene con nosotros."
                                  : "Build what’s next with us."}
                </span>
                <LocalizedLink className={styles.rolesBtn} href="/careers/jobs">
                  {isJa
                    ? "募集職種を見る"
                    : isZh
                      ? "查看开放职位"
                      : isKo
                        ? "열린 직무 살펴보기"
                        : isHi
                          ? "खुली भूमिकाएँ देखें"
                          : isPt
                            ? "Ver vagas abertas"
                            : isDe
                              ? "Offene Stellen entdecken"
                              : isFr
                                ? "Découvrir les postes ouverts"
                                : isEs
                                  ? "Explorar puestos abiertos"
                                  : "Explore open roles"}
                  <svg
                    viewBox="0 0 16 16"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.5"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    aria-hidden="true"
                  >
                    <path d="M3 8h10M9 4l4 4-4 4" />
                  </svg>
                </LocalizedLink>
              </span>
            }
            scrim={false}
          />
        }
      />
      <CareersSections />
      <Footer />
    </main>
  );
}
