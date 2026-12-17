import type { Metadata } from "next";
import Hero from "@/components/Hero/Hero";
import HeroImage from "@/components/Hero/HeroImage";

export const metadata: Metadata = {
  title: "Careers - Nexxupp",
};

export default function CareersPage() {
  return (
    <main>
      <Hero
        fillViewport
        titleLines={[
          "Grow your career building",
          <br key="break" />,
          "AI that matters",
        ]}
        subtitle="At Nexxupp, we’re assembling a team of curious, driven people to shape a more dependable future with AI. Bring your craft, own real problems, and grow alongside teammates who care about getting the details right."
        media={
          <HeroImage
            src="https://res.cloudinary.com/dzulab559/image/upload/v1797511682/Serene_Hillside_Path_tfgbkq.png"
            overlay="Build what’s next with us"
            scrim={false}
          />
        }
      />
    </main>
  );
}
