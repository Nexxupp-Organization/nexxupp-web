import styles from "./Console.module.css";

export default function Console() {
  return (
    <section className={styles.section} aria-labelledby="console-heading">
      <div className={styles.inner}>
        <h2 id="console-heading">Run Cortex from the Nexxupp Console</h2>

        <div className={styles.copy}>
          <p>
            Create API keys, watch usage in real time, top up credits, manage
            billing, invite your team, and test Cortex in the Playground — all
            from one dashboard.
          </p>
        </div>
      </div>
    </section>
  );
}
