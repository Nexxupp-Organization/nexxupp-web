"use client";

import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import Image from "next/image";
import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import { getNewsPosts, getNewsPostsByTag, searchNewsPosts } from "@/features/news/api";
import type { NewsPostSummary } from "@/features/news/types";
import { getMyProfile } from "@/features/auth/api";
import { readSession } from "@/features/auth/session";
import styles from "./Navbar.module.css";

const MotionLink = motion.create(Link);

interface TabDef {
  label: string;
  href: string;
  /** Opens a dropdown instead of navigating. */
  menu?: boolean;
}

const TABS: TabDef[] = [
  { label: "Home", href: "/" },
  { label: "News", href: "/news" },
  { label: "Products", href: "/cortex", menu: true },
];

interface ProductDef {
  label: string;
  description: string;
  href: string;
  /** Preview artwork; products without art fall back to an empty panel. */
  image?: string;
}

const PRODUCTS: ProductDef[] = [
  {
    label: "Cortex",
    description: "The AI layer for your entire workspace",
    href: "/cortex",
    image:
      "https://res.cloudinary.com/du4spgezw/image/upload/v1794828808/Braided_Steel_Brain_Sculpture_hgfhhg.png",
  },
  {
    label: "Luna",
    description: "Coming soon",
    href: "/luna",
  },
];

const MODES = [
  {
    label: "Search",
    placeholder: "Search news, research, and stories",
    className: `${styles.modeBtn} ${styles.icSearch}`,
    icon: (
      <>
        <circle cx="7" cy="7" r="5.2" />
        <path d="M11 11l3.5 3.5" />
      </>
    ),
  },
  {
    label: "Search by image",
    placeholder: "Upload or describe an image to search",
    className: `${styles.modeBtn} ${styles.icImage}`,
    icon: (
      <>
        <rect x="1.5" y="2.5" width="13" height="11" rx="2" />
        <circle cx="5.5" cy="6.5" r="1.2" />
        <path d="M2 12.5l4-4 3 3 2-2 3.5 3" />
      </>
    ),
  },
  {
    label: "Search videos",
    placeholder: "Search videos, explainers, and clips",
    className: `${styles.modeBtn} ${styles.icVideo}`,
    icon: <path d="M3.5 2.5v11l9.5-5.5z" />,
  },
];

interface PreviewRow {
  id: string;
  title: string;
  excerpt: string | null;
  cover: string | null;
  meta: string;
}

interface MenuLink {
  label: string;
  href: string;
  icon?: { letter: string; color: string };
}

interface MenuGroup {
  label: string;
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
  { label: "Privacy Policy", href: "#" },
  { label: "Terms of Use", href: "#" },
  { label: "Other Policies", href: "#" },
] as const;

