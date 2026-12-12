import styles from "./PrivacySplit.module.css";

// Guarantees only: no storage layout, model provider, or process names.
const KEEPS = [
  "Preferences you’ve corrected more than once",
  "Decisions you made, and the reasons behind them",
  "Open threads and work you haven’t finished",
  "How you like things explained to you",
];

const NEVER = [
  "Shared with anyone else’s assistant",
  "Used to train models without your approval",
  "Changed without showing you first",
  "Hidden from you — every proposed change is visible and reversible",
];

/** Two-column trust split: what Companion keeps, and what it never does. */
export default function PrivacySplit() {
  return (
    <section className={styles.section} aria-labelledby="privacy-heading">
      <h2 id="privacy-heading" className={styles.heading}>
        What it keeps, what it never does
      </h2>
      <div className={styles.grid}>
        <div className={styles.cell}>
          <article className={styles.card}>
            <h3 className={styles.cardTitle}>Companion keeps</h3>
            <ul className={styles.list}>
              {KEEPS.map((item) => (
                <li key={item} className={styles.keep}>
                  <span className={styles.mark} aria-hidden="true">
                    ✓
                  </span>
                  {item}
                </li>
              ))}
            </ul>
          </article>
        </div>
        <div className={styles.cell}>
          <article className={styles.card}>
            <h3 className={styles.cardTitle}>Companion never</h3>
            <ul className={styles.list}>
              {NEVER.map((item) => (
                <li key={item} className={styles.never}>
                  <span className={styles.markMuted} aria-hidden="true">
                    ✕
                  </span>
                  {item}
                </li>
              ))}
            </ul>
          </article>
        </div>
      </div>
    </section>
  );
}
