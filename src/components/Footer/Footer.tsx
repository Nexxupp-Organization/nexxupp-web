"use client";

import { motion } from "framer-motion";
import Image from "next/image";
import Link from "next/link";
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

function FooterLink({ label, external }: LinkDef) {
  return (
    <motion.a
      href="#"
      target={external ? "_blank" : undefined}
      rel={external ? "noopener" : undefined}
      whileHover={{ color: "#ffffff" }}
      transition={{ duration: 0.15, ease: "easeOut" }}
    >
      {label}
      {external && <ExtArrow />}
    </motion.a>
  );
}

export default function Footer() {
  return (
    <footer className={styles.footer} id="site-footer">
      <div className={styles.inner}>
        <div className={styles.brandRow}>
          <Link className={styles.brand} href="/" aria-label="Nexxupp home">
            <Image
              src="/nexxupp-logo.png"
              alt="Nexxupp logo"
              width={364}
              height={87}
            />
          </Link>
          <p className={styles.tagline}>
            One account for the tools your team uses every day.
          </p>
        </div>

        <nav className={styles.sitemap} aria-label="Site map">
          {COLUMNS.map((groups, ci) => (
            <div key={ci} className={styles.col}>
              {groups.map((group) => (
                <section key={group.title} className={styles.group}>
                  <h3>{group.title}</h3>
                  <ul>
                    {group.links.map((link) => (
                      <li key={link.label}>
                        <FooterLink {...link} />
                      </li>
                    ))}
                  </ul>
                </section>
              ))}
            </div>
          ))}
        </nav>

        <div className={styles.bottom}>
          <p suppressHydrationWarning>
            © {new Date().getFullYear()} Nexxupp. All rights reserved.
          </p>
          <motion.a
            className={styles.top}
            href="#"
            whileHover={{ color: "#ffffff" }}
            transition={{ duration: 0.15, ease: "easeOut" }}
          >
            Back to top
            <svg
              viewBox="0 0 12 12"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.4"
              aria-hidden="true"
            >
              <path d="M6 10V2M2.5 5.5L6 2l3.5 3.5" />
            </svg>
          </motion.a>
        </div>
      </div>
    </footer>
  );
}
