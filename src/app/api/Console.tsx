import styles from "./Console.module.css";

export default function Console() {
  return (
    <section className={styles.section} aria-labelledby="console-heading">
      <div className={styles.inner}>
        <h2 id="console-heading">
          Manage everything in the Nexxupp Console
        </h2>

        <div className={styles.copy}>
          <p>
            Create and manage API keys, monitor usage on a real-time dashboard,
            top up prepaid credits, set up billing, invite your team, and test
            Cortex in the Playground.
          </p>
        </div>
      </div>
    </section>
  );
}
