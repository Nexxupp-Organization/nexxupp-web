import type { Metadata } from "next";
import LocalizedLink from "@/features/i18n/LocalizedLink";
import { localizedMetadata } from "@/features/i18n/metadata";
import Hero from "@/components/Hero/Hero";
import HeroImage from "@/components/Hero/HeroImage";
import Footer from "@/components/Footer/Footer";
import CareersSections from "./CareersSections";
import { CAREERS_HERO_IMAGE } from "./heroImage";
import styles from "./page.module.css";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    { title: "Careers \\ Nexxupp" },
    { title: "採用情報 \\ Nexxupp" }
  );
}

export default function CareersPage() {
  return (
    <main>
      <Hero
        fillViewport
        titleLines={[
          "Grow your career building",
          <br key="break" />,
          "AI that matters.",
        ]}
        subtitle="At Nexxupp, we’re bringing together curious, ambitious people to build dependable AI. As a remote-first team, we take ownership, solve meaningful problems from anywhere, and grow together while shaping the future of AI."
        media={
          <HeroImage
            src={CAREERS_HERO_IMAGE}
            overlay={
              <span className={styles.overlayContent}>
                <span>Build what’s next with us.</span>
                <LocalizedLink className={styles.rolesBtn} href="/careers/jobs">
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
                </LocalizedLink>
              </span>
            }
            scrim={false}
          />
        }
      />
      <CareersSections />
      <Footer />
    </main>
  );
}
