import Hero from "@/components/Hero/Hero";
import HeroNewsMedia from "@/components/Hero/HeroNewsMedia";
import NewsFilter from "@/components/NewsFilter/NewsFilter";
import NewsList from "@/components/NewsList/NewsList";
import Footer from "@/components/Footer/Footer";

export default function NewsPage() {
  return (
    <main>
      <Hero
        media={<HeroNewsMedia />}
        belowHeader={<NewsFilter />}
        titleLines={[
          "Latest news & product updates",
          <br />,
          "from the Nexxupp team",
        ]}
        subtitle={
          <>
            We share announcements, releases, and insights so you stay informed on
            every step of our journey.
          </>
        }
      />
      <NewsList />
      <Footer />
    </main>
  );
}