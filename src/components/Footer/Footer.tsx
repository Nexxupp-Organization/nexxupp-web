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
  /** Japanese label, used when the active locale is `ja`. */
  labelJa?: string;
  /** Internal route (starts with "/") or an external/placeholder URL. */
  href?: string;
  external?: boolean;
}

interface GroupDef {
  title: string;
  /** Japanese group heading, used when the active locale is `ja`. */
  titleJa?: string;
  links: LinkDef[];
}

const MotionLink = motion.create(Link);

// Ten groups shown in two rows of five, mirroring the footer grid.
// Routes that exist on the site are linked; the rest are placeholders.
const GROUPS: GroupDef[] = [
  {
    title: "Products",
    titleJa: "製品",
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
    titleJa: "ソリューション",
    links: [
      { label: "Business", labelJa: "ビジネス" },
      { label: "Startups", labelJa: "スタートアップ" },
      { label: "Research", labelJa: "研究" },
      { label: "Education", labelJa: "教育" },
      { label: "Government", labelJa: "政府・公共" },
    ],
  },
  {
    title: "Developers",
    titleJa: "開発者",
    links: [
      { label: "API overview", labelJa: "API概要", href: "/api" },
      { label: "Documentation", labelJa: "ドキュメント", external: true },
      { label: "Platform", labelJa: "プラットフォーム", external: true },
      { label: "Changelog", labelJa: "変更履歴", external: true },
      { label: "Status", labelJa: "ステータス", external: true },
    ],
  },
  {
    title: "Company",
    titleJa: "会社",
    links: [
      { label: "About", labelJa: "会社概要", href: "/company" },
      { label: "Careers", labelJa: "採用情報", href: "/careers" },
      { label: "News", labelJa: "ニュース", href: "/news" },
      { label: "Contact", labelJa: "お問い合わせ", href: "/contact" },
    ],
  },
  {
    title: "Legal",
    titleJa: "法的情報",
    links: [
      { label: "Terms of use", labelJa: "利用規約" },
      { label: "Privacy policy", labelJa: "プライバシーポリシー" },
      { label: "Other policies", labelJa: "その他のポリシー" },
      { label: "Cookies", labelJa: "Cookie" },
      { label: "Acceptable use", labelJa: "利用ポリシー" },
    ],
  },
  {
    title: "Resources",
    titleJa: "リソース",
    links: [
      { label: "All news", labelJa: "すべてのニュース", href: "/news" },
      { label: "Research", labelJa: "研究", href: "/news?tag=research" },
      { label: "Building", labelJa: "構築", href: "/news?tag=build" },
      {
        label: "Product updates",
        labelJa: "製品アップデート",
        href: "/news?tag=product",
      },
      {
        label: "Startups",
        labelJa: "スタートアップ",
        href: "/news?tag=startups",
      },
    ],
  },
  {
    title: "Support",
    titleJa: "サポート",
    links: [
      { label: "Help center", labelJa: "ヘルプセンター" },
      { label: "Contact support", labelJa: "サポートに問い合わせる" },
      { label: "FAQs", labelJa: "よくある質問" },
      { label: "Community", labelJa: "コミュニティ" },
    ],
  },
  {
    title: "Social",
    titleJa: "ソーシャル",
    links: [
      { label: "X", href: "https://x.com", external: true },
      { label: "LinkedIn", href: "https://www.linkedin.com", external: true },
      { label: "YouTube", href: "https://www.youtube.com", external: true },
      { label: "GitHub", href: "https://github.com", external: true },
    ],
  },
  {
    title: "More",
    titleJa: "その他",
    links: [
      { label: "Stories", labelJa: "ストーリー" },
      { label: "Academy", labelJa: "アカデミー" },
      { label: "Podcast", labelJa: "ポッドキャスト" },
      { label: "RSS" },
      { label: "Brand", labelJa: "ブランド" },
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

function FooterLink({ label, labelJa, href = "#", external }: LinkDef) {
  const { locale } = useLocale();
  const content = (
    <>
      {locale === "ja" && labelJa ? labelJa : label}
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
              aria-label={locale === "ja" ? "Nexxupp ホーム" : "Nexxupp home"}
            >
              <Image
                src={locale === "ja" ? "/jp-logo.png" : "/nexxupp-logo.png"}
                alt="Nexxupp"
                width={364}
                height={locale === "ja" ? 89 : 87}
              />
            </Link>
            <p className={styles.tagline}>
              {locale === "ja"
                ? "毎日使うツールを、ひとつのアカウントで。"
                : "One account for the tools your team uses every day."}
            </p>
            <small className={styles.copyright} suppressHydrationWarning>
              © {new Date().getFullYear()} Nexxupp.{" "}
              {locale === "ja"
                ? "無断転載を禁じます。"
                : "All rights reserved."}
            </small>
          </div>

          <div className={styles.brandTools}>
            <LanguageSelector />
            <motion.a
              className={styles.iconBtn}
              href="#"
              aria-label={locale === "ja" ? "トップに戻る" : "Back to top"}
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

        <nav
          className={styles.columns}
          aria-label={locale === "ja" ? "フッター" : "Footer"}
        >
          {GROUPS.map((group) => (
            <section key={group.title} className={styles.col}>
              <h3>
                {locale === "ja" && group.titleJa
                  ? group.titleJa
                  : group.title}
              </h3>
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
