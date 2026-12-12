import styles from "./BenefitRow.module.css";

// Outcome-only copy: what the user gets, never how the engine is built.
const BENEFITS = [
  {
    title: "Remembers what matters",
    body: "Your preferences, decisions, and open threads carry forward, so you never start from zero.",
  },
  {
    title: "Improves as you correct it",
    body: "Tell it when it got something wrong and it holds onto the correction — the same miss doesn’t come back.",
  },
  {
    title: "Never changes without you",
    body: "Every change to how it behaves is proposed first, and only takes effect once you approve it.",
  },
];

/** Three up-front benefits under the Companion hero. */
export default function BenefitRow() {
  return (
    <section className={styles.section} aria-label="Companion benefits">
      <div className={styles.grid}>
        {BENEFITS.map((benefit, i) => (
          <div key={benefit.title} className={styles.cell}>
            <article className={styles.card}>
              <span className={styles.index} aria-hidden="true">
                {String(i + 1).padStart(2, "0")}
              </span>
              <h2 className={styles.title}>{benefit.title}</h2>
              <p className={styles.body}>{benefit.body}</p>
            </article>
          </div>
        ))}
      </div>
    </section>
  );
}
