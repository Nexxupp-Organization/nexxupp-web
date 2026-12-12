import styles from "./Projects.module.css";

const PROJECTS = [
  {
    title: "Second brain",
    desc: "A notes app with a memory. Save thoughts, links, and files, then ask months later and get the exact answer back.",
  },
  {
    title: "Meeting memory",
    desc: "Turn every standup and client call into searchable decisions, owners, and follow-ups — so nothing lives only in someone's head.",
  },
  {
    title: "Personal CRM",
    desc: "Remember birthdays, coffee orders, and last conversations. Walk into every room already knowing the person.",
  },
  {
    title: "Study buddy",
    desc: "Upload lecture notes and PDFs, then get recaps and quizzes grounded in exactly what you studied — not the whole internet.",
  },
  {
    title: "Support copilot",
    desc: "A support agent that recalls every customer's plan, past tickets, and open issues — so customers never have to repeat themselves.",
  },
  {
    title: "Journal that reflects",
    desc: "Write a little every day, then ask Cortex to surface the themes, moods, and patterns hiding across months of entries.",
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
            Small builds that show off memory that sticks, retrieval that ranks,
            and answers grounded in what you actually saved.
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
            <div className={styles.ideaHead} aria-hidden="true">
              <span>#</span>
              <span>Project</span>
              <span>What it does</span>
            </div>
            <ol className={styles.ideas}>
              {PROJECTS.map((project, index) => (
                <li key={project.title} className={styles.idea}>
                  <span className={styles.index}>
                    {String(index + 1).padStart(2, "0")}
                  </span>
                  <span className={styles.project}>{project.title}</span>
                  <p className={styles.desc}>{project.desc}</p>
                </li>
              ))}
            </ol>
          </div>
        </article>
      </div>
    </section>
  );
}
