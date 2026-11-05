import Hero from "@/components/Hero/Hero";
import NewsGrid from "@/components/NewsGrid/NewsGrid";
import TaggedNews from "@/components/TaggedNews/TaggedNews";
import Cta from "@/components/Cta/Cta";
import Footer from "@/components/Footer/Footer";

export default function Home() {
  return (
    <main>
      <Hero />
      <NewsGrid />
      <TaggedNews tag="products" title="Product updates" flushTop />
      <TaggedNews tag="startups" title="Startups" flushTop />
      <Cta />
      <Footer />
    </main>
  );
}
