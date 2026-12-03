import styles from "./Pricing.module.css";

const ROWS = [
  {
    name: "turn",
    desc: "Generate a memory-aware answer",
    price: "Credit-based",
  },
  {
    name: "messages.create",
    desc: "Save a message to memory",
    price: "Included",
  },
  {
    name: "messages.search",
    desc: "Retrieve ranked memories",
    price: "Included",
  },
  {
    name: "context",
    desc: "Build a context block",
    price: "Included",
  },
  {
    name: "events",
    desc: "Log an event to the ledger",
    price: "Included",
  },
];

const CREDITS = [
  "Start with 15 free credits",
  "Buy 1,000 credits for $9.99",
  "Go Pro for $0.99 — 49 credits included",
  "Top-ups require a paid plan",
  "Credits never expire",
];

export default function Pricing() {
  return (
    <section className={styles.section} aria-labelledby="pricing-heading">
      <header className={styles.head}>
        <h2 id="pricing-heading">Cortex API pricing</h2>
      </header>

      <div className={styles.layout}>
        <article className={styles.card}>
          <h3>Credits</h3>
          <p className={styles.rate}>
            $2.99<span>/ 250 credits</span>
          </p>
          <p className={styles.summary}>
            Prepaid credits for every Cortex call, with top-ups whenever you need
            more.
          </p>
          <ul className={styles.list}>
            {CREDITS.map((item) => (
              <li key={item}>{item}</li>
            ))}
          </ul>
        </article>

        <article className={styles.card}>
          <h3>Usage</h3>
          <div className={styles.scroll}>
            <div className={styles.rowHead} aria-hidden="true">
              <span>#</span>
              <span>Endpoint</span>
              <span>Description</span>
              <span>Price</span>
            </div>
            <ol className={styles.rows}>
              {ROWS.map((row, index) => (
                <li key={row.name} className={styles.row}>
                  <span className={styles.index}>
                    {String(index + 1).padStart(2, "0")}
                  </span>
                  <code className={styles.endpoint}>{row.name}</code>
                  <span className={styles.desc}>{row.desc}</span>
                  <span className={styles.price}>{row.price}</span>
                </li>
              ))}
            </ol>
          </div>
        </article>
      </div>
    </section>
  );
}
