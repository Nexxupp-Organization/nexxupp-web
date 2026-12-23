"use client";

import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import Image from "next/image";
import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import { getNewsPosts, getNewsPostsByTag, searchNewsPosts } from "@/features/news/api";
import LocalizedLink from "@/features/i18n/LocalizedLink";
import LanguageSelector from "@/components/Footer/LanguageSelector";
import { localizePath, stripLocalePrefix } from "@/features/i18n/paths";
import { localizedNewsTag } from "@/features/i18n/tags";
import { useLocale } from "@/features/i18n/useLocale";
import type { NewsPostSummary } from "@/features/news/types";
import { getSiteLogo, isWinterLogoSeason } from "@/lib/seasonal-logo";
import styles from "./Navbar.module.css";

const MotionLink = motion.create(Link);

/** Pick the localized variant for the active locale. */
function pickLabel(
  locale: string,
  en: string,
  ja?: string,
  zh?: string,
  ko?: string,
  hi?: string,
  pt?: string,
  de?: string,
  fr?: string,
  es?: string
): string {
  if (locale === "ja" && ja) return ja;
  if (locale === "zh-CN" && zh) return zh;
  if (locale === "ko" && ko) return ko;
  if (locale === "hi" && hi) return hi;
  if (locale === "pt-BR" && pt) return pt;
  if (locale === "de" && de) return de;
  if (locale === "fr" && fr) return fr;
  if (locale === "es" && es) return es;
  return en;
}

interface TabDef {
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
  href: string;
  /** Opens a dropdown instead of navigating. */
  menu?: boolean;
}

const TABS: TabDef[] = [
  { label: "Home", labelJa: "ホーム", labelZh: "首页", labelKo: "홈", labelHi: "होम", labelPt: "Início", labelDe: "Startseite", labelFr: "Accueil", labelEs: "Inicio", href: "/" },
  { label: "News", labelJa: "ニュース", labelZh: "新闻", labelKo: "뉴스", labelHi: "समाचार", labelPt: "Notícias", labelDe: "Neuigkeiten", labelFr: "Actualités", labelEs: "Noticias", href: "/news" },
  { label: "Products", labelJa: "製品", labelZh: "产品", labelKo: "제품", labelHi: "उत्पाद", labelPt: "Produtos", labelDe: "Produkte", labelFr: "Produits", labelEs: "Productos", href: "/cortex", menu: true },
];

interface ProductDef {
  label: string;
  description: string;
  descriptionJa?: string;
  descriptionZh?: string;
  descriptionKo?: string;
  descriptionHi?: string;
  descriptionPt?: string;
  descriptionDe?: string;
  descriptionFr?: string;
  descriptionEs?: string;
  href: string;
  /** Preview artwork; products without art fall back to an empty panel. */
  image?: string;
}

const PRODUCTS: ProductDef[] = [
  {
    label: "Cortex",
    description: "The AI layer for your entire workspace",
    descriptionJa: "ワークスペース全体のためのAIレイヤー",
    descriptionZh: "适用于整个工作区的 AI 层",
    descriptionKo: "작업 공간 전체를 위한 AI 레이어",
    descriptionHi: "आपके पूरे वर्कस्पेस के लिए AI परत",
    descriptionPt: "A camada de IA para todo o seu espaço de trabalho",
    descriptionDe: "Die KI-Schicht für deinen gesamten Arbeitsbereich",
    descriptionFr: "La couche d’IA pour tout votre espace de travail",
    descriptionEs: "La capa de IA para todo tu espacio de trabajo",
    href: "/cortex",
    image:
      "https://res.cloudinary.com/du4spgezw/image/upload/v1794828808/Braided_Steel_Brain_Sculpture_hgfhhg.png",
  },
  {
    label: "Luna",
    description: "Coming soon",
    descriptionJa: "近日公開",
    descriptionZh: "即将推出",
    descriptionKo: "곧 출시 예정",
    descriptionHi: "जल्द आ रहा है",
    descriptionPt: "Em breve",
    descriptionDe: "Demnächst verfügbar",
    descriptionFr: "Bientôt disponible",
    descriptionEs: "Próximamente",
    href: "/luna",
  },
];

const MODES = [
  {
    label: "Search",
    labelJa: "検索",
    labelZh: "搜索",
    labelKo: "검색",
    labelHi: "खोज",
    labelPt: "Busca",
    labelDe: "Suche",
    labelFr: "Recherche",
    labelEs: "Buscar",
    placeholder: "Search news, research, and stories",
    placeholderJa: "ニュース、研究、ストーリーを検索",
    placeholderZh: "搜索新闻、研究与故事",
    placeholderKo: "뉴스, 리서치, 스토리 검색",
    placeholderHi: "समाचार, रिसर्च और कहानियाँ खोजें",
    placeholderPt: "Buscar notícias, pesquisas e histórias",
    placeholderDe: "Neuigkeiten, Forschung und Geschichten durchsuchen",
    placeholderFr: "Rechercher des actualités, des recherches et des histoires",
    placeholderEs: "Buscar noticias, investigaciones e historias",
    className: `${styles.modeBtn} ${styles.icSearch}`,
    icon: (
      <>
        <circle cx="7" cy="7" r="5.2" />
        <path d="M11 11l3.5 3.5" />
      </>
    ),
  },
  {
    label: "Search legal and policies",
    labelJa: "法務・ポリシーを検索",
    labelZh: "搜索法律与政策",
    labelKo: "법률 및 정책 검색",
    labelHi: "कानूनी नियम और नीतियाँ खोजें",
    labelPt: "Buscar leis e políticas",
    labelDe: "Rechtliches und Richtlinien durchsuchen",
    labelFr: "Rechercher dans le juridique et les politiques",
    labelEs: "Buscar leyes y políticas",
    placeholder: "Search company legal and policy documents",
    placeholderJa: "会社の法務・ポリシー文書を検索",
    placeholderZh: "搜索公司法律与政策文档",
    placeholderKo: "회사 법률 및 정책 문서 검색",
    placeholderHi: "कंपनी के कानूनी और नीति दस्तावेज़ खोजें",
    placeholderPt: "Buscar documentos jurídicos e políticas da empresa",
    placeholderDe: "Rechts- und Richtliniendokumente des Unternehmens durchsuchen",
    placeholderFr: "Rechercher dans les documents juridiques et les politiques de l’entreprise",
    placeholderEs: "Buscar documentos legales y políticas de la empresa",
    className: `${styles.modeBtn} ${styles.icImage}`,
    icon: (
      <>
        <path d="M8 2v11M4.5 13h7M2.5 4.5h11" />
        <path d="M2.5 4.5L1 8h3L2.5 4.5ZM13.5 4.5L12 8h3l-1.5-3.5Z" />
      </>
    ),
  },
  {
    label: "Search videos",
    labelJa: "動画を検索",
    labelZh: "搜索视频",
    labelKo: "동영상 검색",
    labelHi: "वीडियो खोजें",
    labelPt: "Buscar vídeos",
    labelDe: "Videos durchsuchen",
    labelFr: "Rechercher des vidéos",
    labelEs: "Buscar vídeos",
    placeholder: "Search videos, explainers, and clips",
    placeholderJa: "動画、解説、クリップを検索",
    placeholderZh: "搜索视频、解说和短片",
    placeholderKo: "동영상, 해설, 클립 검색",
    placeholderHi: "वीडियो, व्याख्याएँ और क्लिप खोजें",
    placeholderPt: "Buscar vídeos, explicações e clipes",
    placeholderDe: "Videos, Erklärungen und Clips durchsuchen",
    placeholderFr: "Rechercher des vidéos, des explications et des extraits",
    placeholderEs: "Buscar vídeos, explicaciones y clips",
    className: `${styles.modeBtn} ${styles.icVideo}`,
    icon: <path d="M3.5 2.5v11l9.5-5.5z" />,
  },
];

