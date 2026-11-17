import styles from "./Projects.module.css";

const PROJECTS = [
  {
    title: "Second brain",
    desc: "A notes app that actually remembers. Save thoughts, links, and files, then ask about them months later.",
  },
  {
    title: "Meeting memory",
    desc: "Turn every standup and client call into searchable decisions, owners, and follow-ups.",
  },
  {
    title: "Personal CRM",
    desc: "Remember birthdays, coffee orders, and last conversations — never ask the same question twice.",
  },
  {
    title: "Study buddy",
    desc: "Upload lecture notes and PDFs, then get recaps and quizzes grounded in exactly what you studied.",
  },
  {
    title: "Support copilot",
    desc: "Give every customer a support agent that recalls their plan, past tickets, and open issues.",
  },
  {
    title: "Journal that reflects",
    desc: "Write daily and ask Cortex to surface themes, moods, and patterns across months of entries.",
  },
];

export default function Projects() {
  return (
    <section className={styles.section} aria-labelledby="projects-heading">
      <header className={styles.head}>
        <h2 id="projects-heading">Fun things you can build with Cortex</h2>
      </header>

      <div className={styles.layout}>
        <article className={styles.card}>
          <h3>Starter projects</h3>
          <p className={styles.count}>
            6<span>/ ideas</span>
          </p>
          <p className={styles.summary}>
            Small builds that show off persistent memory, ranked retrieval, and
            grounded turns.
          </p>
          <ul className={styles.list}>
            <li>One API key</li>
            <li>Four official SDKs</li>
            <li>User-scoped memory</li>
            <li>One shared wallet</li>
          </ul>
        </article>

        <article className={styles.card}>
          <h3>Ideas</h3>
          <div className={styles.scroll}>
            <table className={styles.table}>
              <thead>
                <tr>
                  <th>Project</th>
                  <th>What it does</th>
                </tr>
              </thead>
              <tbody>
                {PROJECTS.map((project) => (
                  <tr key={project.title}>
                    <td>
                      <span className={styles.project}>{project.title}</span>
                    </td>
                    <td className={styles.desc}>{project.desc}</td>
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
