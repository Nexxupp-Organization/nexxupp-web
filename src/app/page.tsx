import Hero from "@/components/Hero/Hero";
import NewsGrid from "@/components/NewsGrid/NewsGrid";
import Cta from "@/components/Cta/Cta";
import Footer from "@/components/Footer/Footer";

export default function Home() {
  return (
    <main>
      <Hero />
      <NewsGrid />
      <Cta />
      <Footer />
    </main>
  );
}
