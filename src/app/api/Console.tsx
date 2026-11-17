import Link from "next/link";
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
          <Link href="/profile" className={styles.action}>
            Sign in to the Console
            <svg
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              strokeWidth="2"
              strokeLinecap="round"
              strokeLinejoin="round"
              aria-hidden="true"
            >
              <path d="M5 12h14M13 6l6 6-6 6" />
            </svg>
          </Link>
        </div>
      </div>
    </section>
  );
}
