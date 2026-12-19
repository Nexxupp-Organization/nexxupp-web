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
  /** Simplified Chinese label, used when the active locale is `zh-CN`. */
  labelZh?: string;
  /** Internal route (starts with "/") or an external/placeholder URL. */
  href?: string;
  external?: boolean;
}

interface GroupDef {
  title: string;
  /** Japanese group heading, used when the active locale is `ja`. */
  titleJa?: string;
  /** Simplified Chinese group heading, used when the active locale is `zh-CN`. */
  titleZh?: string;
  links: LinkDef[];
}

const MotionLink = motion.create(Link);

// Ten groups shown in two rows of five, mirroring the footer grid.
// Routes that exist on the site are linked; the rest are placeholders.
const GROUPS: GroupDef[] = [
  {
    title: "Products",
    titleJa: "製品",
    titleZh: "产品",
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
    titleZh: "解决方案",
    links: [
      { label: "Business", labelJa: "ビジネス", labelZh: "商业" },
      { label: "Startups", labelJa: "スタートアップ", labelZh: "初创企业" },
      { label: "Research", labelJa: "研究", labelZh: "研究" },
      { label: "Education", labelJa: "教育", labelZh: "教育" },
      { label: "Government", labelJa: "政府・公共", labelZh: "政府与公共部门" },
    ],
  },
  {
    title: "Developers",
    titleJa: "開発者",
    titleZh: "开发者",
    links: [
      { label: "API overview", labelJa: "API概要", labelZh: "API 概览", href: "/api" },
      { label: "Documentation", labelJa: "ドキュメント", labelZh: "文档", external: true },
      { label: "Platform", labelJa: "プラットフォーム", labelZh: "平台", external: true },
      { label: "Changelog", labelJa: "変更履歴", labelZh: "更新日志", external: true },
      { label: "Status", labelJa: "ステータス", labelZh: "状态", external: true },
    ],
  },
  {
    title: "Company",
    titleJa: "会社",
    titleZh: "公司",
    links: [
      { label: "About", labelJa: "会社概要", labelZh: "关于我们", href: "/company" },
      { label: "Careers", labelJa: "採用情報", labelZh: "招聘", href: "/careers" },
      { label: "News", labelJa: "ニュース", labelZh: "新闻", href: "/news" },
      { label: "Contact", labelJa: "お問い合わせ", labelZh: "联系我们", href: "/contact" },
    ],
  },
  {
    title: "Legal",
    titleJa: "法的情報",
    titleZh: "法律",
    links: [
      { label: "Terms of use", labelJa: "利用規約", labelZh: "使用条款" },
      { label: "Privacy policy", labelJa: "プライバシーポリシー", labelZh: "隐私政策" },
      { label: "Other policies", labelJa: "その他のポリシー", labelZh: "其他政策" },
      { label: "Cookies", labelJa: "Cookie", labelZh: "Cookie" },
      { label: "Acceptable use", labelJa: "利用ポリシー", labelZh: "可接受使用政策" },
    ],
  },
  {
    title: "Resources",
    titleJa: "リソース",
    titleZh: "资源",
    links: [
      { label: "All news", labelJa: "すべてのニュース", labelZh: "全部新闻", href: "/news" },
      { label: "Research", labelJa: "研究", labelZh: "研究", href: "/news?tag=research" },
      { label: "Building", labelJa: "構築", labelZh: "构建", href: "/news?tag=build" },
      {
        label: "Product updates",
        labelJa: "製品アップデート",
        labelZh: "产品更新",
        href: "/news?tag=product",
      },
      {
        label: "Startups",
        labelJa: "スタートアップ",
        labelZh: "初创企业",
        href: "/news?tag=startups",
      },
    ],
  },
  {
    title: "Support",
    titleJa: "サポート",
    titleZh: "支持",
    links: [
      { label: "Help center", labelJa: "ヘルプセンター", labelZh: "帮助中心" },
      { label: "Contact support", labelJa: "サポートに問い合わせる", labelZh: "联系支持" },
      { label: "FAQs", labelJa: "よくある質問", labelZh: "常见问题" },
      { label: "Community", labelJa: "コミュニティ", labelZh: "社区" },
    ],
  },
  {
    title: "Social",
    titleJa: "ソーシャル",
    titleZh: "社交",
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
    titleZh: "更多",
    links: [
      { label: "Stories", labelJa: "ストーリー", labelZh: "故事" },
      { label: "Academy", labelJa: "アカデミー", labelZh: "学院" },
      { label: "Podcast", labelJa: "ポッドキャスト", labelZh: "播客" },
      { label: "RSS" },
      { label: "Brand", labelJa: "ブランド", labelZh: "品牌" },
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

function FooterLink({ label, labelJa, labelZh, href = "#", external }: LinkDef) {
  const { locale } = useLocale();
  const content = (
    <>
      {locale === "ja" && labelJa
        ? labelJa
        : locale === "zh-CN" && labelZh
          ? labelZh
          : label}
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
              className={`${styles.logo}${locale === "zh-CN" ? ` ${styles.logoZh}` : ""}`}
              href={localizePath(locale, "/")}
              aria-label={
                locale === "ja"
                  ? "Nexxupp ホーム"
                  : locale === "zh-CN"
                    ? "Nexxupp 首页"
                    : "Nexxupp home"
              }
            >
              <Image
                src={
                  locale === "ja"
                    ? "/jp-logo.png"
                    : locale === "zh-CN"
                      ? "/ch-logo.png"
                      : "/nexxupp-logo.png"
                }
                alt="Nexxupp"
                width={364}
                height={locale === "ja" ? 89 : locale === "zh-CN" ? 102 : 87}
              />
            </Link>
            <p className={styles.tagline}>
              {locale === "ja"
                ? "毎日使うツールを、ひとつのアカウントで。"
                : locale === "zh-CN"
                  ? "一个账号，管理团队每天使用的所有工具。"
                  : "One account for the tools your team uses every day."}
            </p>
            <small className={styles.copyright} suppressHydrationWarning>
              © {new Date().getFullYear()} Nexxupp.{" "}
              {locale === "ja"
                ? "無断転載を禁じます。"
                : locale === "zh-CN"
                  ? "保留所有权利。"
                  : "All rights reserved."}
            </small>
          </div>

          <div className={styles.brandTools}>
            <LanguageSelector />
          </div>
        </div>

        <nav
          className={styles.columns}
          aria-label={
            locale === "ja" ? "フッター" : locale === "zh-CN" ? "页脚" : "Footer"
          }
        >
          {GROUPS.map((group) => (
            <section key={group.title} className={styles.col}>
              <h3>
                {locale === "ja" && group.titleJa
                  ? group.titleJa
                  : locale === "zh-CN" && group.titleZh
                    ? group.titleZh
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
