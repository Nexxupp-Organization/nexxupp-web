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
    { title: "新闻 \\ Nexxupp" }
  );
}

export default async function NewsPage() {
  const locale = await getServerLocale();
  const isJa = locale === "ja";
  const isZh = locale === "zh-CN";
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
