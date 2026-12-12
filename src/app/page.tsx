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
          // Temporary: image swap for testing (replaces the canvas
          // ribbons). Drop the `media` prop to restore them.
          <>
            <img
              src="https://res.cloudinary.com/dzulab559/image/upload/v1796993428/Blossoms_at_Night_rngkfv.png"
              alt=""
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
            <span
              style={{
                position: "absolute",
                right: 12,
                bottom: 12,
                zIndex: 2,
                display: "inline-flex",
                alignItems: "center",
                gap: 6,
                padding: "6px 10px",
                borderRadius: 999,
                background: "rgba(0, 0, 0, 0.45)",
                backdropFilter: "blur(8px)",
                color: "#fff",
                fontSize: 12,
                lineHeight: 1.2,
                whiteSpace: "nowrap",
              }}
            >
              Created by{" "}
              <a
                href="https://www.lummi.ai/creator/tanzim"
                target="_blank"
                rel="noreferrer"
                style={{
                  color: "inherit",
                  fontWeight: 600,
                  textDecoration: "underline",
                  textUnderlineOffset: 3,
                }}
              >
                Tanzim
              </a>
            </span>
          </>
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
