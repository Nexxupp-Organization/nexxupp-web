import styles from "./Pricing.module.css";

const ROWS = [
  {
    name: "turn",
    desc: "Memory-aware answer",
    price: "Credit-based",
  },
  {
    name: "messages.create",
    desc: "Write a message into memory",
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
    desc: "Record an event in the ledger",
    price: "Included",
  },
];

const CREDITS = [
  "1,000 credits for $9.99",
  "Pro activation for $0.99, includes 49 credits",
  "Top-ups require a paid plan",
  "15 free credits to start",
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
          <ul className={styles.list}>
            {CREDITS.map((item) => (
              <li key={item}>
                <span>{item}</span>
              </li>
            ))}
          </ul>
        </article>

        <article className={styles.card}>
          <h3>Usage</h3>
          <div className={styles.scroll}>
            <table className={styles.table}>
              <thead>
                <tr>
                  <th>Endpoint</th>
                  <th>Description</th>
                  <th>Price</th>
                </tr>
              </thead>
              <tbody>
                {ROWS.map((row) => (
                  <tr key={row.name}>
                    <td>
                      <code className={styles.endpoint}>{row.name}</code>
                    </td>
                    <td className={styles.desc}>{row.desc}</td>
                    <td className={styles.price}>{row.price}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </article>
      </div>
    </section>
  );
}
