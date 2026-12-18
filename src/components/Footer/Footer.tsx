"use client";

import { motion } from "framer-motion";
import Image from "next/image";
import Link from "next/link";
import LanguageSelector from "./LanguageSelector";
import { localizePath } from "@/features/i18n/paths";
import { useLocale } from "@/features/i18n/useLocale";
import styles from "./Footer.module.css";

interface LinkDef {
  label: string;
  /** Internal route (starts with "/") or an external/placeholder URL. */
  href?: string;
  external?: boolean;
}

interface GroupDef {
  title: string;
  links: LinkDef[];
}

const MotionLink = motion.create(Link);

// Ten groups shown in two rows of five, mirroring the footer grid.
// Routes that exist on the site are linked; the rest are placeholders.
const GROUPS: GroupDef[] = [
  {
    title: "Products",
    links: [
      { label: "Companion", href: "/cortex/companion" },
      { label: "Enterprise", href: "/cortex/enterprise" },
      { label: "Forge", href: "/cortex/forge" },
      { label: "Eon", href: "/cortex/eon" },
      { label: "Luna" },
    ],
  },
  {
    title: "Solutions",
    links: [
      { label: "Business" },
      { label: "Startups" },
      { label: "Research" },
      { label: "Education" },
      { label: "Government" },
    ],
  },
  {
    title: "Developers",
    links: [
      { label: "API overview", href: "/api" },
      { label: "Documentation", external: true },
      { label: "Platform", external: true },
      { label: "Changelog", external: true },
      { label: "Status", external: true },
    ],
  },
  {
    title: "Company",
    links: [
      { label: "About", href: "/company" },
      { label: "Careers", href: "/careers" },
      { label: "News", href: "/news" },
      { label: "Contact", href: "/contact" },
    ],
  },
  {
    title: "Legal",
    links: [
      { label: "Terms of use" },
      { label: "Privacy policy" },
      { label: "Other policies" },
      { label: "Cookies" },
      { label: "Acceptable use" },
    ],
  },
  {
    title: "Resources",
    links: [
      { label: "All news", href: "/news" },
      { label: "Research", href: "/news?tag=research" },
      { label: "Building", href: "/news?tag=build" },
      { label: "Product updates", href: "/news?tag=product" },
      { label: "Startups", href: "/news?tag=startups" },
    ],
  },
  {
    title: "Support",
    links: [
      { label: "Help center" },
      { label: "Contact support" },
      { label: "FAQs" },
      { label: "Community" },
    ],
  },
  {
    title: "Social",
    links: [
      { label: "X", href: "https://x.com", external: true },
      { label: "LinkedIn", href: "https://www.linkedin.com", external: true },
      { label: "YouTube", href: "https://www.youtube.com", external: true },
      { label: "GitHub", href: "https://github.com", external: true },
    ],
  },
  {
    title: "More",
    links: [
      { label: "Stories" },
      { label: "Academy" },
      { label: "Podcast" },
      { label: "RSS" },
      { label: "Brand" },
    ],
  },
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

function FooterLink({ label, href = "#", external }: LinkDef) {
  const { locale } = useLocale();
  const content = (
    <>
      {label}
      {external && <ExtArrow />}
    </>
  );
  // Hover affordance: an underline that grows left-to-right. It's animated as
  // background-size so the change stays a Framer Motion tween.
  const hover = { backgroundSize: "100% 1px" };
  const transition = { duration: 0.18, ease: "easeOut" } as const;

  if (href.startsWith("/")) {
    return (
      <MotionLink
        href={localizePath(locale, href)}
        className={styles.link}
        whileHover={hover}
        transition={transition}
      >
        {content}
      </MotionLink>
    );
  }

  return (
    <motion.a
      href={href}
      className={styles.link}
      target={external ? "_blank" : undefined}
      rel={external ? "noopener noreferrer" : undefined}
      whileHover={hover}
      transition={transition}
    >
      {content}
    </motion.a>
  );
}

export default function Footer() {
  const { locale } = useLocale();
  return (
    <footer className={styles.footer} id="site-footer">
      <div className={styles.inner}>
        <div className={styles.brand}>
          <div className={styles.brandTop}>
            <Link
              className={styles.logo}
              href={localizePath(locale, "/")}
              aria-label="Nexxupp home"
            >
              <Image
                src={locale === "ja" ? "/jp-logo.png" : "/nexxupp-logo.png"}
                alt="Nexxupp"
                width={364}
                height={locale === "ja" ? 89 : 87}
              />
            </Link>
            <p className={styles.tagline}>
              One account for the tools your team uses every day.
            </p>
            <small className={styles.copyright} suppressHydrationWarning>
              © {new Date().getFullYear()} Nexxupp. All rights reserved.
            </small>
          </div>

          <div className={styles.brandTools}>
            <LanguageSelector />
            <motion.a
              className={styles.iconBtn}
              href="#"
              aria-label="Back to top"
              whileHover={{ color: "#ffffff", backgroundColor: "#1f1f1f" }}
            >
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

        <nav className={styles.columns} aria-label="Footer">
          {GROUPS.map((group) => (
            <section key={group.title} className={styles.col}>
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
        </nav>
      </div>
    </footer>
  );
}
