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
    { title: "ホーム \\ Nexxupp" },
    { title: "首页 \\ Nexxupp" },
    { title: "홈 \\ Nexxupp" },
    { title: "होम \\ Nexxupp" },
    { title: "Início \\ Nexxupp" },
    { title: "Startseite \\ Nexxupp" },
    { title: "Accueil \\ Nexxupp" },
    { title: "Inicio \\ Nexxupp" }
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
        titleJa="製品アップデート"
        titleZh="产品更新"
        titleKo="제품 업데이트"
        titleHi="उत्पाद अपडेट"
        titlePt="Atualizações do produto"
        titleDe="Produkt-Updates"
        titleFr="Mises à jour produit"
        titleEs="Actualizaciones del producto"
        viewAllHref="/news?tag=product"
        flushTop
      />
      <Announcements flushTop />
      <TaggedNews
        tag="startups"
        title="Startups"
        titleJa="スタートアップ"
        titleZh="初创企业"
        titleKo="스타트업"
        titleHi="स्टार्टअप्स"
        titlePt="Startups"
        titleDe="Startups"
        titleFr="Startups"
        titleEs="Startups"
        viewAllHref="/news?tag=startups"
        flushTop
      />
      <Cta />
      <Footer />
    </main>
  );
}
