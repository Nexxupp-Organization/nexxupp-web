import type { Metadata } from "next";
import Hero from "@/components/Hero/Hero";
import HeroImage from "@/components/Hero/HeroImage";
import styles from "./page.module.css";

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
            overlay={
              <span className={styles.overlayContent}>
                <span>Build what’s next with us</span>
                <a className={styles.rolesBtn} href="#open-roles">
                  Explore open roles
                  <svg
                    viewBox="0 0 16 16"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.5"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    aria-hidden="true"
                  >
                    <path d="M3 8h10M9 4l4 4-4 4" />
                  </svg>
                </a>
              </span>
            }
            scrim={false}
          />
        }
      />
    </main>
  );
}
