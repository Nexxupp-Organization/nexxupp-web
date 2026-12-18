import LocalizedLink from "@/features/i18n/LocalizedLink";
import { CORTEX_MODES, cortexModeHref } from "./modes";
import styles from "./ModeLinks.module.css";

interface ModeLinksProps {
  /** Index of the mode being viewed, marked as current. */
  active: number;
}

/** Strip linking the other Cortex modes, so the toggle has a persistent path. */
export default function ModeLinks({ active }: ModeLinksProps) {
  return (
    <section className={styles.section} aria-labelledby="modes-heading">
      <h2 id="modes-heading" className={styles.heading}>
        Explore Cortex
      </h2>
      <div className={styles.grid}>
        {CORTEX_MODES.map((mode, i) => {
          const isActive = i === active;
          return (
            <div key={mode.slug} className={styles.cell}>
              <LocalizedLink
                href={cortexModeHref(mode.slug)}
                className={`${styles.card} ${isActive ? styles.current : ""}`}
                aria-current={isActive ? "page" : undefined}
              >
                <span className={styles.label}>
                  {mode.label}
                  {isActive && <span className={styles.badge}>Current</span>}
                </span>
                <span className={styles.description}>{mode.description}</span>
                <span className={styles.arrow} aria-hidden="true">
                  →
                </span>
              </LocalizedLink>
            </div>
          );
        })}
      </div>
    </section>
  );
}
