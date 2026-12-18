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
    { title: "ニュース \\ Nexxupp" }
  );
}

export default async function NewsPage() {
  const locale = await getServerLocale();
  const isJa = locale === "ja";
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
