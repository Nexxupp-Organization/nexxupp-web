import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";
import Hero from "@/components/Hero/Hero";
import HeroImage from "@/components/Hero/HeroImage";
import NewsGrid from "@/components/NewsGrid/NewsGrid";
import TaggedNews from "@/components/TaggedNews/TaggedNews";
import Announcements from "@/components/Announcements/Announcements";
import Cta from "@/components/Cta/Cta";
import Footer from "@/components/Footer/Footer";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    { title: "Home \\ Nexxupp" },
    { title: "ホーム \\ Nexxupp" }
  );
}

export default function Home() {
  return (
    <main>
      <Hero fillViewport media={<HeroImage />} />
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
