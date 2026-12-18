import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";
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

export default function NewsPage() {
  return (
    <main>
      <NewsPageProvider>
        <Hero
          media={<HeroNewsMedia />}
          belowHeader={<NewsFilter />}
          titleLines={[
            "Latest news & product updates",
            <br key="break" />,
            "from the Nexxupp team",
          ]}
          subtitle={
            <>
              We share announcements, releases, and insights so you stay informed
              on every step of our journey.
            </>
          }
        />
        <NewsList />
      </NewsPageProvider>
      <Footer />
    </main>
  );
}