interface PreviewRow {
  id: string;
  slug: string;
  title: string;
  excerpt: string | null;
  cover: string | null;
  meta: string;
}

interface MenuLink {
  label: string;
  labelJa?: string;
  labelZh?: string;
  labelKo?: string;
  labelHi?: string;
  labelPt?: string;
  labelDe?: string;
  labelFr?: string;
  labelEs?: string;
  href: string;
  icon?: { letter: string; color: string };
}

interface MenuGroup {
  label: string;
  labelJa?: string;
  labelZh?: string;
  labelKo?: string;
  labelHi?: string;
  labelPt?: string;
  labelDe?: string;
  labelFr?: string;
  labelEs?: string;
  links: MenuLink[];
}

// Matches the search results dropdown (.results in Navbar.module.css).
const MENU_PANEL_VARIANTS = {
  hidden: { opacity: 0, y: -4 },
  visible: { opacity: 1, y: 0 },
  exit: { opacity: 0, y: -4 },
};

const MENU_LINK_VARIANTS = {
  rest: { backgroundColor: "rgba(0, 0, 0, 0)" },
  hover: { backgroundColor: "#1a1a1a" },
};

const LEGAL_LINKS = [
  { label: "Privacy Policy", labelJa: "プライバシーポリシー", labelZh: "隐私政策", labelKo: "개인정보 처리방침", labelHi: "गोपनीयता नीति", labelPt: "Política de privacidade", labelDe: "Datenschutzerklärung", labelFr: "Politique de confidentialité", labelEs: "Política de privacidad", href: "#" },
  { label: "Terms of Use", labelJa: "利用規約", labelZh: "使用条款", labelKo: "이용 약관", labelHi: "उपयोग की शर्तें", labelPt: "Termos de uso", labelDe: "Nutzungsbedingungen", labelFr: "Conditions d’utilisation", labelEs: "Términos de uso", href: "#" },
  { label: "Other Policies", labelJa: "その他のポリシー", labelZh: "其他政策", labelKo: "기타 정책", labelHi: "अन्य नीतियाँ", labelPt: "Outras políticas", labelDe: "Weitere Richtlinien", labelFr: "Autres politiques", labelEs: "Otras políticas", href: "#" },
] as const;

function buildMenu(): MenuGroup[] {
  return [
    {
      label: "Product",
      labelJa: "製品",
      labelZh: "产品",
      labelKo: "제품",
      labelHi: "उत्पाद",
      labelPt: "Produto",
      labelDe: "Produkt",
      labelFr: "Produit",
      labelEs: "Producto",
      links: [
        {
          label: "Overview",
          labelJa: "概要",
          labelZh: "概览",
          labelKo: "개요",
          labelHi: "अवलोकन",
          labelPt: "Visão geral",
          labelDe: "Übersicht",
          labelFr: "Vue d’ensemble",
          labelEs: "Descripción general",
          href: "/",
          icon: { letter: "H", color: "#7b3fe4" },
        },
        {
          label: "News",
          labelJa: "ニュース",
          labelZh: "新闻",
          labelKo: "뉴스",
          labelHi: "समाचार",
          labelPt: "Notícias",
          labelDe: "Neuigkeiten",
          labelFr: "Actualités",
          labelEs: "Noticias",
          href: "/news",
          icon: { letter: "N", color: "#146ef5" },
        },
        {
          label: "Cortex",
          href: "/cortex",
          icon: { letter: "C", color: "#f5b301" },
        },
      ],
    },
    {
      label: "Resources",
      labelJa: "リソース",
      labelZh: "资源",
      labelKo: "리소스",
      labelHi: "संसाधन",
      labelPt: "Recursos",
      labelDe: "Ressourcen",
      labelFr: "Ressources",
      labelEs: "Recursos",
      links: [
        { label: "All news", labelJa: "すべてのニュース", labelZh: "全部新闻", labelKo: "모든 뉴스", labelHi: "सभी समाचार", labelPt: "Todas as notícias", labelDe: "Alle Neuigkeiten", labelFr: "Toutes les actualités", labelEs: "Todas las noticias", href: "/news" },
        { label: "Business", labelJa: "ビジネス", labelZh: "商业", labelKo: "비즈니스", labelHi: "बिज़नेस", labelPt: "Empresas", labelDe: "Geschäftskunden", labelFr: "Entreprises", labelEs: "Empresas", href: "#" },
        { label: "Developer", labelJa: "開発者", labelZh: "开发者", labelKo: "개발자", labelHi: "डेवलपर", labelPt: "Desenvolvedor", labelDe: "Entwickler", labelFr: "Développeur", labelEs: "Desarrollador", href: "#" },
        { label: "Help docs", labelJa: "ヘルプドキュメント", labelZh: "帮助文档", labelKo: "도움말 문서", labelHi: "सहायता दस्तावेज़", labelPt: "Documentação de ajuda", labelDe: "Hilfedokumente", labelFr: "Documentation d’aide", labelEs: "Documentación de ayuda", href: "#" },
      ],
    },
    {
      label: "Company",
      labelJa: "会社",
      labelZh: "公司",
      labelKo: "회사",
      labelHi: "कंपनी",
      labelPt: "Empresa",
      labelDe: "Unternehmen",
      labelFr: "Entreprise",
      labelEs: "Empresa",
      links: [
        { label: "About", labelJa: "会社概要", labelZh: "关于我们", labelKo: "회사 소개", labelHi: "हमारे बारे में", labelPt: "Sobre", labelDe: "Über uns", labelFr: "À propos", labelEs: "Acerca de", href: "#" },
        { label: "Support", labelJa: "サポート", labelZh: "支持", labelKo: "지원", labelHi: "सहायता", labelPt: "Suporte", labelDe: "Support", labelFr: "Assistance", labelEs: "Soporte", href: "#" },
        { label: "Advertise with us", labelJa: "広告掲載", labelZh: "与我们合作推广", labelKo: "광고 문의", labelHi: "हमारे साथ विज्ञापन करें", labelPt: "Anuncie conosco", labelDe: "Bei uns werben", labelFr: "Annoncez avec nous", labelEs: "Anúnciate con nosotros", href: "#" },
        { label: "Wall of love", labelJa: "お客様の声", labelZh: "用户评价", labelKo: "고객 후기", labelHi: "ग्राहकों के अनुभव", labelPt: "Depoimentos de clientes", labelDe: "Kundenstimmen", labelFr: "Témoignages clients", labelEs: "Testimonios de clientes", href: "#" },
      ],
    },
  ];
}

