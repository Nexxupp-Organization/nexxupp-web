import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";
import { getServerLocale } from "@/features/i18n/server";
import Hero from "@/components/Hero/Hero";
import HeroNewsMedia from "@/components/Hero/HeroNewsMedia";
import NewsFilter from "@/components/NewsFilter/NewsFilter";
import NewsList from "@/components/NewsList/NewsList";
import Footer from "@/components/Footer/Footer";
import { NewsPageProvider } from "@/features/news/NewsPageContext";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    { title: "News \\ Nexxupp" },
    { title: "ニュース \\ Nexxupp" },
    { title: "新闻 \\ Nexxupp" },
    { title: "뉴스 \\ Nexxupp" },
    { title: "समाचार \\ Nexxupp" },
    { title: "Notícias \\ Nexxupp" },
    { title: "Neuigkeiten \\ Nexxupp" },
    { title: "Actualités \\ Nexxupp" },
    { title: "Noticias \\ Nexxupp" }
  );
}

export default async function NewsPage() {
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
      <NewsPageProvider>
        <Hero
          media={<HeroNewsMedia />}
          belowHeader={<NewsFilter />}
          titleLines={
            isJa
              ? [
                  "最新のニュースと製品アップデート",
                  <br key="break" />,
                  "Nexxuppチームから",
                ]
              : isZh
                ? [
                    "最新新闻与产品动态",
                    <br key="break" />,
                    "来自 Nexxupp 团队",
                  ]
                : isKo
                  ? [
                      "최신 뉴스와 제품 업데이트",
                      <br key="break" />,
                      "Nexxupp 팀에서 전해드립니다",
                    ]
                  : isHi
                    ? [
                        "नवीनतम समाचार और उत्पाद अपडेट",
                        <br key="break" />,
                        "Nexxupp टीम की ओर से",
                      ]
                    : isPt
                      ? [
                          "Últimas notícias e atualizações",
                          <br key="break" />,
                          "de produtos da equipe Nexxupp",
                        ]
                      : isDe
                        ? [
                            "Neueste Nachrichten und Produkt-Updates",
                            <br key="break" />,
                            "vom Nexxupp-Team",
                          ]
                        : isFr
                          ? [
                              "Dernières actualités et mises à jour produit",
                              <br key="break" />,
                              "de l’équipe Nexxupp",
                            ]
                          : isEs
                            ? [
                                "Últimas noticias y actualizaciones de producto",
                                <br key="break" />,
                                "del equipo de Nexxupp",
                              ]
                            : [
                      "Latest news & product updates",
                      <br key="break" />,
                      "from the Nexxupp team",
                    ]
          }
          subtitle={
            isJa ? (
              <>
                私たちの歩みのあらゆるステップについて、お知らせやリリース、
                インサイトをお届けします。
              </>
            ) : isZh ? (
              <>
                我们分享公告、发布与洞察，让你随时了解我们旅程的每一步。
              </>
            ) : isKo ? (
              <>
                공지, 릴리스, 인사이트를 공유하며 우리 여정의 모든 단계를
                함께 알려드립니다.
              </>
            ) : isHi ? (
              <>
                हम घोषणाएँ, रिलीज़ और इनसाइट्स साझा करते हैं ताकि आप हमारी
                यात्रा के हर कदम से अपडेट रहें।
              </>
            ) : isPt ? (
              <>
                Compartilhamos anúncios, lançamentos e insights para que você
                acompanhe cada passo da nossa jornada.
              </>
            ) : isDe ? (
              <>
                Wir teilen Ankündigungen, Releases und Einblicke, damit du bei
                jedem Schritt unserer Reise auf dem Laufenden bleibst.
              </>
            ) : isFr ? (
              <>
                Nous partageons des annonces, des lancements et des analyses
                pour que vous restiez informé à chaque étape de notre parcours.
              </>
            ) : isEs ? (
              <>
                Compartimos anuncios, lanzamientos y análisis para que estés al
                tanto de cada paso de nuestro recorrido.
              </>
            ) : (
              <>
                We share announcements, releases, and insights so you stay
                informed on every step of our journey.
              </>
            )
          }
        />
        <NewsList />
      </NewsPageProvider>
      <Footer />
    </main>
  );
}
