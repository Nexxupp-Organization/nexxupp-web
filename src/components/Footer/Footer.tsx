"use client";

import { motion } from "framer-motion";
import Image from "next/image";
import Link from "next/link";
import LanguageSelector from "./LanguageSelector";
import { localizePath } from "@/features/i18n/paths";
import { useLocale } from "@/features/i18n/useLocale";
import { getSiteLogo, isWinterLogoSeason } from "@/lib/seasonal-logo";
import styles from "./Footer.module.css";

interface LinkDef {
  label: string;
  /** Japanese label, used when the active locale is `ja`. */
  labelJa?: string;
  /** Simplified Chinese label, used when the active locale is `zh-CN`. */
  labelZh?: string;
  /** Korean label, used when the active locale is `ko`. */
  labelKo?: string;
  /** Hindi label, used when the active locale is `hi`. */
  labelHi?: string;
  /** Brazilian Portuguese label, used when the active locale is `pt-BR`. */
  labelPt?: string;
  /** German label, used when the active locale is `de`. */
  labelDe?: string;
  /** French label, used when the active locale is `fr`. */
  labelFr?: string;
  /** Spanish label, used when the active locale is `es`. */
  labelEs?: string;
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
  /** Korean group heading, used when the active locale is `ko`. */
  titleKo?: string;
  /** Hindi group heading, used when the active locale is `hi`. */
  titleHi?: string;
  /** Brazilian Portuguese group heading, used when the active locale is `pt-BR`. */
  titlePt?: string;
  /** German group heading, used when the active locale is `de`. */
  titleDe?: string;
  /** French group heading, used when the active locale is `fr`. */
  titleFr?: string;
  /** Spanish group heading, used when the active locale is `es`. */
  titleEs?: string;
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
    titleKo: "제품",
    titleHi: "उत्पाद",
    titlePt: "Produtos",
    titleDe: "Produkte",
    titleFr: "Produits",
    titleEs: "Productos",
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
    titleKo: "솔루션",
    titleHi: "समाधान",
    titlePt: "Soluções",
    titleDe: "Lösungen",
    titleFr: "Solutions",
    titleEs: "Soluciones",
    links: [
      { label: "Business", labelJa: "ビジネス", labelZh: "商业", labelKo: "비즈니스", labelHi: "बिज़नेस", labelPt: "Empresas", labelDe: "Geschäftskunden", labelFr: "Entreprises", labelEs: "Empresas" },
      { label: "Startups", labelJa: "スタートアップ", labelZh: "初创企业", labelKo: "스타트업", labelHi: "स्टार्टअप्स", labelPt: "Startups", labelDe: "Startups", labelFr: "Startups", labelEs: "Startups" },
      { label: "Research", labelJa: "研究", labelZh: "研究", labelKo: "리서치", labelHi: "रिसर्च", labelPt: "Pesquisa", labelDe: "Forschung", labelFr: "Recherche", labelEs: "Investigación" },
      { label: "Education", labelJa: "教育", labelZh: "教育", labelKo: "교육", labelHi: "शिक्षा", labelPt: "Educação", labelDe: "Bildung", labelFr: "Éducation", labelEs: "Educación" },
      { label: "Government", labelJa: "政府・公共", labelZh: "政府与公共部门", labelKo: "정부·공공", labelHi: "सरकार व सार्वजनिक क्षेत्र", labelPt: "Governo e setor público", labelDe: "Regierung und öffentlicher Sektor", labelFr: "Gouvernement et secteur public", labelEs: "Gobierno y sector público" },
    ],
  },
  {
    title: "Developers",
    titleJa: "開発者",
    titleZh: "开发者",
    titleKo: "개발자",
    titleHi: "डेवलपर्स",
    titlePt: "Desenvolvedores",
    titleDe: "Entwickler",
    titleFr: "Développeurs",
    titleEs: "Desarrolladores",
    links: [
      { label: "API overview", labelJa: "API概要", labelZh: "API 概览", labelKo: "API 개요", labelHi: "API का अवलोकन", labelPt: "Visão geral da API", labelDe: "API-Übersicht", labelFr: "Vue d’ensemble de l’API", labelEs: "Descripción general de la API", href: "/api" },
      { label: "Documentation", labelJa: "ドキュメント", labelZh: "文档", labelKo: "문서", labelHi: "दस्तावेज़ीकरण", labelPt: "Documentação", labelDe: "Dokumentation", labelFr: "Documentation", labelEs: "Documentación", external: true },
      { label: "Platform", labelJa: "プラットフォーム", labelZh: "平台", labelKo: "플랫폼", labelHi: "प्लेटफ़ॉर्म", labelPt: "Plataforma", labelDe: "Plattform", labelFr: "Plateforme", labelEs: "Plataforma", external: true },
      { label: "Changelog", labelJa: "変更履歴", labelZh: "更新日志", labelKo: "변경 이력", labelHi: "चेंजलॉग", labelPt: "Registro de alterações", labelDe: "Änderungsprotokoll", labelFr: "Journal des modifications", labelEs: "Registro de cambios", external: true },
      { label: "Status", labelJa: "ステータス", labelZh: "状态", labelKo: "상태", labelHi: "स्थिति", labelPt: "Status", labelDe: "Status", labelFr: "Statut", labelEs: "Estado", external: true },
    ],
  },
  {
    title: "Company",
    titleJa: "会社",
    titleZh: "公司",
    titleKo: "회사",
    titleHi: "कंपनी",
    titlePt: "Empresa",
    titleDe: "Unternehmen",
    titleFr: "Entreprise",
    titleEs: "Empresa",
    links: [
      { label: "About", labelJa: "会社概要", labelZh: "关于我们", labelKo: "회사 소개", labelHi: "हमारे बारे में", labelPt: "Sobre", labelDe: "Über uns", labelFr: "À propos", labelEs: "Acerca de", href: "/company" },
      { label: "Careers", labelJa: "採用情報", labelZh: "招聘", labelKo: "채용", labelHi: "करियर", labelPt: "Carreiras", labelDe: "Karriere", labelFr: "Carrières", labelEs: "Carreras", href: "/careers" },
      { label: "News", labelJa: "ニュース", labelZh: "新闻", labelKo: "뉴스", labelHi: "समाचार", labelPt: "Notícias", labelDe: "Neuigkeiten", labelFr: "Actualités", labelEs: "Noticias", href: "/news" },
      { label: "Contact", labelJa: "お問い合わせ", labelZh: "联系我们", labelKo: "문의하기", labelHi: "संपर्क करें", labelPt: "Contato", labelDe: "Kontakt", labelFr: "Contact", labelEs: "Contacto", href: "/contact" },
    ],
  },
  {
    title: "Legal",
    titleJa: "法的情報",
    titleZh: "法律",
    titleKo: "법률",
    titleHi: "कानूनी",
    titlePt: "Jurídico",
    titleDe: "Rechtliches",
    titleFr: "Mentions légales",
    titleEs: "Legal",
    links: [
      { label: "Terms of use", labelJa: "利用規約", labelZh: "使用条款", labelKo: "이용 약관", labelHi: "उपयोग की शर्तें", labelPt: "Termos de uso", labelDe: "Nutzungsbedingungen", labelFr: "Conditions d’utilisation", labelEs: "Términos de uso" },
      { label: "Privacy policy", labelJa: "プライバシーポリシー", labelZh: "隐私政策", labelKo: "개인정보 처리방침", labelHi: "गोपनीयता नीति", labelPt: "Política de privacidade", labelDe: "Datenschutzerklärung", labelFr: "Politique de confidentialité", labelEs: "Política de privacidad" },
      { label: "Other policies", labelJa: "その他のポリシー", labelZh: "其他政策", labelKo: "기타 정책", labelHi: "अन्य नीतियाँ", labelPt: "Outras políticas", labelDe: "Weitere Richtlinien", labelFr: "Autres politiques", labelEs: "Otras políticas" },
      { label: "Cookies", labelJa: "Cookie", labelZh: "Cookie", labelKo: "쿠키", labelHi: "कुकीज़", labelPt: "Cookies", labelDe: "Cookies", labelFr: "Cookies", labelEs: "Cookies" },
      { label: "Acceptable use", labelJa: "利用ポリシー", labelZh: "可接受使用政策", labelKo: "허용 사용 정책", labelHi: "स्वीकार्य उपयोग नीति", labelPt: "Uso aceitável", labelDe: "Zulässige Nutzung", labelFr: "Utilisation acceptable", labelEs: "Uso aceptable" },
    ],
  },
  {
    title: "Resources",
    titleJa: "リソース",
    titleZh: "资源",
    titleKo: "리소스",
    titleHi: "संसाधन",
    titlePt: "Recursos",
    titleDe: "Ressourcen",
    titleFr: "Ressources",
    titleEs: "Recursos",
    links: [
      { label: "All news", labelJa: "すべてのニュース", labelZh: "全部新闻", labelKo: "모든 뉴스", labelHi: "सभी समाचार", labelPt: "Todas as notícias", labelDe: "Alle Neuigkeiten", labelFr: "Toutes les actualités", labelEs: "Todas las noticias", href: "/news" },
      { label: "Research", labelJa: "研究", labelZh: "研究", labelKo: "리서치", labelHi: "रिसर्च", labelPt: "Pesquisa", labelDe: "Forschung", labelFr: "Recherche", labelEs: "Investigación", href: "/news?tag=research" },
      { label: "Building", labelJa: "構築", labelZh: "构建", labelKo: "빌드", labelHi: "बिल्ड", labelPt: "Construção", labelDe: "Entwicklung", labelFr: "Développement", labelEs: "Desarrollo", href: "/news?tag=build" },
      {
        label: "Product updates",
        labelJa: "製品アップデート",
        labelZh: "产品更新",
        labelKo: "제품 업데이트",
        labelHi: "उत्पाद अपडेट",
        labelPt: "Atualizações do produto",
        labelDe: "Produkt-Updates",
        labelFr: "Mises à jour produit",
        labelEs: "Actualizaciones del producto",
        href: "/news?tag=product",
      },
      {
        label: "Startups",
        labelJa: "スタートアップ",
        labelZh: "初创企业",
        labelKo: "스타트업",
        labelHi: "स्टार्टअप्स",
        labelPt: "Startups",
        labelDe: "Startups",
        labelFr: "Startups",
        labelEs: "Startups",
        href: "/news?tag=startups",
      },
    ],
  },
  {
    title: "Support",
    titleJa: "サポート",
    titleZh: "支持",
    titleKo: "지원",
    titleHi: "सहायता",
    titlePt: "Suporte",
    titleDe: "Support",
    titleFr: "Assistance",
    titleEs: "Soporte",
    links: [
      { label: "Help center", labelJa: "ヘルプセンター", labelZh: "帮助中心", labelKo: "도움말 센터", labelHi: "सहायता केंद्र", labelPt: "Central de ajuda", labelDe: "Hilfe-Center", labelFr: "Centre d’aide", labelEs: "Centro de ayuda" },
      { label: "Contact support", labelJa: "サポートに問い合わせる", labelZh: "联系支持", labelKo: "지원팀 문의", labelHi: "सहायता से संपर्क करें", labelPt: "Falar com o suporte", labelDe: "Support kontaktieren", labelFr: "Contacter l’assistance", labelEs: "Contactar con soporte" },
      { label: "FAQs", labelJa: "よくある質問", labelZh: "常见问题", labelKo: "자주 묻는 질문", labelHi: "अक्सर पूछे जाने वाले सवाल", labelPt: "Perguntas frequentes", labelDe: "Häufige Fragen", labelFr: "FAQ", labelEs: "Preguntas frecuentes" },
      { label: "Community", labelJa: "コミュニティ", labelZh: "社区", labelKo: "커뮤니티", labelHi: "कम्युनिटी", labelPt: "Comunidade", labelDe: "Community", labelFr: "Communauté", labelEs: "Comunidad" },
    ],
  },
  {
    title: "Social",
    titleJa: "ソーシャル",
    titleZh: "社交",
    titleKo: "소셜",
    titleHi: "सोशल",
    titlePt: "Redes sociais",
    titleDe: "Soziale Medien",
    titleFr: "Réseaux sociaux",
    titleEs: "Redes sociales",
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
    titleKo: "더보기",
    titleHi: "और देखें",
    titlePt: "Mais",
    titleDe: "Mehr",
    titleFr: "Plus",
    titleEs: "Más",
    links: [
      { label: "Stories", labelJa: "ストーリー", labelZh: "故事", labelKo: "스토리", labelHi: "कहानियाँ", labelPt: "Histórias", labelDe: "Geschichten", labelFr: "Histoires", labelEs: "Historias" },
      { label: "Academy", labelJa: "アカデミー", labelZh: "学院", labelKo: "아카데미", labelHi: "अकादमी", labelPt: "Academia", labelDe: "Akademie", labelFr: "Académie", labelEs: "Academia" },
      { label: "Podcast", labelJa: "ポッドキャスト", labelZh: "播客", labelKo: "팟캐스트", labelHi: "पॉडकास्ट", labelPt: "Podcast", labelDe: "Podcast", labelFr: "Podcast", labelEs: "Podcast" },
      { label: "RSS" },
      { label: "Brand", labelJa: "ブランド", labelZh: "品牌", labelKo: "브랜드", labelHi: "ब्रांड", labelPt: "Marca", labelDe: "Marke", labelFr: "Marque", labelEs: "Marca" },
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

function FooterLink({ label, labelJa, labelZh, labelKo, labelHi, labelPt, labelDe, labelFr, labelEs, href = "#", external }: LinkDef) {
  const { locale } = useLocale();
  const content = (
    <>
      {locale === "ja" && labelJa
        ? labelJa
        : locale === "zh-CN" && labelZh
          ? labelZh
          : locale === "ko" && labelKo
            ? labelKo
            : locale === "hi" && labelHi
              ? labelHi
              : locale === "pt-BR" && labelPt
                ? labelPt
                : locale === "de" && labelDe
                  ? labelDe
                  : locale === "fr" && labelFr
                    ? labelFr
                    : locale === "es" && labelEs
                      ? labelEs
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
  const logoDate = new Date();
  const logo = getSiteLogo(logoDate);
  const isWinterLogo = isWinterLogoSeason(logoDate);
  return (
    <footer className={styles.footer} id="site-footer">
      <div className={styles.inner}>
        <div className={styles.brand}>
          <div className={styles.brandTop}>
            <Link
              className={`${styles.logo} ${isWinterLogo ? styles.logoWinter : ""}`}
              href={localizePath(locale, "/")}
              aria-label={
                locale === "ja"
                  ? "Nexxupp ホーム"
                  : locale === "zh-CN"
                    ? "Nexxupp 首页"
                    : locale === "ko"
                      ? "Nexxupp 홈"
                      : locale === "hi"
                        ? "Nexxupp होम"
                        : locale === "pt-BR"
                          ? "Página inicial da Nexxupp"
                          : locale === "de"
                            ? "Nexxupp Startseite"
                            : locale === "fr"
                              ? "Accueil Nexxupp"
                              : locale === "es"
                                ? "Inicio de Nexxupp"
                                : "Nexxupp home"
              }
            >
              <Image
                src={logo.src}
                alt="Nexxupp"
                width={logo.width}
                height={logo.height}
              />
            </Link>
            <p className={styles.tagline}>
              {locale === "ja"
                ? "毎日使うツールを、ひとつのアカウントで。"
                : locale === "zh-CN"
                  ? "一个账号，管理团队每天使用的所有工具。"
                  : locale === "ko"
                    ? "팀이 매일 사용하는 모든 도구를 하나의 계정으로."
                    : locale === "hi"
                      ? "आपकी टीम जिन टूल्स को रोज़ाना इस्तेमाल करती है, उन सबके लिए एक ही अकाउंट।"
                      : locale === "pt-BR"
                        ? "Uma única conta para as ferramentas que sua equipe usa todos os dias."
                        : locale === "de"
                          ? "Ein Konto für die Tools, die dein Team täglich nutzt."
                          : locale === "fr"
                            ? "Un seul compte pour les outils que votre équipe utilise au quotidien."
                            : locale === "es"
                              ? "Una sola cuenta para las herramientas que tu equipo usa cada día."
                              : "One account for the tools your team uses every day."}
            </p>
            <small className={styles.copyright} suppressHydrationWarning>
              © {new Date().getFullYear()} Nexxupp.{" "}
              {locale === "ja"
                ? "無断転載を禁じます。"
                : locale === "zh-CN"
                  ? "保留所有权利。"
                  : locale === "ko"
                    ? "모든 권리 보유."
                    : locale === "hi"
                      ? "सर्वाधिकार सुरक्षित।"
                      : locale === "pt-BR"
                        ? "Todos os direitos reservados."
                        : locale === "de"
                          ? "Alle Rechte vorbehalten."
                          : locale === "fr"
                            ? "Tous droits réservés."
                            : locale === "es"
                              ? "Todos los derechos reservados."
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
            locale === "ja"
              ? "フッター"
              : locale === "zh-CN"
                ? "页脚"
                : locale === "ko"
                  ? "푸터"
                  : locale === "hi"
                    ? "फ़ुटर"
                    : locale === "pt-BR"
                      ? "Rodapé"
                      : locale === "de"
                        ? "Fußzeile"
                        : locale === "fr"
                          ? "Pied de page"
                          : locale === "es"
                            ? "Pie de página"
                            : "Footer"
          }
        >
          {GROUPS.map((group) => (
            <section key={group.title} className={styles.col}>
              <h3>
                {locale === "ja" && group.titleJa
                  ? group.titleJa
                  : locale === "zh-CN" && group.titleZh
                    ? group.titleZh
                    : locale === "ko" && group.titleKo
                      ? group.titleKo
                      : locale === "hi" && group.titleHi
                        ? group.titleHi
                        : locale === "pt-BR" && group.titlePt
                          ? group.titlePt
                          : locale === "de" && group.titleDe
                            ? group.titleDe
                            : locale === "fr" && group.titleFr
                              ? group.titleFr
                              : locale === "es" && group.titleEs
                                ? group.titleEs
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
