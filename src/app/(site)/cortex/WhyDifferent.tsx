import styles from "./WhyDifferent.module.css";

/** Single centred statement between the benefits and the detail grid. */
export default function WhyDifferent() {
  return (
    <section className={styles.section} aria-label="Why Companion is different">
      <p className={styles.statement}>
        Most assistants start every conversation from zero. Companion doesn’t —
        what you’ve told it, corrected, and decided carries forward, so your next
        conversation begins where the last one ended.
      </p>
    </section>
  );
}
