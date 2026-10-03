import styles from "./Footer.module.css";

interface LinkDef {
  label: string;
  external?: boolean;
}

interface GroupDef {
  title: string;
  links: LinkDef[];
}

// Sitemap data — same groups, links, and external flags as the reference.
const COLUMNS: GroupDef[][] = [
  [
    {
      title: "Research",
      links: [
        { label: "Research Index" },
        { label: "Research Overview" },
        { label: "Economic Research" },
      ],
    },
    {
      title: "Latest Advancements",
      links: [
        { label: "GPT-6.1" },
        { label: "GPT-6" },
        { label: "GPT-5.6" },
        { label: "GPT-5.5" },
      ],
    },
    {
      title: "Safety",
      links: [
        { label: "Safety Approach" },
        { label: "Deployment Safety", external: true },
        { label: "Security & Privacy" },
        { label: "Trust & Transparency" },
      ],
    },
  ],
  [
    {
      title: "Products",
      links: [
        { label: "ChatGPT", external: true },
        { label: "ChatGPT Business", external: true },
        { label: "ChatGPT Enterprise", external: true },
        { label: "ChatGPT for Education", external: true },
        { label: "Codex" },
        { label: "Dots", external: true },
        { label: "Release Notes" },
      ],
    },
    {
      title: "API Platform",
      links: [
        { label: "Overview" },
        { label: "API Log In", external: true },
        { label: "Docs", external: true },
      ],
    },
  ],
  [
    {
      title: "Business",
      links: [
        { label: "Overview" },
        { label: "Solutions" },
        { label: "Resources" },
        { label: "Plugins" },
        { label: "Customer Stories" },
        { label: "Partner Network" },
        { label: "Contact Sales" },
      ],
    },
    {
      title: "Developers",
      links: [
        { label: "Apps SDK", external: true },
        { label: "Open Models" },
        { label: "Docs", external: true },
        { label: "Resources", external: true },
        { label: "Developer Forum", external: true },
      ],
    },
  ],
  [
    {
      title: "Company",
      links: [
        { label: "About Us" },
        { label: "Our Charter" },
        { label: "Careers" },
        { label: "News" },
      ],
    },
    {
      title: "Support",
      links: [{ label: "Help Center", external: true }],
    },
  ],
  [
    {
      title: "More",
      links: [
        { label: "Stories" },
        { label: "Academy" },
        { label: "Supply Co." },
        { label: "Livestreams" },
        { label: "Podcast" },
        { label: "RSS" },
      ],
    },
    {
      title: "Terms & Policies",
      links: [
        { label: "Terms of Use" },
        { label: "Privacy Policy" },
        { label: "Other Policies" },
      ],
    },
  ],
];

function ExtArrow() {
  return (
    <svg
      className={styles.ext}
      viewBox="0 0 10 10"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.2"
      aria-hidden="true"
    >
      <path d="M2 8L8 2M3.5 2H8V6.5" />
    </svg>
  );
}

export default function Footer() {
  return (
    <nav className={styles.footer} aria-label="Site map">
      {COLUMNS.map((groups, ci) => (
        <div key={ci} className={styles.col}>
          {groups.map((group) => (
            <section key={group.title} className={styles.group}>
              <h3>{group.title}</h3>
              <ul>
                {group.links.map((link) => (
                  <li key={link.label}>
                    <a
                      href="#"
                      target={link.external ? "_blank" : undefined}
                      rel={link.external ? "noopener" : undefined}
                    >
                      {link.label}
                      {link.external && <ExtArrow />}
                    </a>
                  </li>
                ))}
              </ul>
            </section>
          ))}
        </div>
      ))}
    </nav>
  );
}