function toNewsRow(post: NewsPostSummary, locale: string): PreviewRow {
  const tagName = post.tag ? localizedNewsTag(post.tag, locale) : null;
  const meta =
    locale === "ja"
      ? `${tagName ?? "タグなし"} · ${post.read_time_minutes}分`
      : locale === "zh-CN"
        ? `${tagName ?? "未分类"} · ${post.read_time_minutes} 分钟`
        : locale === "ko"
          ? `${tagName ?? "태그 없음"} · ${post.read_time_minutes}분`
          : locale === "hi"
            ? `${tagName ?? "बिना टैग"} · ${post.read_time_minutes} मिनट`
            : locale === "pt-BR"
              ? `${tagName ?? "sem tag"} · ${post.read_time_minutes} min`
              : locale === "de"
                ? `${tagName ?? "ohne Tag"} · ${post.read_time_minutes} Min.`
                : locale === "fr"
                  ? `${tagName ?? "sans tag"} · ${post.read_time_minutes} min`
                  : locale === "es"
                    ? `${tagName ?? "sin etiqueta"} · ${post.read_time_minutes} min`
                    : `${tagName ?? "untagged"} · ${post.read_time_minutes} min`;
  return {
    id: post.id,
    slug: post.slug,
    title: post.title,
    excerpt: post.excerpt,
    cover: post.cover_image,
    meta,
  };
}

function Skeleton({ className }: { className?: string }) {
  return <span className={`${styles.sk} ${className ?? ""}`} aria-hidden="true" />;
}

// Mouse-drag scrolling for the horizontal rail: touch already swipes
// natively, but desktop users would otherwise need Shift+wheel. A short
// movement threshold keeps plain clicks on the cards working.
function useDragScroll() {
  const drag = useRef({
    startX: 0,
    startLeft: 0,
    active: false,
    moved: false,
  });

  function onPointerDown(e: React.PointerEvent<HTMLDivElement>) {
    if (e.pointerType !== "mouse" || e.button !== 0) return;
    drag.current = {
      startX: e.clientX,
      startLeft: e.currentTarget.scrollLeft,
      active: true,
      moved: false,
    };
  }

  function onPointerMove(e: React.PointerEvent<HTMLDivElement>) {
    const d = drag.current;
    if (!d.active) return;
    const dx = e.clientX - d.startX;
    if (!d.moved && Math.abs(dx) < 5) return;
    if (!d.moved) {
      d.moved = true;
      e.currentTarget.setPointerCapture(e.pointerId);
    }
    e.currentTarget.scrollLeft = d.startLeft - dx;
  }

  function onPointerUp() {
    drag.current.active = false;
  }

  function onClickCapture(e: React.MouseEvent<HTMLDivElement>) {
    if (!drag.current.moved) return;
    // The pointer moved, so this was a drag, not a tap on a card.
    drag.current.moved = false;
    e.preventDefault();
    e.stopPropagation();
  }

  return {
    onPointerDown,
    onPointerMove,
    onPointerUp,
    onPointerCancel: onPointerUp,
    onClickCapture,
  };
}

function SkeletonRows({ count = 3 }: { count?: number }) {
  return (
    <>
      {Array.from({ length: count }).map((_, i) => (
        <div key={i} className={styles.skRow} aria-hidden="true">
          <Skeleton className={styles.skThumb} />
          <div className={styles.skBody}>
            <Skeleton className={styles.skTitle} />
            <Skeleton className={styles.skLine} />
          </div>
        </div>
      ))}
    </>
  );
}

