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

const TABS = [
  { label: "Home", href: "/", className: styles.t1 },
  { label: "Products", href: "/products", className: styles.t2 },
  { label: "News", href: "/news", className: styles.t3 },
] as const;

const MODES = [
  {
    label: "Search",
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

function toNewsRow(post: NewsPostSummary): PreviewRow {
  return {
    id: post.id,
    title: post.title,
    excerpt: post.excerpt,
    cover: post.cover_image,
    meta: `${post.tag?.name ?? "untagged"} · ${post.read_time_minutes} min`,
  };
}

function Shimmer({ className }: { className?: string }) {
  const reduce = useReducedMotion();
  return (
    <motion.span
      className={`${styles.sk} ${className ?? ""}`}
      aria-hidden="true"
      initial={false}
      animate={reduce ? undefined : { backgroundPositionX: ["200%", "-200%"] }}
      transition={{ duration: 1.4, ease: "linear", repeat: Infinity }}
    />
  );
}

function SkeletonRows({ count = 3 }: { count?: number }) {
  return (
    <>
      {Array.from({ length: count }).map((_, i) => (
        <div key={i} className={styles.skRow} aria-hidden="true">
          <Shimmer className={styles.skThumb} />
          <div className={styles.skBody}>
            <Shimmer className={styles.skTitle} />
            <Shimmer className={styles.skLine} />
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
  const inputRef = useRef<HTMLInputElement>(null);
  const searchRef = useRef<HTMLDivElement>(null);
  const tabRefs = useRef<(HTMLAnchorElement | null)[]>([]);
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
      <Link className={styles.logo} href="/" aria-label="Nexxupp home">
        <Image
          src="/nexxupp-logo.png"
          alt="Nexxupp logo"
          width={364}
          height={87}
          priority
        />
      </Link>

      {TABS.map((tab, i) => (
        <Link
          key={tab.label}
          ref={(el) => {
            tabRefs.current[i] = el;
          }}
          href={tab.href}
          className={`${styles.tab} ${tab.className} ${isActive(tab.href) ? styles.active : ""}`}
          aria-current={isActive(tab.href) ? "page" : undefined}
        >
          {tab.label}
        </Link>
      ))}
      {bar !== null && (
        <motion.span
          className={styles.underlineBar}
          aria-hidden="true"
          initial={false}
          animate={{ x: bar.x, width: bar.width }}
          transition={{ type: "spring", stiffness: 400, damping: 40 }}
        />
      )}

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
          placeholder="Search or create anything!"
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
                latestLoading ? (
                  <SkeletonRows count={4} />
                ) : displayed.length === 0 ? (
                  <div className={styles.noResults}>No news yet.</div>
                ) : null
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
                      <div className={styles.rail} aria-hidden="true">
                        {Array.from({ length: 4 }).map((_, i) => (
                          <div key={i} className={styles.railSkeletonCard}>
                            <Shimmer className={styles.skRailCover} />
                            <Shimmer className={styles.skRailTitle} />
                          </div>
                        ))}
                      </div>
                    ) : (
                      <div className={styles.rail}>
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

      <a className={styles.try} href="#">
        Explore <b>Cortex</b>
      </a>
          {sessionLogin ? (
            <Link
              className={styles.profileLink}
              href={myId ? `/user/${myId}` : "/profile"}
              aria-label="Your profile"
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
            <Link className={styles.login} href="/login">
              Log in
            </Link>
          )}
      <div className={styles.burger}>
        <i />
        <i />
        <i />
      </div>
      </header>
      <div className={styles.spacer} aria-hidden="true" />
    </>
  );
}
