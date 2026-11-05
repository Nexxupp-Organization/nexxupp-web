import type { Metadata } from "next";
import type { CSSProperties } from "react";
import Image from "next/image";
import Hero from "@/components/Hero/Hero";
import styles from "./page.module.css";

export const metadata: Metadata = {
  title: "Products — Nexxupp",
  description:
    "Calendars, work stations, and personal storage share one account and one context, with Cortex AI connecting the dots.",
};

export default function ProductsPage() {
  const underline: CSSProperties = {
    textDecoration: "underline",
    textDecorationThickness: "3px",
    textUnderlineOffset: "6px",
  };

  return (
    <main className={styles.page}>
      <Hero
        titleLines={[
          <span key="every" style={underline}>
            Every tool
          </span>,
          " your team needs",
          <br key="break" />,
          <span key="together" style={underline}>
            working together
          </span>,
          " as one",
        ]}
        subtitle={
          <>
            Calendars, work stations, and personal storage share one account
            and one context — with Cortex AI connecting the dots, so nothing
            falls between apps.
          </>
        }
        media={
          <div className={styles.imageStage}>
            <Image
              src="/products/Porous White Biomorphic Brain Sculpture.png"
              alt="Porous white brain sculpture on a black background"
              fill
              priority
              sizes="(max-width: 1332px) 100vw, 1332px"
              style={{ objectFit: "contain" }}
            />
          </div>
        }
      />
    </main>
  );
}
