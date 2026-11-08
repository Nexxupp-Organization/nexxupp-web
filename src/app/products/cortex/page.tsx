import type { Metadata } from "next";
import Link from "next/link";
import Cta from "@/components/Cta/Cta";
import Footer from "@/components/Footer/Footer";
import styles from "./page.module.css";

export const metadata: Metadata = {
  title: "Cortex — Nexxupp",
  description:
    "Cortex is the AI layer that connects your calendar, work station, and files into one context.",
};

const FEATURES = [
  "One account across every Nexxupp product",
  "AI that reads your calendar, tasks, and files",
  "Ask questions in natural language",
  "Notes, events, and storage in one context",
  "API access with your own Cortex key",
  "Usage tracked in one shared wallet",
];

// Matches the deterministic artwork used for image-less product panels.
const COVER_GRADIENT =
  "radial-gradient(circle at 32% 22%, #3a2a66, #0a0614 68%, #000)";

export default function CortexPage() {
  return (
    <main className={styles.page}>
      <div className={styles.inner}>
        <div className={styles.hero}>
          <div className={styles.metaRow}>
            <span className={styles.tag}>AI Platform</span>
            <span className={styles.live}>
              <i aria-hidden="true" />
              Live now
            </span>
          </div>

          <h1 className={styles.title}>Cortex</h1>
          <p className={styles.tagline}>
            The AI layer for your entire workspace
          </p>
          <p className={styles.lede}>
            Cortex connects your calendar, work station, and files into one
            context — so you can ask, plan, and act without switching between
            apps.
          </p>

          <div className={styles.actions}>
            <Link href="/register" className={styles.primary}>
              Create your account
            </Link>
          </div>
        </div>
      </div>

      <div className={styles.panelWrap}>
        <div
          className={styles.panel}
          style={{ backgroundImage: COVER_GRADIENT }}
        >
          <span className={styles.monogram} aria-hidden="true">
            C
          </span>
        </div>
      </div>

      <section className={styles.section} aria-labelledby="features-heading">
        <h2 id="features-heading" className={styles.sectionTitle}>
          What you get
        </h2>
        <ul className={styles.features}>
          {FEATURES.map((feature) => (
            <li key={feature} className={styles.feature}>
              <span className={styles.check} aria-hidden="true">
                <svg
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="3"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                >
                  <polyline points="20 6 9 17 4 12" />
                </svg>
              </span>
              <span>{feature}</span>
            </li>
          ))}
        </ul>
      </section>

      <section className={styles.section} aria-label="About this product">
        <div className={styles.prose}>
          <p>
            Cortex is the intelligence layer that runs across Nexxupp. Instead
            of copying context between tools, it works from the same account,
            calendar, tasks, and files you already use every day.
          </p>
          <h3>What it connects</h3>
          <ul>
            <li>Calendar events, reminders, and shared schedules.</li>
            <li>Work station notes, tasks, and connected surfaces.</li>
            <li>Personal files, folders, and share links.</li>
          </ul>
          <p>
            Ask Cortex a question, draft a plan, or summarize a week — the
            answer is grounded in your own workspace, not a generic model.
          </p>
        </div>
      </section>

      <Cta />
      <Footer />
    </main>
  );
}
