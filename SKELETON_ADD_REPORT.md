# Skeleton Component Integration Report

**Project:** `apps/web/web` (Leptos CSR via Trunk) — UI components live in `crates/app/src`
**Source of truth:** https://rust-ui.com/docs/components/skeleton
**Status:** Report only — no code changes made yet.

---

## 1. Requested steps

| Step | Command | Status |
|------|---------|--------|
| Install CLI | `cargo install ui-cli --force` | ⏳ Still compiling (large dep tree: usvg/tiny-skia/etc.) |
| Add demo | `ui add demo_skeleton` | ⏳ Pending CLI install |
| Add component | `ui add skeleton` | ⏳ Pending CLI install |

> **Note:** run `ui add skeleton` (and `demo_skeleton`) from inside `crates/app`, not `apps/web/web` — that is where the Leptos components, `Cargo.toml`, and styling actually live. `apps/web/web/src/main.rs` only mounts `<App/>` from `nexxupp-app`.

The rust-ui `Skeleton` component:
- Import: `use crate::components::ui::skeleton::Skeleton;`
- Usage: `<Skeleton class="w-[100px] h-[20px]" />`
- Example patterns provided by the docs: skeleton image, avatar, text, form, table, RTL.

---

## 2. Current state — hand-rolled skeletons already exist

The app already implements skeletons with raw placeholder `<div>`s using
`animate-pulse`, `bg-line/xx`, `rounded-lg h-x w-y`, and a custom CSS shimmer
(`.home-news-skel`) in `home_news.rs`. These are the exact spots that should be
**replaced** (or upgraded) to the rust-ui `Skeleton` component for consistent
visuals, ARIA, and reduced-motion handling.

---

## 3. Where to add/replace the `Skeleton` component

### 3.1 High priority — main data-loading regions

| # | File | Component / location | Line(s) | What it is |
|---|------|----------------------|---------|------------|
| 1 | `crates/app/src/pages/news.rs` | `NewsSkeletonFeed()` | 321–337 | 6-card news feed grid skeleton |
| 2 | `crates/app/src/pages/news.rs` | `NewsPostPage` loading branch | 687–706 | News article header + body skeleton |
| 3 | `crates/app/src/pages/news.rs` | tags-nav loading branch | 491–503 | Tag pills loading placeholders |
| 4 | `crates/app/src/pages/products.rs` | loading branch | 114–129 | 2 product-card skeletons (uses `animate-pulse`) |
| 5 | `crates/app/src/pages/product_detail.rs` | loading branch | 376–384 | Hero image + text skeleton (`animate-pulse`) |
| 6 | `crates/app/src/pages/account.rs` | `AccountLoadingSkeleton()` | 363–388 | Full account panel skeleton |
| 7 | `crates/app/src/pages/enable.rs` | `EnableLoadingSkeleton()` | 245–277 | Product enable/disable list skeleton |
| 8 | `crates/app/src/pages/legal.rs` | `LegalLoadingSkeleton()` | 133–159 | Legal document skeleton |
| 9 | `crates/app/src/components/home_news.rs` | `NewsGridSkeleton()` | 157–173 | Home news grid (custom `.home-news-skel` shimmer, CSS at 334–345) |
| 10 | `crates/app/src/pages/about.rs` | CompanyNews loading branch | 213–224 | 3 company-news card skeletons (`animate-pulse`, `bg-white/5`) |

### 3.2 Medium priority — smaller loading/status indicators

| # | File | Location | Line(s) | What it is |
|---|------|----------|---------|------------|
| 11 | `crates/app/src/pages/oauth.rs` | "redirecting" status | 204 | `<p class="... animate-pulse">` text — candidate for a small `Skeleton` block or spinner |
| 12 | `crates/app/src/pages/auth.rs` | `AuthRedirectingPanel` | 181–189 | `aria-busy` spinner circle + text — candidate for a skeleton block |
| 13 | `crates/app/src/pages/news.rs` | `NewsStatePanel` | 339–371 | Error/empty/retry states (icons, not skeletons — keep as-is) |

### 3.3 Optional — placeholders where no skeleton exists yet

| # | File | Location | Line(s) | Why |
|---|------|----------|---------|-----|
| 14 | `crates/app/src/pages/products.rs` | `ProductsMainHeader` / `ProductsStatsRow` | 17–63 | Catalog stats only render after data arrives; could show a skeleton chip while `loading` |
| 15 | `crates/app/src/pages/enable.rs` | `EnableStatsRow` | 111–135 | Same — stats are hidden until data loads |
| 16 | `crates/app/src/pages/product_detail.rs` | `ProductDetailBody` image gallery | 192–218 | Images load after page data; aspect-ratio `Skeleton` would prevent layout jump |
| 17 | `crates/app/src/pages/news.rs` | `NewsPostHero` image | 750–777 | `NewsPostHero` renders after data; a skeleton during fetch would smooth the swap |

---

## 4. Recommended order of work

1. Wait for `cargo install ui-cli --force` to finish.
2. `cd crates/app && ui add skeleton && ui add demo_skeleton` (verify what files the CLI generates, and which crate's `Cargo.toml` it edits).
3. Build once (`trunk serve` in `apps/web/web`) to confirm `ui::skeleton::Skeleton` compiles.
4. Replace the 10 high-priority locations (Section 3.1), one file at a time, keeping the existing layout/wrapper classes.
5. Use the docs' pattern examples (image / text / avatar / form / table) to match each region.
6. Optionally handle the medium + optional spots (Sections 3.2, 3.3).
7. Remove the `demo_skeleton` demo before merge (or keep behind a dev-only route).
8. Verify reduced-motion handling — rust-ui skeletons should respect `prefers-reduced-motion` (current `.home-news-skel` already does).
