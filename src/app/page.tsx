import Hero from "@/components/Hero/Hero";
import HeroVideo from "@/components/Hero/HeroVideo";
import NewsGrid from "@/components/NewsGrid/NewsGrid";
import TaggedNews from "@/components/TaggedNews/TaggedNews";
import Announcements from "@/components/Announcements/Announcements";
import Cta from "@/components/Cta/Cta";
import Footer from "@/components/Footer/Footer";

export default function Home() {
  return (
    <main>
      <Hero
        fillViewport
        // Temporary: background video with a play/pause control (replaces the
        // canvas ribbons). Drop the `media` prop to restore them.
        media={<HeroVideo />}
      />
      <NewsGrid />
      <TaggedNews
        tag="product"
        title="Product updates"
        viewAllHref="/news?tag=product"
        flushTop
      />
      <Announcements flushTop />
      <TaggedNews
        tag="startups"
        title="Startups"
        viewAllHref="/news?tag=startups"
        flushTop
      />
      <Cta />
      <Footer />
    </main>
  );
}
