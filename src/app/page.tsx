import Hero from "@/components/Hero/Hero";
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
        media={
          // Temporary: background video swap for testing (replaces the
          // canvas ribbons). Drop the `media` prop to restore them.
          <video
            src="https://res.cloudinary.com/dzulab559/video/upload/v1796985797/314066_rjftgo.mp4"
            autoPlay
            muted
            loop
            playsInline
            aria-hidden="true"
            style={{
              position: "absolute",
              inset: 0,
              display: "block",
              width: "100%",
              height: "100%",
              objectFit: "cover",
            }}
          />
        }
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