export default function Navbar() {
  const { locale } = useLocale();
  const pathname = usePathname();
  const router = useRouter();
  const logoDate = new Date();
  const logo = getSiteLogo(logoDate);
  const isWinterLogo = isWinterLogoSeason(logoDate);
  const [active, setActive] = useState(0);
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  // Phone layout: the search starts as just its mode options and expands into
  // the full field once an option is pressed. CSS applies this under 640px.
  const [searchOpen, setSearchOpen] = useState(false);
  const [highlight, setHighlight] = useState(0);
  const [remote, setRemote] = useState<{
    q: string;
    locale: string;
    rows: PreviewRow[] | null;
  } | null>(null);
  const [latest, setLatest] = useState<{
    locale: string;
    rows: PreviewRow[];
  } | null>(null);
  const [products, setProducts] = useState<{
    locale: string;
    rows: PreviewRow[];
  } | null>(null);
  const [latestLoading, setLatestLoading] = useState(false);
  // Dropdown site menu opened from the burger.
  const [menuOpen, setMenuOpen] = useState(false);
  // Products tab dropdown.
  const [productsOpen, setProductsOpen] = useState(false);
  const [activeProduct, setActiveProduct] = useState(0);
  const reduceMotion = useReducedMotion();
  const railDrag = useDragScroll();
  const menu = buildMenu();
  const inputRef = useRef<HTMLInputElement>(null);
  const searchRef = useRef<HTMLDivElement>(null);
  const productsMenuRef = useRef<HTMLDivElement>(null);
  const productsCloseTimer = useRef<number | null>(null);
  const tabRefs = useRef<(HTMLElement | null)[]>([]);
  const burgerRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLElement>(null);
  // Tab underline geometry. Measured from the active tab by default, and
  // re-measured from whichever tab the pointer (or keyboard focus) is on so
  // the line follows the cursor; it springs back to the active tab on leave.
  // The underline is mounted once and moved with an explicit spring so it can
  // never animate in from a stale snapshot origin.
  const [bar, setBar] = useState<{ x: number; width: number } | null>(null);
  const measureTab = useCallback((index: number) => {
    const el = index >= 0 ? tabRefs.current[index] : null;
    setBar(el ? { x: el.offsetLeft, width: el.offsetWidth } : null);
  }, []);
  // A tab stays active inside its section (e.g. News on /news/[id]).
  // Home only matches exactly — every path starts with "/".
  const { pathname: barePathname } = stripLocalePrefix(pathname ?? "/");
  function isActive(href: string): boolean {
    if (barePathname === href) return true;
    return href !== "/" && barePathname.startsWith(`${href}/`);
  }
  const activeTab = TABS.findIndex((t) => isActive(t.href));

  useLayoutEffect(() => {
    function measure() {
      measureTab(activeTab);
    }
    measure();
    window.addEventListener("resize", measure);
    document.fonts?.ready.then(measure).catch(() => {});
    return () => window.removeEventListener("resize", measure);
  }, [pathname, activeTab, measureTab]);

  // Live backend search (debounced, Search mode only).
  useEffect(() => {
    const q = query.trim();
    if (!q || active !== 0) return;
    let cancelled = false;
    const t = setTimeout(async () => {
      try {
        const res = await searchNewsPosts({ q, per_page: 6, locale });
        if (cancelled) return;
        setRemote({
          q,
          locale,
          rows: res.posts.map((post) => toNewsRow(post, locale)),
        });
        setHighlight(0);
      } catch {
        if (!cancelled) setRemote({ q, locale, rows: null });
      }
    }, 250);
    return () => {
      cancelled = true;
      clearTimeout(t);
    };
  }, [query, active, locale]);

  const trimmedQuery = query.trim();
  // Cached rows are keyed by locale so switching language never shows the
  // previous language and the next open/query fetches the new one.
  const latestRows = latest && latest.locale === locale ? latest.rows : null;
  const productRows =
    products && products.locale === locale ? products.rows : null;
  const remoteMatch =
    remote && remote.q === trimmedQuery && remote.locale === locale
      ? remote
      : null;
  // Only the magnifier mode searches news; the other modes have no backend.
  const newsMode = active === 0;
  const searching = newsMode && trimmedQuery !== "" && remoteMatch === null;
  const failed =
    newsMode &&
    trimmedQuery !== "" &&
    remoteMatch !== null &&
    remoteMatch.rows === null;
  const displayed: PreviewRow[] =
    !newsMode
      ? []
      : trimmedQuery === ""
        ? (latestRows ?? [])
        : (remoteMatch?.rows ?? []);

  async function ensureLatest() {
    if ((latest !== null && latest.locale === locale) || latestLoading) return;
    setLatestLoading(true);
    try {
      const res = await getNewsPosts({ per_page: 4, locale });
      setLatest({ locale, rows: res.posts.map((post) => toNewsRow(post, locale)) });
      setHighlight(0);
    } catch {
      // Leave the dropdown closed; errors surface once the user types.
    }
    try {
      const pres = await getNewsPostsByTag("product", { per_page: 8, locale });
      setProducts({
        locale,
        rows: pres.posts.map((post) => toNewsRow(post, locale)),
      });
    } catch {
      // Missing tag etc. — rail shows its empty state.
      setProducts({ locale, rows: [] });
    } finally {
      setLatestLoading(false);
    }
  }

  useEffect(() => {
    function onPointerDown(e: MouseEvent) {
      if (searchRef.current && !searchRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    }
    function onKeyDown(e: KeyboardEvent) {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        const input = inputRef.current;
        if (!input) return;
        if (document.activeElement === input) {
          // Second press closes the search.
          setOpen(false);
          setSearchOpen(false);
          input.blur();
        } else {
          input.focus();
        }
      }
    }
    document.addEventListener("mousedown", onPointerDown);
    document.addEventListener("keydown", onKeyDown);
    return () => {
      document.removeEventListener("mousedown", onPointerDown);
      document.removeEventListener("keydown", onKeyDown);
    };
  }, []);

  function choose(row: PreviewRow) {
    setOpen(false);
    inputRef.current?.blur();
    router.push(localizePath(locale, `/news/${row.slug}`));
  }

  function openMenu() {
    setMenuOpen(true);
  }

  function closeMenu() {
    setMenuOpen(false);
    burgerRef.current?.focus();
  }

  // Products tab: opens on hover, closes shortly after the pointer leaves so
  // the pointer can cross the gap into the panel without flickering.
  function openProducts() {
    if (productsCloseTimer.current !== null) {
      window.clearTimeout(productsCloseTimer.current);
      productsCloseTimer.current = null;
    }
    setActiveProduct(0);
    setProductsOpen(true);
  }

  function closeProductsSoon() {
    if (productsCloseTimer.current !== null) {
      window.clearTimeout(productsCloseTimer.current);
    }
    productsCloseTimer.current = window.setTimeout(() => {
      setProductsOpen(false);
      productsCloseTimer.current = null;
    }, 150);
  }

  useEffect(
    () => () => {
      if (productsCloseTimer.current !== null) {
        window.clearTimeout(productsCloseTimer.current);
      }
    },
    []
  );

  // Esc closes and returns focus to the trigger; outside clicks dismiss.
  useEffect(() => {
    if (!menuOpen) return;
    function onMenuKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") {
        e.preventDefault();
        setMenuOpen(false);
        burgerRef.current?.focus();
      }
    }
    function onPointerDown(e: MouseEvent) {
      const target = e.target as Node;
      if (menuRef.current?.contains(target)) return;
      if (burgerRef.current?.contains(target)) return;
      // The navbar language selector renders its popup on document.body.
      if ((target as Element).closest?.("[data-language-popup]")) return;
      setMenuOpen(false);
    }
    document.addEventListener("keydown", onMenuKeyDown);
    document.addEventListener("mousedown", onPointerDown);
    return () => {
      document.removeEventListener("keydown", onMenuKeyDown);
      document.removeEventListener("mousedown", onPointerDown);
    };
  }, [menuOpen]);

  // Products tab dropdown: Esc closes, outside clicks dismiss.
  useEffect(() => {
    if (!productsOpen) return;
    function onProductsKeyDown(e: KeyboardEvent) {
      if (e.key === "Escape") setProductsOpen(false);
    }
    function onProductsPointerDown(e: MouseEvent) {
      if (productsMenuRef.current?.contains(e.target as Node)) return;
      setProductsOpen(false);
    }
    document.addEventListener("keydown", onProductsKeyDown);
    document.addEventListener("mousedown", onProductsPointerDown);
    return () => {
      document.removeEventListener("keydown", onProductsKeyDown);
      document.removeEventListener("mousedown", onProductsPointerDown);
    };
  }, [productsOpen]);

  function onInputKeyDown(e: React.KeyboardEvent) {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      setOpen(true);
      setHighlight((h) => (displayed.length ? (h + 1) % displayed.length : 0));
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setHighlight((h) =>
        displayed.length ? (h - 1 + displayed.length) % displayed.length : 0
      );
    } else if (e.key === "Enter") {
      if (open && displayed[highlight]) choose(displayed[highlight]);
    } else if (e.key === "Escape") {
      setOpen(false);
      setSearchOpen(false);
      inputRef.current?.blur();
    }
  }
  return (
    <>
      <header className={styles.nav}>
      <LocalizedLink
        className={`${styles.logo} ${isWinterLogo ? styles.logoWinter : ""}`}
        href="/"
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
        onClick={() => setMenuOpen(false)}
      >
        <Image
          src={logo.src}
          alt="Nexxupp logo"
          width={logo.width}
          height={logo.height}
          priority
        />
      </LocalizedLink>

      <div className={styles.tabs}>
        {TABS.map((tab, i) => {
          const tabLabel = pickLabel(
            locale,
            tab.label,
            tab.labelJa,
            tab.labelZh,
            tab.labelKo,
            tab.labelHi,
            tab.labelPt,
            tab.labelDe,
            tab.labelFr,
            tab.labelEs
          );
          if (tab.menu) {
            return (
              <div
                key={tab.label}
                className={styles.menuWrap}
                ref={(el) => {
                  productsMenuRef.current = el;
                  if (el) tabRefs.current[i] = el;
                }}
                onMouseEnter={() => {
                  openProducts();
                  measureTab(i);
                }}
                onMouseLeave={() => {
                  closeProductsSoon();
                  measureTab(activeTab);
                }}
              >
                <button
                  type="button"
                  className={`${styles.tab} ${styles.tabButton} ${
                    isActive(tab.href) ? styles.active : ""
                  }`}
                  aria-haspopup="menu"
                  aria-expanded={productsOpen}
                  onFocus={() => measureTab(i)}
                  onBlur={(e) => {
                    // Keep the line on Products while focus is inside the menu.
                    if (!productsMenuRef.current?.contains(e.relatedTarget as Node)) {
                      measureTab(activeTab);
                    }
                  }}
                  onClick={openProducts}
                >
                  {tabLabel}
                </button>
                <AnimatePresence>
                  {productsOpen && (
                    <motion.div
                      className={styles.menuPanel}
                      role="menu"
                      initial={{ opacity: 0, y: -4 }}
                      animate={{ opacity: 1, y: 0 }}
                      exit={{ opacity: 0, y: -4 }}
                      transition={{ duration: 0.15 }}
                    >
                      {PRODUCTS.map((product, i) => (
                        <LocalizedLink
                          key={product.label}
                          href={product.href}
                          role="menuitem"
                          className={styles.menuItem}
                          data-active={activeProduct === i ? "true" : undefined}
                          onClick={() => setProductsOpen(false)}
                          onPointerEnter={() => setActiveProduct(i)}
                          onFocus={() => setActiveProduct(i)}
                        >
                          <span className={styles.menuItemContent}>
                            <span className={styles.menuText}>
                              <span className={styles.menuTitle}>
                                {product.label}
                              </span>
                              <span className={styles.menuDesc}>
                                {pickLabel(
                                  locale,
                                  product.description,
                                  product.descriptionJa,
                                  product.descriptionZh,
                                  product.descriptionKo,
                                  product.descriptionHi,
                                  product.descriptionPt,
                                  product.descriptionDe,
                                  product.descriptionFr,
                                  product.descriptionEs
                                )}
                              </span>
                            </span>
                          </span>
                        </LocalizedLink>
                      ))}
                    </motion.div>
                  )}
                </AnimatePresence>
              </div>
            );
          }
          return (
            <LocalizedLink
              key={tab.label}
              ref={(el) => {
                tabRefs.current[i] = el;
              }}
              href={tab.href}
              className={`${styles.tab} ${isActive(tab.href) ? styles.active : ""}`}
              aria-current={isActive(tab.href) ? "page" : undefined}
              onMouseEnter={() => measureTab(i)}
              onMouseLeave={() => measureTab(activeTab)}
              onFocus={() => measureTab(i)}
              onBlur={() => measureTab(activeTab)}
              onClick={() => {
                setMenuOpen(false);
                setProductsOpen(false);
              }}
            >
              {tabLabel}
            </LocalizedLink>
          );
        })}
        {bar !== null && (
          <motion.span
            className={styles.underlineBar}
            aria-hidden="true"
            initial={false}
            animate={{ x: bar.x, width: bar.width }}
            transition={{ type: "spring", stiffness: 400, damping: 40 }}
          />
        )}
      </div>

      <div
        className={styles.search}
        ref={searchRef}
        data-open={searchOpen ? "true" : undefined}
      >
        <div
          className={styles.pill}
          role="group"
          aria-label={
            locale === "ja"
              ? "検索タイプ"
              : locale === "zh-CN"
                ? "搜索类型"
                : locale === "ko"
                  ? "검색 유형"
                  : locale === "hi"
                    ? "खोज प्रकार"
                    : locale === "pt-BR"
                      ? "Tipo de busca"
                      : locale === "de"
                        ? "Suchtyp"
                        : locale === "fr"
                          ? "Type de recherche"
                          : locale === "es"
                            ? "Tipo de búsqueda"
                            : "Search type"
          }
        >
          {MODES.map((mode, i) => (
            <motion.button
              key={mode.label}
              type="button"
              className={mode.className}
              aria-label={pickLabel(locale, mode.label, mode.labelJa, mode.labelZh, mode.labelKo, mode.labelHi, mode.labelPt, mode.labelDe, mode.labelFr, mode.labelEs)}
              aria-pressed={i === active}
              onClick={() => {
                setActive(i);
                setRemote(null);
                setHighlight(0);
                // On phones the bar is collapsed to its options; choosing one
                // opens it and focuses the field.
                if (window.matchMedia("(max-width: 640px)").matches) {
                  setSearchOpen(true);
                  requestAnimationFrame(() => inputRef.current?.focus());
                }
              }}
              initial={false}
              animate={{ color: i === active ? "#fff" : "#b5b5b5" }}
              transition={{ duration: 0.15 }}
            >
              <svg viewBox="0 0 16 16">{mode.icon}</svg>
            </motion.button>
          ))}
          {/* Single always-mounted disc gliding on explicit x. Pill geometry
              is fixed (3px side padding, 32px buttons, 2px gap → 34px pitch,
              disc sits 1px inside the button): no snapshot to go stale. */}
          <motion.span
            className={styles.circle}
            aria-hidden="true"
            initial={false}
            animate={{ x: 4 + active * 34 }}
            transition={{ type: "spring", stiffness: 400, damping: 40 }}
          />
        </div>
        <input
          ref={inputRef}
          className={styles.query}
          type="search"
          value={query}
          placeholder={pickLabel(
            locale,
            MODES[active].placeholder,
            MODES[active].placeholderJa,
            MODES[active].placeholderZh,
            MODES[active].placeholderKo,
            MODES[active].placeholderHi,
            MODES[active].placeholderPt,
            MODES[active].placeholderDe,
            MODES[active].placeholderFr,
            MODES[active].placeholderEs
          )}
          aria-label={
            locale === "ja"
              ? "検索"
              : locale === "zh-CN"
                ? "搜索"
                : locale === "ko"
                  ? "검색"
                  : locale === "hi"
                    ? "खोजें"
                    : locale === "pt-BR"
                      ? "Buscar"
                      : locale === "de"
                        ? "Suchen"
                        : locale === "fr"
                          ? "Rechercher"
                          : locale === "es"
                            ? "Buscar"
                            : "Search"
          }
          autoComplete="off"
          onChange={(e) => {
            setQuery(e.target.value);
            setHighlight(0);
            setOpen(true);
          }}
          onFocus={() => {
            setOpen(true);
            if (query.trim() === "") void ensureLatest();
          }}
          onBlur={(e) => {
            // Phone: collapse back to the options when focus leaves an empty
            // field (results and option taps keep focus inside the search).
            if (
              query.trim() !== "" ||
              searchRef.current?.contains(e.relatedTarget as Node)
            ) {
              return;
            }
            if (window.matchMedia("(max-width: 640px)").matches) {
              setSearchOpen(false);
              setOpen(false);
            }
          }}
          onKeyDown={onInputKeyDown}
        />
        <AnimatePresence>
          {open &&
            (trimmedQuery !== "" ||
              latestLoading ||
              latestRows !== null ||
              productRows !== null) && (
            <motion.div
              className={styles.results}
              role="listbox"
              aria-label={
                locale === "ja"
                  ? "検索結果"
                  : locale === "zh-CN"
                    ? "搜索结果"
                    : locale === "ko"
                      ? "검색 결과"
                      : locale === "hi"
                        ? "खोज परिणाम"
                        : locale === "pt-BR"
                          ? "Resultados da busca"
                          : locale === "de"
                            ? "Suchergebnisse"
                            : locale === "fr"
                              ? "Résultats de recherche"
                              : locale === "es"
                                ? "Resultados de búsqueda"
                                : "Search results"
              }
              aria-busy={searching || latestLoading}
              initial={{ opacity: 0, y: -4 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -4 }}
              transition={{ duration: 0.15 }}
            >
              {!newsMode ? (
                <div className={styles.noResults}>
                  {active === 1
                    ? locale === "ja"
                      ? "法務・ポリシー検索はまだ利用できません。"
                      : locale === "zh-CN"
                        ? "法律与政策搜索暂不可用。"
                        : locale === "ko"
                          ? "법률 및 정책 검색은 아직 사용할 수 없습니다."
                          : locale === "hi"
                            ? "कानूनी नियम और नीति खोज अभी उपलब्ध नहीं है।"
                            : locale === "pt-BR"
                              ? "A busca de leis e políticas ainda não está disponível."
                              : locale === "de"
                                ? "Die Suche nach Rechtlichem und Richtlinien ist noch nicht verfügbar."
                                : locale === "fr"
                                  ? "La recherche juridique et politique n’est pas encore disponible."
                                  : locale === "es"
                                    ? "La búsqueda de leyes y políticas aún no está disponible."
                                    : "Legal and policy search isn\u2019t available yet."
                    : locale === "ja"
                      ? "動画検索はまだ利用できません。"
                      : locale === "zh-CN"
                        ? "视频搜索暂不可用。"
                        : locale === "ko"
                          ? "동영상 검색은 아직 사용할 수 없습니다."
                          : locale === "hi"
                            ? "वीडियो खोज अभी उपलब्ध नहीं है।"
                            : locale === "pt-BR"
                              ? "A busca de vídeos ainda não está disponível."
                              : locale === "de"
                                ? "Die Videosuche ist noch nicht verfügbar."
                                : locale === "fr"
                                  ? "La recherche vidéo n’est pas encore disponible."
                                  : locale === "es"
                                    ? "La búsqueda de vídeos aún no está disponible."
                                    : "Video search isn\u2019t available yet."}
                </div>
              ) : trimmedQuery === "" ? (
                displayed.length === 0 ? <SkeletonRows count={4} /> : null
              ) : failed ? (
                <div className={styles.noResults}>
                  {locale === "ja"
                    ? "現在検索を利用できません。もう一度お試しください。"
                    : locale === "zh-CN"
                      ? "搜索当前不可用，请稍后重试。"
                      : locale === "ko"
                        ? "지금은 검색을 사용할 수 없습니다. 다시 시도해 주세요."
                        : locale === "hi"
                          ? "अभी खोज उपलब्ध नहीं है। फिर से कोशिश करें।"
                          : locale === "pt-BR"
                            ? "A busca está indisponível no momento. Tente novamente."
                            : locale === "de"
                              ? "Die Suche ist derzeit nicht verfügbar. Bitte versuche es erneut."
                              : locale === "fr"
                                ? "La recherche est momentanément indisponible. Veuillez réessayer."
                                : locale === "es"
                                  ? "La búsqueda no está disponible en este momento. Inténtalo de nuevo."
                                  : "Search is unavailable right now. Try again."}
                </div>
              ) : displayed.length === 0 ? (
                searching ? (
                  <SkeletonRows count={3} />
                ) : (
                  <div className={styles.noResults}>
                    {locale === "ja"
                      ? `「${query.trim()}」の結果はありません`
                      : locale === "zh-CN"
                        ? `没有找到“${query.trim()}”的结果`
                        : locale === "ko"
                          ? `“${query.trim()}”에 대한 검색 결과가 없습니다`
                          : locale === "hi"
                            ? `“${query.trim()}” के लिए कोई परिणाम नहीं मिला`
                            : locale === "pt-BR"
                              ? `Nenhum resultado para “${query.trim()}”`
                              : locale === "de"
                                ? `Keine Ergebnisse für „${query.trim()}“`
                                : locale === "fr"
                                  ? `Aucun résultat pour « ${query.trim()} »`
                                  : locale === "es"
                                    ? `No hay resultados para «${query.trim()}»`
                                    : `No results for \u201c${query.trim()}\u201d`}
                  </div>
                )
              ) : null}
              {newsMode &&
                displayed.length > 0 &&
                displayed.map((row, i) => (
                  <button
                    key={row.id}
                    type="button"
                    role="option"
                    aria-selected={i === highlight}
                    className={styles.resultItem}
                    data-active={i === highlight}
                    onMouseEnter={() => setHighlight(i)}
                    onMouseDown={(e) => e.preventDefault()}
                    onClick={() => choose(row)}
                  >
                    {row.cover ? (
                      <Image
                        src={row.cover}
                        alt=""
                        width={96}
                        height={96}
                        className={styles.resultThumb}
                      />
                    ) : (
                      <span
                        className={styles.resultThumbFallback}
                        aria-hidden="true"
                      />
                    )}
                    <span className={styles.resultText}>
                      <span className={styles.resultTitle}>{row.title}</span>
                      {row.excerpt && (
                        <span className={styles.resultExcerpt}>
                          {row.excerpt}
                        </span>
                      )}
                    </span>
                    <span className={styles.resultMeta}>{row.meta}</span>
                  </button>
                ))}
              {productRows !== null && (
                  <div className={styles.railSection}>
                    <div className={styles.railTitle}>
                      {locale === "ja"
                        ? "製品"
                        : locale === "zh-CN"
                          ? "产品"
                          : locale === "ko"
                            ? "제품"
                            : locale === "hi"
                              ? "उत्पाद"
                              : locale === "pt-BR"
                                ? "Produtos"
                                : locale === "de"
                                  ? "Produkte"
                                  : locale === "fr"
                                    ? "Produits"
                                    : locale === "es"
                                      ? "Productos"
                                      : "Products"}
                    </div>
                    {productRows.length === 0 ? (
                      <div className={styles.rail} aria-hidden="true" {...railDrag}>
                        {Array.from({ length: 4 }).map((_, i) => (
                          <div key={i} className={styles.railSkeletonCard}>
                            <Skeleton className={styles.skRailCover} />
                            <Skeleton className={styles.skRailTitle} />
                          </div>
                        ))}
                      </div>
                    ) : (
                      <div className={styles.rail} {...railDrag}>
                        {productRows.map((row) => (
                          <button
                            key={row.id}
                            type="button"
                            className={styles.railCard}
                            onMouseEnter={() => setHighlight(-1)}
                            onMouseDown={(e) => e.preventDefault()}
                            onClick={() => choose(row)}
                          >
                            {row.cover ? (
                              <Image
                                src={row.cover}
                                alt=""
                                width={400}
                                height={224}
                                draggable={false}
                                className={styles.railCover}
                              />
                            ) : (
                              <span
                                className={styles.railCoverFallback}
                                aria-hidden="true"
                              />
                            )}
                            <span className={styles.railCardTitle}>
                              {row.title}
                            </span>
                          </button>
                        ))}
                      </div>
                    )}
                  </div>
                )}
            </motion.div>
          )}
        </AnimatePresence>
        <div className={`${styles.kbd} ${styles.k1}`}>&#8984;</div>
        <div className={`${styles.kbd} ${styles.k2}`}>K</div>
        {/* eslint-disable-next-line @next/next/no-img-element -- random redirect */}
        <img
          src="/api/avatar"
          alt={
            locale === "ja"
              ? "プロフィール"
              : locale === "zh-CN"
                ? "个人资料"
                : locale === "ko"
                  ? "프로필"
                  : locale === "hi"
                    ? "प्रोफ़ाइल"
                    : locale === "pt-BR"
                      ? "Perfil"
                      : locale === "de"
                        ? "Profil"
                        : locale === "fr"
                          ? "Profil"
                          : locale === "es"
                            ? "Perfil"
                            : "Profile"
          }
          className={styles.toggle}
        />
      </div>

      <a className={styles.try} href="#" onClick={() => setMenuOpen(false)}>
        {locale === "ja" ? (
          <span>
            <b>Cortex</b>を試す
          </span>
        ) : locale === "zh-CN" ? (
          <span>
            体验<b>Cortex</b>
          </span>
        ) : locale === "ko" ? (
          <span>
            <b>Cortex</b> 체험하기
          </span>
        ) : locale === "hi" ? (
          <span>
            <b>Cortex</b> आज़माएँ
          </span>
        ) : locale === "pt-BR" ? (
          <span>
            Experimente o <b>Cortex</b>
          </span>
        ) : locale === "de" ? (
          <span>
            <b>Cortex</b> ausprobieren
          </span>
        ) : locale === "fr" ? (
          <span>
            Essayer <b>Cortex</b>
          </span>
        ) : locale === "es" ? (
          <span>
            Probar <b>Cortex</b>
          </span>
        ) : (
          <>
            Explore<b>Cortex</b>
          </>
        )}
      </a>
      <motion.button
        ref={burgerRef}
        type="button"
        className={styles.burger}
        aria-label={
          locale === "ja"
            ? menuOpen
              ? "メニューを閉じる"
              : "メニューを開く"
            : locale === "zh-CN"
              ? menuOpen
                ? "关闭菜单"
                : "打开菜单"
              : locale === "ko"
                ? menuOpen
                  ? "메뉴 닫기"
                  : "메뉴 열기"
                : locale === "hi"
                  ? menuOpen
                    ? "मेन्यू बंद करें"
                    : "मेन्यू खोलें"
                  : locale === "pt-BR"
                    ? menuOpen
                      ? "Fechar menu"
                      : "Abrir menu"
                    : locale === "de"
                      ? menuOpen
                        ? "Menü schließen"
                        : "Menü öffnen"
                      : locale === "fr"
                        ? menuOpen
                          ? "Fermer le menu"
                          : "Ouvrir le menu"
                        : locale === "es"
                          ? menuOpen
                            ? "Cerrar menú"
                            : "Abrir menú"
                          : menuOpen
                            ? "Close menu"
                            : "Open menu"
        }
        aria-expanded={menuOpen}
        aria-controls="site-menu"
        aria-haspopup="true"
        onClick={menuOpen ? closeMenu : openMenu}
      >
        {[0, 1, 2].map((i) => (
          <motion.span
            key={i}
            aria-hidden="true"
            initial={false}
            animate={
              menuOpen
                ? {
                    y: 0,
                    rotate: i === 0 ? 45 : i === 2 ? -45 : 0,
                    opacity: i === 1 ? 0 : 1,
                  }
                : { y: (i - 1) * 6, rotate: 0, opacity: 1 }
            }
            transition={{ duration: 0.3 }}
          />
        ))}
      </motion.button>
      <AnimatePresence>
        {menuOpen && (
          <motion.nav
            id="site-menu"
            ref={menuRef}
            className={styles.menuDropdown}
            aria-label={
              locale === "ja"
                ? "サイトメニュー"
                : locale === "zh-CN"
                  ? "网站菜单"
                  : locale === "ko"
                    ? "사이트 메뉴"
                    : locale === "hi"
                      ? "साइट मेन्यू"
                      : locale === "pt-BR"
                        ? "Menu do site"
                        : locale === "de"
                          ? "Website-Menü"
                          : locale === "fr"
                            ? "Menu du site"
                            : locale === "es"
                              ? "Menú del sitio"
                              : "Site menu"
            }
            variants={reduceMotion ? undefined : MENU_PANEL_VARIANTS}
            initial={reduceMotion ? false : "hidden"}
            animate={reduceMotion ? undefined : "visible"}
            exit={reduceMotion ? undefined : "exit"}
            transition={{ duration: 0.2, ease: "easeOut" }}
          >
            <div className={styles.menuColumns}>
              {menu.map((group) => (
                <div key={group.label} className={styles.menuCol}>
                  <h3 className={styles.menuColTitle}>
                    {pickLabel(locale, group.label, group.labelJa, group.labelZh, group.labelKo, group.labelHi, group.labelPt, group.labelDe, group.labelFr, group.labelEs)}
                  </h3>
                  <ul className={styles.menuColList}>
                    {group.links.map((link) => (
                      <li key={link.label}>
                        <MotionLink
                          className={styles.menuLink}
                          href={localizePath(locale, link.href)}
                          onClick={() => setMenuOpen(false)}
                          variants={reduceMotion ? undefined : MENU_LINK_VARIANTS}
                          initial={reduceMotion ? false : "rest"}
                          animate={reduceMotion ? undefined : "rest"}
                          whileHover={reduceMotion ? undefined : "hover"}
                          whileFocus={reduceMotion ? undefined : "hover"}
                          transition={{ duration: 0.15 }}
                        >
                          <span className={styles.menuLinkRow}>
                            {link.icon && (
                             <span
                                className={styles.menuIcon}
                                style={{ background: link.icon.color }}
                                aria-hidden="true"
                              >
                                {link.icon.letter}
                              </span>
                            )}
                            {pickLabel(
                              locale,
                              link.label,
                              link.labelJa,
                              link.labelZh,
                              link.labelKo,
                              link.labelHi,
                              link.labelPt,
                              link.labelDe,
                              link.labelFr,
                              link.labelEs
                            )}
                          </span>
                        </MotionLink>
                      </li>
                    ))}
                  </ul>
                  {group.label === "Company" && (
                    <div className={styles.menuSocials}>
                      <motion.a
                        className={styles.menuSocial}
                        href="#"
                        aria-label={
                          locale === "ja"
                            ? "NexxuppのInstagram"
                            : locale === "zh-CN"
                              ? "Nexxupp 的 Instagram"
                              : locale === "ko"
                                ? "Nexxupp의 Instagram"
                                : locale === "hi"
                                  ? "Nexxupp का Instagram"
                                  : locale === "pt-BR"
                                    ? "Nexxupp no Instagram"
                                    : locale === "de"
                                      ? "Nexxupp auf Instagram"
                                      : locale === "fr"
                                        ? "Nexxupp sur Instagram"
                                        : locale === "es"
                                          ? "Nexxupp en Instagram"
                                          : "Nexxupp on Instagram"
                        }
                        whileHover={reduceMotion ? undefined : { color: "#fff" }}
                        transition={{ duration: 0.15 }}
                      >
                        <svg
                          width="18"
                          height="18"
                          viewBox="0 0 24 24"
                          fill="none"
                          stroke="currentColor"
                          strokeWidth="2"
                          aria-hidden="true"
                        >
                          <rect x="3" y="3" width="18" height="18" rx="5" />
                          <circle cx="12" cy="12" r="4" />
                          <circle cx="17.5" cy="6.5" r="1" />
                        </svg>
                      </motion.a>
                      <motion.a
                        className={styles.menuSocial}
                        href="#"
                        aria-label={
                          locale === "ja"
                            ? "NexxuppのX"
                            : locale === "zh-CN"
                              ? "Nexxupp 的 X"
                              : locale === "ko"
                                ? "Nexxupp의 X"
                                : locale === "hi"
                                  ? "Nexxupp का X"
                                  : locale === "pt-BR"
                                    ? "Nexxupp no X"
                                    : locale === "de"
                                      ? "Nexxupp auf X"
                                      : locale === "fr"
                                        ? "Nexxupp sur X"
                                        : locale === "es"
                                          ? "Nexxupp en X"
                                          : "Nexxupp on X"
                        }
                        whileHover={reduceMotion ? undefined : { color: "#fff" }}
                        transition={{ duration: 0.15 }}
                      >
                        <svg
                          width="18"
                          height="18"
                          viewBox="0 0 24 24"
                          fill="currentColor"
                          aria-hidden="true"
                        >
                          <path d="M18.9 2H22l-6.8 7.8L23 22h-6.3l-4.9-6.4L6.2 22H3l7.3-8.3L1.5 2h6.4l4.4 5.9L18.9 2Zm-1.1 18h1.7L7.3 3.8H5.5L17.8 20Z" />
                        </svg>
                      </motion.a>
                    </div>
                  )}
                </div>
              ))}
            </div>

            <div className={styles.menuFoot}>
              <div className={styles.menuLang}>
                <LanguageSelector
                  portal
                  onSelect={() => setMenuOpen(false)}
                />
              </div>
              <nav
                className={styles.menuFootNav}
                aria-label={
                  locale === "ja"
                    ? "法的情報"
                    : locale === "zh-CN"
                      ? "法律信息"
                      : locale === "ko"
                        ? "법률 정보"
                        : locale === "hi"
                          ? "कानूनी जानकारी"
                          : locale === "pt-BR"
                            ? "Informações jurídicas"
                            : locale === "de"
                              ? "Rechtliches"
                              : locale === "fr"
                                ? "Mentions légales"
                                : locale === "es"
                                  ? "Aviso legal"
                                  : "Legal"
                }
              >
                {LEGAL_LINKS.map((link) => (
                  <motion.a
                    key={link.label}
                    className={styles.menuFootLink}
                    href={link.href}
                    whileHover={reduceMotion ? undefined : { color: "#fff" }}
                    transition={{ duration: 0.15 }}
                  >
                    {pickLabel(locale, link.label, link.labelJa, link.labelZh, link.labelKo, link.labelHi, link.labelPt, link.labelDe, link.labelFr, link.labelEs)}
                  </motion.a>
                ))}
              </nav>
              <span className={styles.menuCopyright}>
                &copy; {new Date().getFullYear()} Nexxupp
              </span>
            </div>
          </motion.nav>
        )}
      </AnimatePresence>
      </header>

      <div className={styles.spacer} aria-hidden="true" />
    </>
  );
}
