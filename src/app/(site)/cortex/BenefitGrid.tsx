import styles from "./BenefitGrid.module.css";

// Still outcome-only: each tile names a felt benefit, never a mechanism.
const TILES = [
  {
    title: "Context that carries over",
    body: "Your history follows you between conversations, so the basics never need repeating.",
  },
  {
    title: "The right note, not just a match",
    body: "It surfaces what the task needs, not the last ten things you happened to say.",
  },
  {
    title: "Learns your preferences",
    body: "Corrections stick. The way you like to work becomes its default.",
  },
  {
    title: "You stay in control",
    body: "See what it remembers, and review every change before it happens.",
  },
];

/** Four supporting tiles under the "why different" statement. */
export default function BenefitGrid() {
  return (
    <section className={styles.section} aria-label="Companion in practice">
      <div className={styles.grid}>
        {TILES.map((tile) => (
          <div key={tile.title} className={styles.cell}>
            <article className={styles.card}>
              <h3 className={styles.title}>{tile.title}</h3>
              <p className={styles.body}>{tile.body}</p>
            </article>
          </div>
        ))}
      </div>
    </section>
  );
}