function buildMenu(login: string | null, userId: string | null): MenuGroup[] {
  return [
    {
      label: "Product",
      links: [
        {
          label: "Overview",
          href: "/",
          icon: { letter: "H", color: "#7b3fe4" },
        },
        {
          label: "News",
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
      links: [
        { label: "All news", href: "/news" },
        { label: "Business", href: "#" },
        { label: "Developer", href: "#" },
        { label: "Help docs", href: "#" },
      ],
    },
    {
      label: "Account",
      links: login
        ? [
            {
              label: "Your profile",
              href: userId ? `/user/${userId}` : "/profile",
            },
          ]
        : [
            { label: "Log in", href: "/login" },
            { label: "Create account", href: "/register" },
          ],
    },
    {
      label: "Company",
      links: [
        { label: "About", href: "#" },
        { label: "Support", href: "#" },
        { label: "Advertise with us", href: "#" },
        { label: "Wall of love", href: "#" },
      ],
    },
  ];
}

function toNewsRow(post: NewsPostSummary): PreviewRow {
  return {
    id: post.id,
    title: post.title,
    excerpt: post.excerpt,
    cover: post.cover_image,
    meta: `${post.tag?.name ?? "untagged"} · ${post.read_time_minutes} min`,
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
  const pathname = usePathname();
  const router = useRouter();
  const [active, setActive] = useState(0);
  const [query, setQuery] = useState("");
  const [open, setOpen] = useState(false);
  const [highlight, setHighlight] = useState(0);
  const [remote, setRemote] = useState<{
    q: string;
    rows: PreviewRow[] | null;
  } | null>(null);
  const [latest, setLatest] = useState<PreviewRow[] | null>(null);
  const [products, setProducts] = useState<PreviewRow[] | null>(null);
  const [latestLoading, setLatestLoading] = useState(false);
  // Account slot: the backend exposes no session endpoint, so this mirrors
  // the localStorage hint written on completed login (lazy init covers
  // hard loads; events cover login + cross-tab changes without remount).
  const [sessionLogin, setSessionLogin] = useState<string | null>(() =>
    typeof window === "undefined" ? null : (readSession()?.login ?? null)
  );
  // Real profile (avatar_url) fetched once per login hint — falls back to
  // the initial letter when unset or unreachable.
  const [avatarUrl, setAvatarUrl] = useState<string | null>(null);
  const [myId, setMyId] = useState<string | null>(null);
  // Dropdown site menu opened from the burger.
  const [menuOpen, setMenuOpen] = useState(false);
  // Products tab dropdown.
  const [productsOpen, setProductsOpen] = useState(false);
  // Which product's artwork is previewed on the right of the dropdown.
  const [activeProduct, setActiveProduct] = useState(0);
  const reduceMotion = useReducedMotion();
  const railDrag = useDragScroll();
  const menu = buildMenu(sessionLogin, myId);
  const activeProductDef = PRODUCTS[activeProduct];
  const inputRef = useRef<HTMLInputElement>(null);
  const searchRef = useRef<HTMLDivElement>(null);
  const productsMenuRef = useRef<HTMLDivElement>(null);
  const productsCloseTimer = useRef<number | null>(null);
  const tabRefs = useRef<(HTMLElement | null)[]>([]);
  const burgerRef = useRef<HTMLButtonElement>(null);
  const menuRef = useRef<HTMLElement>(null);
  // Tab underline geometry, measured from the active tab. The underline is
  // mounted once and moved with an explicit spring so it can never animate
  // in from a stale snapshot origin.
  const [bar, setBar] = useState<{ x: number; width: number } | null>(null);
  // A tab stays active inside its section (e.g. News on /news/[id]).
  // Home only matches exactly — every path starts with "/".
  function isActive(href: string): boolean {
    if (pathname === href) return true;
    return href !== "/" && pathname.startsWith(`${href}/`);
  }
  const activeTab = TABS.findIndex((t) => isActive(t.href));

  useLayoutEffect(() => {
    function measure() {
      const el = activeTab >= 0 ? tabRefs.current[activeTab] : null;
      if (el) setBar({ x: el.offsetLeft, width: el.offsetWidth });
      else setBar(null);
    }
    measure();
    window.addEventListener("resize", measure);
    document.fonts?.ready.then(measure).catch(() => {});
    return () => window.removeEventListener("resize", measure);
  }, [pathname, activeTab]);

  useEffect(() => {
    let cancelled = false;
    function sync() {
      const hint = readSession()?.login ?? null;
      setSessionLogin(hint);
      if (!hint) {
        setAvatarUrl(null);
        setMyId(null);
        return;
      }
      getMyProfile()
        .then((me) => {
          if (cancelled) return;
          setAvatarUrl(me.avatar_url);
          setMyId(me.id);
        })
        .catch(() => {
          if (cancelled) return;
          setAvatarUrl(null);
          setMyId(null);
        });
    }
    sync();
    window.addEventListener("nexxupp:session", sync);
    window.addEventListener("storage", sync);
    return () => {
      cancelled = true;
      window.removeEventListener("nexxupp:session", sync);
      window.removeEventListener("storage", sync);
    };
  }, []);

  // Live backend search (debounced, Search mode only).
  useEffect(() => {
    const q = query.trim();
    if (!q || active !== 0) return;
    let cancelled = false;
    const t = setTimeout(async () => {
      try {
        const res = await searchNewsPosts({ q, per_page: 6 });
        if (cancelled) return;
        setRemote({
          q,
          rows: res.posts.map(toNewsRow),
        });
        setHighlight(0);
      } catch {
        if (!cancelled) setRemote({ q, rows: null });
      }
    }, 250);
    return () => {
      cancelled = true;
      clearTimeout(t);
    };
  }, [query, active]);

  const trimmedQuery = query.trim();
  // Only the magnifier mode searches news; the other modes have no backend.
  const newsMode = active === 0;
  const searching =
    newsMode && trimmedQuery !== "" && (!remote || remote.q !== trimmedQuery);
  const failed =
    newsMode &&
    trimmedQuery !== "" &&
    remote !== null &&
    remote.q === trimmedQuery &&
    remote.rows === null;
  const displayed: PreviewRow[] =
    !newsMode
      ? []
      : trimmedQuery === ""
        ? (latest ?? [])
        : (remote?.rows ?? []);

  async function ensureLatest() {
    if (latest !== null || latestLoading) return;
    setLatestLoading(true);
    try {
      const res = await getNewsPosts({ per_page: 4 });
      setLatest(res.posts.map(toNewsRow));
      setHighlight(0);
    } catch {
      // Leave the dropdown closed; errors surface once the user types.
    }
    try {
      const pres = await getNewsPostsByTag("products", { per_page: 8 });
      setProducts(pres.posts.map(toNewsRow));
    } catch {
      // Missing tag etc. — rail shows its empty state.
      setProducts([]);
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
        inputRef.current?.focus();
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
    router.push(`/news/${row.id}`);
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
      inputRef.current?.blur();
    }
  }
  // Auth pages render their own full-screen layout — no navbar there.
  if (pathname === "/login" || pathname === "/register") return null;

  return (
    <>
      <header className={styles.nav}>
      <Link
        className={styles.logo}
        href="/"
        aria-label="Nexxupp home"
        onClick={() => setMenuOpen(false)}
      >
        <Image
          src="/nexxupp-logo.png"
          alt="Nexxupp logo"
          width={364}
          height={87}
          priority
        />
      </Link>

      <div className={styles.tabs}>
        {TABS.map((tab, i) => {
          if (tab.menu) {
            return (
              <div
                key={tab.label}
                className={styles.menuWrap}
                ref={(el) => {
                  productsMenuRef.current = el;
                  if (el) tabRefs.current[i] = el;
                }}
                onMouseEnter={openProducts}
                onMouseLeave={closeProductsSoon}
              >
                <button
                  type="button"
                  className={`${styles.tab} ${styles.tabButton} ${
                    isActive(tab.href) ? styles.active : ""
                  }`}
                  aria-haspopup="menu"
                  aria-expanded={productsOpen}
                  onClick={openProducts}
                >
                  {tab.label}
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
                      <div className={styles.menuHead}>
                        <span className={styles.menuEyebrow}>Products</span>
                      </div>
                      <div className={styles.menuInner}>
                        <div className={styles.menuLeft}>
                          {PRODUCTS.map((product, i) => (
                            <Link
                              key={product.label}
                              href={product.href}
                              role="menuitem"
                              className={styles.menuItem}
                              onClick={() => setProductsOpen(false)}
                              onPointerEnter={() => setActiveProduct(i)}
                              onFocus={() => setActiveProduct(i)}
                            >
                              {activeProduct === i && (
                                <motion.span
                                  className={styles.menuItemBg}
                                  aria-hidden="true"
                                  layoutId="product-menu-active"
                                  transition={
                                    reduceMotion
                                      ? { duration: 0 }
                                      : {
                                          type: "spring",
                                          stiffness: 500,
                                          damping: 45,
                                        }
                                  }
                                />
                              )}
                              <span className={styles.menuItemContent}>
                                <span className={styles.menuText}>
                                  <span className={styles.menuTitle}>
                                    {product.label}
                                  </span>
                                  <span className={styles.menuDesc}>
                                    {product.description}
                                  </span>
                                </span>
                                <motion.svg
                                  className={styles.menuArrow}
                                  viewBox="0 0 16 16"
                                  fill="none"
                                  aria-hidden="true"
                                  initial={false}
                                  animate={{
                                    opacity: activeProduct === i ? 1 : 0,
                                    x: reduceMotion
                                      ? 0
                                      : activeProduct === i
                                        ? 0
                                        : -3,
                                  }}
                                  transition={{ duration: 0.15 }}
                                >
                                  <path
                                    d="M5 11 11 5M6 5h5v5"
                                    stroke="currentColor"
                                    strokeWidth="1.5"
                                    strokeLinecap="round"
                                    strokeLinejoin="round"
                                  />
                                </motion.svg>
                              </span>
                            </Link>
                          ))}
                        </div>

                        <div className={styles.menuPreview} aria-hidden="true">
                          <AnimatePresence initial={false}>
                            {activeProductDef.image ? (
                              <motion.div
                                key={activeProductDef.label}
                                className={styles.menuPreviewMedia}
                                initial={
                                  reduceMotion
                                    ? { opacity: 0 }
                                    : { opacity: 0, scale: 1.04 }
                                }
                                animate={
                                  reduceMotion
                                    ? { opacity: 1 }
                                    : { opacity: 1, scale: 1 }
                                }
                                exit={{ opacity: 0 }}
                                transition={{ duration: 0.25 }}
                              >
                                <Image
                                  className={styles.menuPreviewImage}
                                  src={activeProductDef.image}
                                  alt=""
                                  fill
                                  sizes="200px"
                                />
                              </motion.div>
                            ) : (
                              <motion.div
                                key={activeProductDef.label}
                                className={styles.menuPreviewEmpty}
                                initial={{ opacity: 0 }}
                                animate={{ opacity: 1 }}
                                exit={{ opacity: 0 }}
                                transition={{ duration: 0.2 }}
                              >
                                <span className={styles.menuPreviewEmptyText}>
                                  Coming soon
                                </span>
                              </motion.div>
                            )}
                          </AnimatePresence>
                          <span
                            className={styles.menuPreviewShade}
                            aria-hidden="true"
                          />
                          <div className={styles.menuPreviewFoot}>
                            <span className={styles.menuPreviewLabel}>
                              {activeProductDef.label}
                            </span>
                            <span className={styles.menuPreviewArrow}>
                              <svg
                                width="12"
                                height="12"
                                viewBox="0 0 16 16"
                                fill="none"
                                aria-hidden="true"
                              >
                                <path
                                  d="M5 11 11 5M6 5h5v5"
                                  stroke="currentColor"
                                  strokeWidth="1.6"
                                  strokeLinecap="round"
                                  strokeLinejoin="round"
                                />
                              </svg>
                            </span>
                          </div>
                        </div>
                      </div>
                    </motion.div>
                  )}
                </AnimatePresence>
              </div>
            );
          }
          return (
            <Link
              key={tab.label}
              ref={(el) => {
                tabRefs.current[i] = el;
              }}
              href={tab.href}
              className={`${styles.tab} ${isActive(tab.href) ? styles.active : ""}`}
              aria-current={isActive(tab.href) ? "page" : undefined}
              onClick={() => {
                setMenuOpen(false);
                setProductsOpen(false);
              }}
            >
              {tab.label}
            </Link>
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

      <div className={styles.search} ref={searchRef}>
        <div className={styles.pill} role="group" aria-label="Search type">
          {MODES.map((mode, i) => (
            <motion.button
              key={mode.label}
              type="button"
              className={mode.className}
              aria-label={mode.label}
              aria-pressed={i === active}
              onClick={() => {
                setActive(i);
                setRemote(null);
                setHighlight(0);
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
          placeholder={MODES[active].placeholder}
          aria-label="Search"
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
          onKeyDown={onInputKeyDown}
        />
        <AnimatePresence>
          {open &&
            (trimmedQuery !== "" ||
              latestLoading ||
              latest !== null ||
              products !== null) && (
            <motion.div
              className={styles.results}
              role="listbox"
              aria-label="Search results"
              aria-busy={searching || latestLoading}
              initial={{ opacity: 0, y: -4 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -4 }}
              transition={{ duration: 0.15 }}
            >
              {!newsMode ? (
                <div className={styles.noResults}>
                  {active === 1
                    ? "Image search isn\u2019t available yet."
                    : "Video search isn\u2019t available yet."}
                </div>
              ) : trimmedQuery === "" ? (
                displayed.length === 0 ? <SkeletonRows count={4} /> : null
              ) : failed ? (
                <div className={styles.noResults}>
                  Search is unavailable right now. Try again.
                </div>
              ) : displayed.length === 0 ? (
                searching ? (
                  <SkeletonRows count={3} />
                ) : (
                  <div className={styles.noResults}>
                    No results for &ldquo;{query.trim()}&rdquo;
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
              {products !== null && (
                  <div className={styles.railSection}>
                    <div className={styles.railTitle}>Products</div>
                    {products.length === 0 ? (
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
                        {products.map((row) => (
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
        <div className={styles.toggle} />
      </div>

      <a className={styles.try} href="#" onClick={() => setMenuOpen(false)}>
        Explore <b>Cortex</b>
      </a>
          {sessionLogin ? (
            <Link
              className={styles.profileLink}
              href={myId ? `/user/${myId}` : "/profile"}
              aria-label="Your profile"
              onClick={() => setMenuOpen(false)}
            >
              {avatarUrl ? (
                <Image
                  className={styles.avatarImg}
                  src={avatarUrl}
                  alt={`Profile picture of ${sessionLogin}`}
                  title={`Signed in as ${sessionLogin}`}
                  width={32}
                  height={32}
                />
              ) : (
                <span
                  className={styles.avatar}
                  role="img"
                  aria-label={`Signed in as ${sessionLogin}`}
                  title={`Signed in as ${sessionLogin}`}
                >
                  {sessionLogin.trim().charAt(0).toUpperCase()}
                </span>
              )}
            </Link>
          ) : (
            <Link
              className={styles.login}
              href="/login"
              onClick={() => setMenuOpen(false)}
            >
              Log in
            </Link>
          )}
      <motion.button
        ref={burgerRef}
        type="button"
        className={styles.burger}
        aria-label={menuOpen ? "Close menu" : "Open menu"}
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
            aria-label="Site menu"
            variants={reduceMotion ? undefined : MENU_PANEL_VARIANTS}
            initial={reduceMotion ? false : "hidden"}
            animate={reduceMotion ? undefined : "visible"}
            exit={reduceMotion ? undefined : "exit"}
            transition={{ duration: 0.2, ease: "easeOut" }}
          >
            <div className={styles.menuColumns}>
              {menu.map((group) => (
                <div key={group.label} className={styles.menuCol}>
                  <h3 className={styles.menuColTitle}>{group.label}</h3>
                  <ul className={styles.menuColList}>
                    {group.links.map((link) => (
                      <li key={link.label}>
                        <MotionLink
                          className={styles.menuLink}
                          href={link.href}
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
                            {link.label}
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
                        aria-label="Nexxupp on Instagram"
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
                        aria-label="Nexxupp on X"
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
              <nav className={styles.menuFootNav} aria-label="Legal">
                {LEGAL_LINKS.map((link) => (
                  <motion.a
                    key={link.label}
                    className={styles.menuFootLink}
                    href={link.href}
                    whileHover={reduceMotion ? undefined : { color: "#fff" }}
                    transition={{ duration: 0.15 }}
                  >
                    {link.label}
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
