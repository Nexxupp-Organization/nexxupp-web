pub const NOTION_CALENDAR_STYLES: &str = r#"
/* ── Editorial design system — off-white canvas, warm ink accent, pastel gradient atmosphere ── */
.cal-nc {
  --el-primary: #292524;
  --el-primary-active: #0c0a09;
  --el-primary-focus: #292524;
  --el-primary-on-dark: #ffffff;
  --el-ink: #0c0a09;
  --el-body: #4e4e4e;
  --el-body-strong: #292524;
  --el-muted: #777169;
  --el-muted-soft: #a8a29e;
  --el-hairline: #e7e5e4;
  --el-hairline-soft: #f0efed;
  --el-hairline-strong: #d6d3d1;
  --el-canvas: #f5f5f5;
  --el-canvas-soft: #fafafa;
  --el-canvas-deep: #f5f5f5;
  --el-canvas-cool: #fafafa;
  --el-surface-card: #ffffff;
  --el-surface-strong: #f0efed;
  --el-surface-dark: #0c0a09;
  --el-surface-dark-elevated: #1c1917;
  --el-on-primary: #ffffff;
  --el-on-dark: #ffffff;
  --el-on-dark-soft: #a8a29e;
  --el-grad-mint: #a7e5d3;
  --el-grad-peach: #f4c5a8;
  --el-grad-lavender: #c8b8e0;
  --el-grad-sky: #a8c8e8;
  --el-grad-rose: #e8b8c4;
  --el-error: #dc2626;
  --el-success: #16a34a;
  --el-warning: #d97706;
  --el-announce: #a8c8e8;
  --el-shadow: 0 1px 3px rgba(12, 10, 9, 0.06);
  --el-shadow-sheet: -4px 0 16px rgba(12, 10, 9, 0.08);
  --el-shadow-product: 0 8px 24px rgba(12, 10, 9, 0.1);
  --el-font-display: "EB Garamond", Georgia, "Times New Roman", serif;
  --el-font-body: "Inter", system-ui, -apple-system, "Segoe UI", Roboto, "Helvetica Neue", Helvetica, Arial, sans-serif;

  --nc-canvas: #f5f5f5;
  --nc-canvas-elevated: #ffffff;
  --nc-text: #0c0a09;
  --nc-text-secondary: #4e4e4e;
  --nc-text-muted: #777169;
  --nc-text-kicker: #777169;
  --nc-text-faint: #a8a29e;
  --nc-separator: #e7e5e4;
  --nc-separator-opaque: #d6d3d1;
  --nc-grid: #e7e5e4;
  --nc-grid-faint: #f0efed;
  --nc-glass-fill: rgba(12, 10, 9, 0.03);
  --nc-glass-fill-hover: rgba(12, 10, 9, 0.05);
  --nc-glass-fill-active: rgba(12, 10, 9, 0.07);
  --nc-glass-border: #e7e5e4;
  --nc-glass-border-strong: #d6d3d1;
  --nc-fill-tertiary: #f0efed;
  --nc-fill-secondary: #ffffff;
  --nc-accent: #292524;
  --nc-accent-soft: rgba(41, 37, 36, 0.12);
  --nc-accent-glow: rgba(41, 37, 36, 0.2);
  --nc-warning: #d97706;
  --nc-error: #dc2626;
  --nc-now: #292524;
  --nc-now-glow: rgba(41, 37, 36, 0.2);
  --nc-primary-btn-bg: #292524;
  --nc-primary-btn-text: #ffffff;
  --nc-primary-btn-border: #292524;
  --nc-primary-btn-hover: #0c0a09;
  --nc-primary-btn-hover-text: #ffffff;
  --nc-primary-btn-active: #0c0a09;
  --nc-today-wash: rgba(41, 37, 36, 0.06);
  --nc-control-bg: #ffffff;
  --nc-control-bg-hover: #f0efed;
  --nc-control-border: #e7e5e4;
  --nc-menu-bg: #ffffff;
  --nc-inset-bg: #f0efed;
  --nc-chrome-border: #e7e5e4;
  --nc-switch-off: #d6d3d1;
  --nc-switch-on: #292524;
  --nc-success: #16a34a;
  --nc-success-soft: rgba(22, 163, 74, 0.12);
  --nc-link: #292524;

  --elev-1-fill: #ffffff;
  --elev-1-border: #e7e5e4;
  --elev-1-shadow: 0 1px 3px rgba(12, 10, 9, 0.06);
  --elev-1-radius: 12px;
  --elev-2-fill: #ffffff;
  --elev-2-border: #e7e5e4;
  --elev-2-shadow: 0 4px 12px rgba(12, 10, 9, 0.06);
  --elev-2-radius: 12px;
  --elev-3-fill: #ffffff;
  --elev-3-border: #e7e5e4;
  --elev-3-shadow: 0 8px 24px rgba(12, 10, 9, 0.08);
  --elev-3-radius: 12px;
  --elev-4-fill: #ffffff;
  --elev-4-border: #e7e5e4;
  --elev-4-shadow: 0 12px 32px rgba(12, 10, 9, 0.1);
  --elev-4-radius: 12px;

  --sp-1: 4px;
  --sp-2: 8px;
  --sp-3: 12px;
  --sp-4: 16px;
  --sp-5: 20px;
  --sp-6: 24px;
  --sp-8: 32px;
  --sp-10: 40px;
  --sp-12: 48px;
  --sp-section: 96px;

  --apple-radius-control: 8px;
  --apple-radius-card: 12px;
  --apple-radius-sheet: 12px;
  --apple-radius-pill: 9999px;
  --radius-xs: 4px;
  --radius-sm: 6px;
  --radius-md: 8px;
  --radius-lg: 12px;
  --radius-xl: 16px;
  --radius-xxl: 24px;

  --color-canvas: var(--nc-canvas);
  --color-canvas-elevated: var(--nc-canvas-elevated);
  --color-canvas-muted: var(--el-canvas-soft);
  --color-sage-dark: var(--nc-text);
  --color-sage: var(--nc-text-secondary);
  --color-sage-light: var(--nc-text-muted);
  --color-sage-faint: var(--nc-text-faint);
  --color-brand: var(--nc-accent);
  --color-hero: var(--nc-text);
  --color-line: var(--nc-glass-border);
  --cal-sidebar-w: 14rem;
  --nav-text-dim: var(--el-muted);
  --nav-ring-today: var(--nc-accent);
  --nav-motion-enter: 180ms ease;
  --nav-motion-exit: 140ms ease;
  --topbar-h: 56px;
  --topbar-control: 34px;
  --cal-rail-w: 2.5rem;
  --cal-rail-w-expanded: 13.5rem;
  --sidebar-border: var(--nc-chrome-border);
  --sidebar-hover: var(--el-surface-strong);
  --sidebar-muted: var(--el-muted);
  --cal-context-w: 20.5rem;
  --ease-standard: ease;
  --ease-entrance: ease;
  --ease-exit: ease;
  --ease-spring: ease;
  --ease-bounce: ease;
  --duration-instant: 100ms;
  --duration-standard: 150ms;
  --duration-emphasis: 200ms;
  --duration-panel: 250ms;
  --cal-slot-h: 44px;
  --cal-day-w: 8.25rem;
  --cal-mono: "JetBrains Mono", "Cascadia Mono", Consolas, ui-monospace, monospace;
  --cal-shadow-sm: 0 1px 3px rgba(12, 10, 9, 0.04);
  --cal-shadow-md: 0 4px 12px rgba(12, 10, 9, 0.06);
  --cal-shadow-lg: 0 8px 24px rgba(12, 10, 9, 0.1);
  --cal-shadow-sheet: -4px 0 16px rgba(12, 10, 9, 0.08);
  --z-surface: 0;
  --z-timeline-grid: 1;
  --z-timeline-draft: 8;
  --z-timeline-drag: 18;
  --z-timeline-event: 10;
  --z-timeline-event-hover: 15;
  --z-timeline-event-active: 20;
  --z-timeline-peek: 22;
  --z-timeline-now: 25;
  --z-timeline-axis: 30;
  --z-timeline-head: 35;
  --z-timeline-corner: 40;
  --z-chrome: 50;
  --z-dropdown-backdrop: 54;
  --z-dropdown: 55;
  --z-overlay-backdrop: 80;
  --z-overlay-panel: 90;
  --z-floating: 100;
  --z-modal: 200;
  --z-toast: 300;
  font-family: var(--el-font-body);
  font-variant-numeric: tabular-nums;
  letter-spacing: 0;
  color: var(--nc-text);
  -webkit-font-smoothing: antialiased;
  -moz-osx-font-smoothing: grayscale;
  background: var(--nc-canvas);
}
/* ── Type — editorial voice: EB Garamond (serif display, weight 300) + Inter (body, subtle tracking) ── */
.cal-type-display {
  font-family: var(--el-font-display);
  font-size: 1.75rem;
  font-weight: 300;
  line-height: 1.13;
  letter-spacing: -0.32px;
}
.cal-type-title {
  font-family: var(--el-font-display);
  font-size: 1.25rem;
  font-weight: 300;
  line-height: 1.2;
  letter-spacing: 0;
}
.cal-type-heading {
  font-family: var(--el-font-body);
  font-size: 0.9375rem;
  font-weight: 500;
  line-height: 1.44;
  letter-spacing: 0.18px;
}
.cal-type-body {
  font-size: 0.9375rem;
  font-weight: 400;
  line-height: 1.5;
  letter-spacing: 0.15px;
}
.cal-type-body-regular {
  font-size: 0.9375rem;
  font-weight: 400;
  line-height: 1.5;
  letter-spacing: 0.15px;
}
.cal-type-caption {
  font-size: 0.8125rem;
  font-weight: 400;
  line-height: 1.5;
  letter-spacing: 0;
}
.cal-type-kicker {
  font-size: 0.75rem;
  font-weight: 600;
  line-height: 1.4;
  letter-spacing: 0.96px;
  text-transform: uppercase;
  color: var(--nc-accent);
}
.cal-type-mono {
  font-family: var(--cal-mono);
  font-variant-numeric: tabular-nums;
  font-weight: 500;
}
.cal-grad-orb,
.grad-orb {
  display: none !important;
}

/* No decorative orbs in product chrome */
.cal-grad-orb,
.grad-orb {
  display: none !important;
}

/* Orbs only as explicit spotlight utilities — hide generic orbs */
.cal-grad-orb,
.grad-orb {
  display: none !important;
}

/* No decorative orbs */
.cal-grad-orb,
.grad-orb {
  display: none !important;
}

/* ── Demo mode banner ── */
.cal-demo-banner {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px 12px;
  flex-shrink: 0;
  margin-bottom: 0;
  padding: 6px 12px;
  border-radius: 0;
  border: none;
  background: transparent;
  box-shadow: none;
  font-size: 0.75rem;
  color: var(--nc-text-secondary);
}
.cal-demo-badge {
  font-size: 0.75rem;
  font-weight: 600;
  letter-spacing: 0.96px;
  text-transform: uppercase;
  color: var(--nc-text-muted);
  background: var(--el-surface-strong);
  border-radius: var(--apple-radius-pill);
  padding: 4px 10px;
}
.cal-nc .cal-nc-event {
  --event-accent: var(--event-accent);
  --event-fill: var(--event-fill);
  --event-text: var(--event-text);
}
.cal-nc--dark .cal-nc-event {
  --event-accent: var(--event-accent-dark, var(--event-accent));
  --event-fill: var(--event-fill-dark, var(--event-fill));
  --event-text: var(--event-text-dark, var(--event-text));
}
.cal-nc-page {
  width: 100%;
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.cal-nc-shell {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
  background: var(--nc-canvas);
  color: var(--nc-text);
  overflow: hidden;
  position: relative;
}

/* ── Lucide icons ── */
.cal-lucide {
  width: 0.8125rem;
  height: 0.8125rem;
  flex-shrink: 0;
  color: var(--nc-text-muted);
}
.cal-lucide--sm {
  width: 0.75rem;
  height: 0.75rem;
}
.cal-lucide--on-dark {
  color: var(--nc-primary-btn-text);
}

/* ── Navigator panel (matches settings / popup chrome) ── */
.cal-nav-panel {
  width: min(var(--cal-sidebar-w), calc(100vw - 1.5rem));
}
.cal-nav-panel .cal-popup-panel-head {
  min-height: var(--popup-head-min, 48px);
  padding: 12px var(--popup-pad-x);
}
.cal-nav-panel.cal-popup-panel--left {
  transition: transform var(--nav-motion-enter), opacity var(--nav-motion-enter);
}
.cal-nav-panel.cal-popup-panel--left:not(.cal-popup-panel--open) {
  transition: transform var(--nav-motion-exit), opacity var(--nav-motion-exit);
}
.cal-nav-scroll {
  gap: 0;
  padding: 12px var(--popup-pad-x);
  box-sizing: border-box;
}
.cal-nav-panel .cal-popup-panel-foot {
  padding: 12px var(--popup-pad-x);
}
.cal-nav-section + .cal-nav-section {
  margin-top: 10px;
  padding-top: 0;
  border-top: none;
}
.cal-nav-section-title {
  font-size: 0.6875rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--nc-text-muted);
  margin: 0 0 10px;
}
.cal-nav-month-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 4px;
  margin-bottom: 8px;
}
.cal-nav-month-label {
  flex: 1;
  text-align: center;
  font-size: 0.8125rem;
  font-weight: 500;
  font-family: var(--el-font-display);
  letter-spacing: 0;
  color: var(--nc-text);
}
.cal-nav-icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 1.5rem;
  height: 1.5rem;
  padding: 0;
  border: none;
  border-radius: var(--apple-radius-control);
  background: transparent;
  color: var(--nc-text-muted);
  cursor: pointer;
  transition: background var(--duration-instant) var(--ease-standard),
    color var(--duration-instant) var(--ease-standard);
}
.cal-nav-icon-btn:hover {
  background: var(--nc-fill-tertiary);
  color: var(--nc-text);
}
.cal-nav-month-grid {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: 1px;
  text-align: center;
}
.cal-nav-dow {
  font-size: 0.625rem;
  font-weight: 500;
  color: var(--nc-text-faint);
  padding: 2px 0 4px;
  line-height: 1;
}
.cal-nav-day {
  font-size: 0.6875rem;
  font-variant-numeric: tabular-nums;
  aspect-ratio: 1 / 1;
  min-width: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--nc-text-secondary);
  cursor: pointer;
  padding: 0;
  transition: background 80ms ease, color 80ms ease, box-shadow 80ms ease;
}
.cal-nav-day:hover:not(.cal-nav-day--selected) {
  background: var(--nc-glass-fill-hover);
  color: var(--nc-text);
}
.cal-nav-day--muted {
  color: var(--nc-text-faint);
}
.cal-nav-day--today:not(.cal-nav-day--selected) {
  box-shadow: inset 0 0 0 1px var(--nc-glass-border-strong);
  color: var(--nc-text);
}
.cal-nav-day--selected {
  background: var(--nc-text);
  color: var(--nc-canvas);
  font-weight: 500;
}
.cal-nav-day--focused:not(.cal-nav-day--selected):not(.cal-nav-day--today) {
  background: var(--nc-glass-fill-hover);
}
.cal-nav-today-link {
  align-self: flex-start;
  margin-top: 8px;
  border: none;
  background: transparent;
  padding: 4px 6px;
  border-radius: 6px;
  font-size: 0.6875rem;
  font-weight: 500;
  color: var(--nc-text-muted);
  cursor: pointer;
  transition: background 80ms ease, color 80ms ease;
}
.cal-nav-today-link:hover {
  background: var(--nc-glass-fill-hover);
  color: var(--nc-text);
}
.cal-nav-cal-row {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
  min-height: 34px;
  padding: 0 8px;
  border: none;
  border-radius: 8px;
  background: transparent;
  color: var(--nc-text-secondary);
  font-size: 0.75rem;
  font-weight: 400;
  text-align: left;
  cursor: pointer;
  transition: background 80ms ease, opacity 80ms ease;
}
.cal-nav-cal-row:hover {
  background: var(--nc-glass-fill-hover);
  color: var(--nc-text);
}
.cal-nav-cal-row--off {
  opacity: 0.55;
}
.cal-nav-cal-row--off .cal-nav-cal-name {
  color: var(--nc-text-muted);
}
.cal-mini-switch {
  position: relative;
  flex-shrink: 0;
  width: 32px;
  height: 18px;
  padding: 2px;
  border-radius: 999px;
  background: var(--nc-switch-off);
  transition: background 200ms ease;
  pointer-events: none;
}
.cal-mini-switch--on {
  background: var(--nc-primary-btn-bg);
}
.cal-mini-switch-knob {
  display: block;
  width: 14px;
  height: 14px;
  border-radius: 999px;
  background: #ffffff;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.25);
  transition: transform 200ms ease, background 150ms ease;
}
.cal-mini-switch--on .cal-mini-switch-knob {
  transform: translateX(14px);
  background: var(--nc-primary-btn-text);
}
.cal-nav-cal-row--drag-over {
  background: var(--nc-glass-fill-hover);
}
.cal-nav-cal-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
.cal-nav-dot {
  width: 8px;
  height: 8px;
  border-radius: 999px;
  flex-shrink: 0;
}
.cal-nav-cal-badge {
  min-width: 18px;
  height: 18px;
  padding: 0 5px;
  border-radius: 999px;
  background: var(--nc-grid-faint);
  color: var(--nc-text-muted);
  font-size: 0.5625rem;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  line-height: 18px;
  text-align: center;
  flex-shrink: 0;
}
.cal-nav-empty {
  margin: 0;
  padding: 12px 0;
  text-align: center;
  font-size: 0.8125rem;
  color: var(--nc-text-muted);
}
.cal-nav-new-cal {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  gap: 6px;
  height: 34px;
  padding: 0 16px;
  border: none;
  border-radius: 9999px;
  background: transparent;
  color: var(--nc-text-secondary);
  font-size: 0.75rem;
  font-weight: 500;
  cursor: pointer;
  transition: background 80ms ease, color 80ms ease;
}
.cal-nav-new-cal:hover {
  background: var(--nc-glass-fill-hover);
  color: var(--nc-text);
}
.cal-nav-new-cal--white {
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
}
.cal-nav-new-cal--white:hover {
  background: var(--nc-primary-btn-hover);
  color: var(--nc-primary-btn-hover-text);
}
.cal-nav-icon-btn:focus-visible,
.cal-nav-day:focus-visible,
.cal-nav-cal-row:focus-visible,
.cal-nav-today-link:focus-visible,
.cal-nav-new-cal:focus-visible {
  outline: 2px solid var(--nc-glass-border-strong);
  outline-offset: 2px;
}
/* ── Popup sheets — unified pad / head / foot alignment ── */
/* ── Popup system — clean solid sheets ── */
.cal-popup-backdrop {
  position: absolute;
  inset: 0;
  z-index: var(--z-overlay-backdrop);
  background: rgba(12, 10, 9, 0.4);
  opacity: 0;
  pointer-events: none;
  transition: opacity 160ms ease;
}
.cal-popup-backdrop--open {
  opacity: 1;
  pointer-events: auto;
  backdrop-filter: blur(4px);
  -webkit-backdrop-filter: blur(4px);
}
.cal-nc--dark .cal-popup-backdrop {
  background: rgba(0, 0, 0, 0.5);
}
.cal-popup-backdrop--shared {
  z-index: var(--z-overlay-backdrop);
}
.cal-popup-panel {
  --popup-surface: #ffffff;
  --popup-ink: #0c0a09;
  --popup-ink-muted: #777169;
  --popup-hairline: #e7e5e4;
  --popup-fill: #f0efed;
  --popup-action: #777169;
  --popup-action-solid: #0c0a09;
  --popup-action-on: #ffffff;
  --popup-radius: 16px;
  --popup-pad-x: 16px;
  --popup-pad-y: 12px;
  --popup-head-min: 56px;
  --popup-gap: 8px;
  --popup-control-h: 40px;
  position: absolute;
  z-index: var(--z-overlay-panel);
  display: flex;
  flex-direction: column;
  background: var(--popup-surface);
  color: var(--popup-ink);
  overflow: hidden;
  pointer-events: none;
  border: none;
  border-radius: var(--popup-radius);
  box-shadow: 0 4px 16px rgba(12, 10, 9, 0.08);
  border: 1px solid var(--popup-hairline);
  box-sizing: border-box;
  transition: transform 220ms ease, opacity 160ms ease;
}
.cal-nc--dark .cal-popup-panel {
  --popup-surface: #1c1917;
  --popup-ink: #ffffff;
  --popup-ink-muted: #a8a29e;
  --popup-hairline: #292524;
  --popup-fill: #292524;
  --popup-action-solid: #ffffff;
  --popup-action-on: #0c0a09;
  border: 1px solid #292524;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.3);
}
.cal-nc--light .cal-popup-panel {
  --popup-surface: #ffffff;
  --popup-ink: #0c0a09;
  --popup-ink-muted: #777169;
  --popup-hairline: #e7e5e4;
  --popup-fill: #f0efed;
  --popup-action-solid: #0c0a09;
  --popup-action-on: #ffffff;
  border: 1px solid #e7e5e4;
  box-shadow: 0 4px 16px rgba(12, 10, 9, 0.08);
}
.cal-popup-panel--open {
  pointer-events: auto;
  z-index: calc(var(--z-overlay-panel) + 1);
}
.cal-popup-panel--left {
  top: 8px;
  left: 8px;
  bottom: 8px;
  width: min(var(--cal-sidebar-w), calc(100vw - 1.5rem));
  transform: translateX(calc(-100% - 12px));
  opacity: 0;
}
.cal-popup-panel--left.cal-popup-panel--open {
  transform: translateX(0);
  opacity: 1;
}
.cal-popup-panel--right {
  top: 8px;
  right: 8px;
  bottom: 8px;
  width: min(var(--cal-context-w), calc(100vw - 1.5rem));
  transform: translateX(calc(100% + 12px));
  opacity: 0;
}
.cal-popup-panel--right.cal-popup-panel--open {
  transform: translateX(0);
  opacity: 1;
}
.cal-popup-panel-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--popup-gap);
  flex-shrink: 0;
  min-height: var(--popup-head-min);
  padding: 12px var(--popup-pad-x);
  border-bottom: 1px solid var(--popup-hairline);
  background: var(--popup-surface);
  box-sizing: border-box;
}
.cal-popup-panel-head-text {
  min-width: 0;
  flex: 1 1 auto;
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 2px;
}
.cal-popup-panel-kicker,
.cal-settings-kicker {
  font-size: 12px;
  font-weight: 700;
  line-height: 1.5;
  letter-spacing: 0;
  text-transform: none;
  color: var(--popup-ink-muted);
  margin: 0;
  padding: 0;
  border-radius: 0;
  background: transparent;
}
.cal-popup-panel-title {
  font-family: var(--el-font-display);
  font-size: 1.15rem;
  font-weight: 300;
  line-height: 1.2;
  letter-spacing: 0;
  text-transform: none;
  color: var(--popup-ink);
  margin: 0;
}
.cal-popup-close,
.cal-popup-panel-head .cal-sheet-close {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 28px;
  height: 28px;
  min-width: 28px;
  min-height: 28px;
  padding: 0;
  margin: 0;
  border-radius: 6px;
  background: transparent;
  border: none;
  color: var(--popup-ink-muted);
  cursor: pointer;
  box-sizing: border-box;
  line-height: 0;
  transition: background 100ms ease, color 100ms ease;
}
.cal-popup-close:hover,
.cal-popup-panel-head .cal-sheet-close:hover {
  background: var(--popup-fill);
  color: var(--popup-ink);
  transform: none;
}
.cal-popup-close:active,
.cal-popup-panel-head .cal-sheet-close:active {
  transform: none;
  opacity: 0.8;
}
.cal-nc--dark .cal-popup-close:hover,
.cal-nc--dark .cal-popup-panel-head .cal-sheet-close:hover {
  background: var(--popup-fill);
  color: var(--popup-ink);
}
.cal-popup-panel-body {
  flex: 1 1 auto;
  min-height: 0;
  min-width: 0;
  display: flex;
  overflow: hidden;
  box-sizing: border-box;
}
.cal-popup-panel-scroll {
  flex: 1 1 auto;
  min-height: 0;
  min-width: 0;
  overflow-y: auto;
  overflow-x: hidden;
  overscroll-behavior: contain;
  padding: 12px var(--popup-pad-x);
  display: flex;
  flex-direction: column;
  gap: 0;
  box-sizing: border-box;
}
.cal-popup-panel-foot {
  flex-shrink: 0;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: var(--popup-gap);
  padding: 12px var(--popup-pad-x);
  background: var(--popup-surface);
  border-top: 1px solid var(--popup-hairline);
  box-sizing: border-box;
}
.cal-popup-panel-foot .cal-nc-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: var(--popup-control-h);
  height: auto;
  border-radius: 9999px;
  font-size: 14px;
  font-weight: 500;
  letter-spacing: 0;
  text-transform: none;
  padding: 8px 24px;
  box-sizing: border-box;
  transition: background 100ms ease, color 100ms ease, transform 100ms ease;
}
.cal-popup-panel-foot .cal-nc-btn--primary {
  flex: 1 1 auto;
  min-width: 0;
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
  border: none;
  font-weight: 500;
  box-shadow: none;
  border-radius: 9999px;
}
.cal-popup-panel-foot .cal-nc-btn--primary:hover:not(:disabled) {
  background: var(--nc-primary-btn-hover);
  color: var(--nc-primary-btn-hover-text);
  opacity: 1;
  box-shadow: none;
}
.cal-nc--dark .cal-popup-panel-foot .cal-nc-btn--primary:hover:not(:disabled) {
  background: var(--nc-primary-btn-active);
  color: var(--nc-primary-btn-text);
}
.cal-popup-panel-foot .cal-nc-btn--primary:active:not(:disabled) {
  background: var(--nc-primary-btn-active);
  opacity: 0.9;
  transform: scale(1);
  box-shadow: none;
}
.cal-popup-panel-foot .cal-nc-btn--ghost {
  flex: 0 0 auto;
  background: transparent;
  color: var(--popup-ink-muted);
  border: 1px solid var(--popup-hairline);
  border-radius: 9999px;
}
.cal-popup-panel-foot .cal-nc-btn--ghost:hover:not(:disabled) {
  border-color: var(--nc-glass-border-strong);
  background: var(--popup-fill);
  color: var(--popup-ink);
  opacity: 1;
}
.cal-popup-panel--glass {
  background: var(--popup-surface);
}

.cal-nc-topbar--glass {
  background: var(--nc-canvas);
  border-bottom: none;
  box-shadow: none;
}
.cal-nc-btn--glow:hover:not(:disabled) {
  box-shadow: 0 0 0 1px color-mix(in srgb, var(--nc-text) 8%, transparent),
    0 8px 24px color-mix(in srgb, var(--nc-text) 20%, transparent);
}
.cal-nc-btn-icon {
  font-size: 1.125rem;
  font-weight: 600;
  line-height: 1;
}
.cal-nc-icon-btn {
  width: 1.875rem;
  height: 1.875rem;
  padding: 0;
  border-radius: var(--apple-radius-control);
}
.cal-nc-icon-btn svg {
  width: 1rem;
  height: 1rem;
  display: block;
}
.cal-nc-icon-btn:hover {
  background: var(--nc-fill-tertiary);
  color: var(--nc-text);
}
.cal-sheet-close {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  min-width: 28px;
  min-height: 28px;
  padding: 0;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: #888;
  cursor: pointer;
  flex-shrink: 0;
  line-height: 0;
  box-sizing: border-box;
  transition: background 100ms ease, color 100ms ease;
}
.cal-sheet-close:hover {
  background: var(--popup-fill, #2e2e2e);
  color: var(--popup-ink, #ffffff);
}
.cal-sheet-close:active {
  opacity: 0.8;
}
.cal-sheet-close svg {
  display: block;
  width: 10px;
  height: 10px;
  flex-shrink: 0;
}
/* Light mode = off-white canvas (default product mode) */
.cal-nc--light {
  --nc-canvas: #f5f5f5;
  --nc-canvas-elevated: #ffffff;
  --nc-text: #0c0a09;
  --nc-text-secondary: #4e4e4e;
  --nc-text-muted: #777169;
  --nc-text-kicker: #777169;
  --nc-text-faint: #a8a29e;
  --nc-separator: #e7e5e4;
  --nc-separator-opaque: #d6d3d1;
  --nc-grid: #e7e5e4;
  --nc-grid-faint: #f0efed;
  --nc-glass-fill: rgba(12, 10, 9, 0.03);
  --nc-glass-fill-hover: rgba(12, 10, 9, 0.05);
  --nc-glass-fill-active: rgba(12, 10, 9, 0.07);
  --nc-glass-border: #e7e5e4;
  --nc-glass-border-strong: #d6d3d1;
  --nc-fill-tertiary: #f0efed;
  --nc-fill-secondary: #ffffff;
  --nc-accent: #292524;
  --nc-accent-soft: rgba(41, 37, 36, 0.1);
  --nc-primary-btn-bg: #292524;
  --nc-primary-btn-text: #ffffff;
  --nc-primary-btn-border: #292524;
  --nc-primary-btn-hover: #0c0a09;
  --nc-primary-btn-hover-text: #ffffff;
  --nc-primary-btn-active: #0c0a09;
  --nc-today-wash: rgba(41, 37, 36, 0.06);
  --nc-control-bg: #ffffff;
  --nc-control-bg-hover: #f0efed;
  --nc-control-border: #e7e5e4;
  --nc-menu-bg: #ffffff;
  --nc-inset-bg: #f0efed;
  --nc-chrome-border: #e7e5e4;
  --nc-switch-off: #d6d3d1;
  --nc-switch-on: #292524;
  --nc-link: #292524;
  --nc-error: #dc2626;
  --nc-success: #16a34a;
  --nc-now: #292524;
  --color-canvas-muted: #f0efed;
  --sidebar-hover: #f0efed;
  --sidebar-muted: #777169;
  --cal-shadow-md: 0 4px 12px rgba(12, 10, 9, 0.06);
  --cal-shadow-lg: 0 8px 24px rgba(12, 10, 9, 0.1);
  --cal-shadow-sheet: -4px 0 16px rgba(12, 10, 9, 0.08);
}
/* Dark mode = ink dark (override for product chrome) */
.cal-nc--dark {
  --nc-canvas: #0c0a09;
  --nc-canvas-elevated: #1c1917;
  --nc-text: #ffffff;
  --nc-text-secondary: #d6d3d1;
  --nc-text-muted: #a8a29e;
  --nc-text-kicker: #a8a29e;
  --nc-text-faint: #777169;
  --nc-separator: #292524;
  --nc-separator-opaque: #44403c;
  --nc-grid: #292524;
  --nc-grid-faint: #1c1917;
  --nc-glass-fill: rgba(255, 255, 255, 0.04);
  --nc-glass-fill-hover: rgba(255, 255, 255, 0.06);
  --nc-glass-fill-active: rgba(255, 255, 255, 0.08);
  --nc-glass-border: #292524;
  --nc-glass-border-strong: #44403c;
  --nc-fill-tertiary: #1c1917;
  --nc-fill-secondary: #292524;
  --nc-accent: #ffffff;
  --nc-accent-soft: rgba(255, 255, 255, 0.1);
  --nc-primary-btn-bg: #ffffff;
  --nc-primary-btn-text: #0c0a09;
  --nc-primary-btn-border: #ffffff;
  --nc-primary-btn-hover: #d6d3d1;
  --nc-primary-btn-hover-text: #0c0a09;
  --nc-primary-btn-active: #d6d3d1;
  --nc-today-wash: rgba(255, 255, 255, 0.06);
  --nc-control-bg: #1c1917;
  --nc-control-bg-hover: #292524;
  --nc-control-border: #292524;
  --nc-menu-bg: #1c1917;
  --nc-inset-bg: #1c1917;
  --nc-chrome-border: #292524;
  --nc-switch-off: #44403c;
  --nc-switch-on: #ffffff;
  --nc-success: #16a34a;
  --nc-success-soft: rgba(22, 163, 74, 0.14);
  --nc-link: #ffffff;
  --nc-error: #dc2626;
  --nc-now: #ffffff;
  --color-canvas-muted: #1c1917;
  --sidebar-hover: #292524;
  --sidebar-muted: #a8a29e;
  --cal-shadow-md: 0 4px 12px rgba(0, 0, 0, 0.3);
  --cal-shadow-lg: 0 8px 24px rgba(0, 0, 0, 0.4);
  --cal-shadow-sheet: -4px 0 16px rgba(0, 0, 0, 0.4);
  --el-shadow: 0 1px 3px rgba(0, 0, 0, 0.2);
  --el-shadow-sheet: -4px 0 16px rgba(0, 0, 0, 0.4);
}




.cal-nc--light .cal-nc-event {
  --event-accent: var(--event-accent);
  --event-fill: var(--event-fill);
  --event-text: var(--event-text);
}
.cal-nc--light .cal-nc-timeline-head,
.cal-nc--light .cal-nc-timeline-head .cal-nc-time-gutter,
.cal-nc--light .cal-nc-time-axis {
  background: var(--nc-canvas);
}
.cal-nc--light .cal-nc-topbar {
  background: var(--nc-canvas);
}
.cal-nc--dark .cal-nc-timeline-head,
.cal-nc--dark .cal-nc-timeline-head .cal-nc-time-gutter,
.cal-nc--dark .cal-nc-time-axis,
.cal-nc--dark .cal-nc-topbar {
  background: var(--nc-canvas-elevated);
}
.cal-nc--light .cal-popup-panel,
.cal-nc--light .cal-popup-panel--glass {
  --popup-surface: var(--nc-canvas-elevated);
  --popup-ink: var(--nc-text);
  --popup-ink-muted: var(--nc-text-muted);
  --popup-hairline: var(--nc-glass-border);
  --popup-fill: var(--nc-fill-tertiary);
  --popup-action: var(--nc-text-secondary);
  --popup-action-solid: var(--nc-primary-btn-bg);
  --popup-action-on: var(--nc-primary-btn-text);
  background: var(--nc-canvas-elevated);
  border-color: var(--nc-glass-border);
  box-shadow: var(--el-shadow-sheet);
}
.cal-nc--light .cal-popup-backdrop--open {
  background: rgba(0, 0, 0, 0.18);
}
.cal-nc--no-motion .cal-popup-panel,
.cal-nc--no-motion .cal-popup-backdrop,
.cal-nc--no-motion .cal-nc-btn,
.cal-nc--no-motion .cal-nc-event,
.cal-nc--no-motion .cal-nc-view-dropdown-menu,
.cal-nc--no-motion .cal-nc-topbar-chip-chevron,
.cal-nc--no-motion .cal-dash-card,
.cal-nc--no-motion .cal-toast {
  transition: none !important;
  animation: none !important;
}
@media (prefers-reduced-motion: reduce) {
  .cal-nc .cal-popup-panel,
  .cal-nc .cal-popup-backdrop,
  .cal-nc .cal-nc-btn,
  .cal-nc .cal-nc-event,
  .cal-nc .cal-nc-view-dropdown-menu,
  .cal-nc .cal-dash-card,
  .cal-nc .cal-toast,
  .cal-nc .cal-command {
    transition: none !important;
    animation: none !important;
  }
  .cal-nc .cal-nav-panel.cal-popup-panel--left,
  .cal-nc .cal-popup-backdrop {
    transform: none !important;
    transition: opacity 100ms ease !important;
  }
  .cal-nc .cal-nav-panel.cal-popup-panel--left:not(.cal-popup-panel--open) {
    opacity: 0;
  }
}
/* ── Settings panel ── */
.cal-settings-panel {
  width: min(26rem, calc(100vw - 1.5rem)) !important;
}
/* Compose matches settings panel size, spacing, and tokens */
.cal-nc-context.cal-settings-panel,
.cal-nc-context--compose {
  width: min(26rem, calc(100vw - 1.5rem)) !important;
}
/* Compose scroll — same pad tokens as all sheets */
.cal-nc-context.cal-nc-context--compose > .cal-popup-panel-scroll,
.cal-nc-context.cal-nc-context--compose > .cal-popup-panel-scroll.cal-settings-scroll {
  flex: 1 1 auto;
  min-height: 0;
  padding: 12px 16px;
  gap: 0;
  display: flex;
  flex-direction: column;
  box-sizing: border-box;
}
.cal-nc-context--compose .cal-settings-input {
  min-height: var(--popup-control-h, 32px);
  box-sizing: border-box;
}
.cal-compose-datetime-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: var(--popup-gap, 8px);
  align-items: start;
  width: 100%;
  min-width: 0;
}
.cal-compose-datetime-grid > .cal-settings-field {
  min-width: 0;
}
.cal-compose-cal-segment {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  padding: 4px;
  width: 100%;
  box-sizing: border-box;
}
.cal-compose-cal-seg {
  display: inline-flex;
  align-items: center;
  justify-content: flex-start;
  gap: 6px;
  flex: 1 1 auto;
  min-width: 0;
  max-width: 100%;
  padding: 6px 10px;
  text-align: left;
}
.cal-compose-cal-seg .truncate {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.cal-compose-cal-dot {
  width: 0.5rem;
  height: 0.5rem;
  border-radius: 999px;
  flex-shrink: 0;
}
.cal-nc-context--compose .cal-settings-input[rows],
.cal-nc-context--compose textarea.cal-settings-input {
  min-height: 4rem;
  resize: vertical;
  font-family: inherit;
  line-height: 1.45;
  padding-top: 8px;
  padding-bottom: 8px;
}
.cal-nc-context--compose .cal-settings-hint {
  margin-top: 4px;
}
.cal-nc-context--compose > .cal-popup-panel-foot {
  padding: var(--popup-pad-y, 12px) var(--popup-pad-x, 14px);
  gap: var(--popup-gap, 8px);
}
/* Status strip under panel head */
.cal-panel-status {
  flex-shrink: 0;
  margin: 0;
  padding: 8px 16px;
  border-bottom: 1px solid var(--popup-hairline, #2e2e2e);
  border-radius: 0;
  font-size: 12px;
  line-height: 1.4;
  color: var(--popup-ink-muted, #9e9e9e);
  background: transparent;
  box-sizing: border-box;
}
.cal-panel-status--error {
  color: var(--nc-error);
  background: rgba(220, 38, 38, 0.1);
}
@media (max-width: 420px) {
  .cal-compose-datetime-grid {
    grid-template-columns: 1fr;
  }
}
/* ── Developer tools panel (aligned with settings spacing/tokens) ── */
.cal-tools-panel {
  width: min(26rem, calc(100vw - 1.5rem)) !important;
  max-width: 100%;
  display: flex;
  flex-direction: column;
}
.cal-tools-panel .cal-popup-panel-body {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  padding: 0;
  overflow: hidden;
}
.cal-nc-context:not(.cal-nc-context--compose) {
  width: min(var(--cal-context-w), calc(100vw - 1.5rem)) !important;
}

.cal-dev-shell {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  background: var(--nc-canvas);
  color: var(--nc-text);
}

/* Context strip under panel head */
.cal-dev-meta {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  gap: 6px;
  margin: 0;
  padding: 8px 16px;
  min-height: 32px;
  border-bottom: 1px solid var(--popup-hairline, #2e2e2e);
  border-radius: 0;
  background: transparent;
  font-size: 12px;
  box-sizing: border-box;
}
.cal-dev-badge {
  flex-shrink: 0;
  font-size: 0.75rem;
  font-weight: 600;
  letter-spacing: 0.96px;
  text-transform: uppercase;
  padding: 4px 10px;
  border-radius: var(--apple-radius-pill);
  background: var(--el-surface-strong);
  color: var(--nc-text);
  border: none;
  line-height: 1.4;
}
.cal-dev-badge--demo {
  background: color-mix(in srgb, var(--el-grad-peach) 35%, var(--el-surface-strong));
  color: var(--nc-text);
}
.cal-dev-meta-sep {
  color: var(--nc-text-faint);
  flex-shrink: 0;
}
.cal-dev-meta-item {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--nc-text);
  font-weight: 500;
}
.cal-dev-meta-item--muted {
  color: var(--nc-text-muted);
  font-family: var(--cal-mono);
  font-size: 0.6875rem;
  font-weight: 400;
}

/* Top tabs — pill segment like settings nav items */
.cal-dev-tabs {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  gap: 2px;
  margin: 0;
  padding: 8px 12px;
  border-bottom: 1px solid var(--popup-hairline, #2e2e2e);
  border-radius: 0;
  background: transparent;
  box-sizing: border-box;
}
.cal-dev-tab {
  flex: 1 1 0;
  min-width: 0;
  min-height: 30px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0 8px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: #666;
  font-size: 12px;
  font-weight: 500;
  letter-spacing: 0;
  cursor: pointer;
  box-sizing: border-box;
  transition: background 100ms ease, color 100ms ease;
}
.cal-dev-tab:hover {
  color: #000;
  background: var(--nc-fill-tertiary, #1a1a1a);
}
.cal-dev-tab--on {
  background: var(--nc-fill-tertiary, #1a1a1a);
  color: #000;
  font-weight: 600;
  box-shadow: none;
}
.cal-nc--dark .cal-dev-tab--on {
  background: #1a1a1a;
  color: #fff;
}

/* Split workspace */
.cal-dev-workspace {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.cal-dev-split {
  flex: 1;
  min-height: 0;
  display: flex;
}
/* Side action nav — matches settings-nav width/spacing */
.cal-dev-actions-nav {
  width: 7.5rem;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 12px 8px;
  margin: 0;
  border-right: 1px solid var(--popup-hairline, #2e2e2e);
  border-radius: 0;
  background: transparent;
  overflow-y: auto;
  overscroll-behavior: contain;
  box-sizing: border-box;
}
.cal-dev-action-item {
  display: flex;
  align-items: center;
  justify-content: flex-start;
  width: 100%;
  text-align: left;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: #666;
  font-size: 12px;
  font-weight: 500;
  letter-spacing: 0;
  padding: 6px 10px;
  min-height: 32px;
  cursor: pointer;
  line-height: 1.25;
  transition: background 100ms ease, color 100ms ease;
  box-sizing: border-box;
}
.cal-dev-action-item:hover {
  background: var(--nc-fill-tertiary, #1a1a1a);
  color: #000;
}
.cal-dev-action-item--active {
  background: var(--nc-fill-tertiary, #1a1a1a);
  color: #000;
  font-weight: 600;
  box-shadow: none;
}
.cal-nc--dark .cal-dev-action-item--active {
  background: #1a1a1a;
  color: #fff;
}

.cal-dev-pane {
  flex: 1;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  background: var(--nc-canvas);
}
.cal-dev-pane--solo {
  flex: 1;
}
.cal-dev-pane-scroll {
  flex: 1;
  min-height: 0;
  min-width: 0;
  overflow-y: auto;
  overflow-x: hidden;
  overscroll-behavior: contain;
  padding: var(--popup-pad-y, 8px) var(--popup-pad-x, 12px);
  display: flex;
  flex-direction: column;
  gap: 8px;
  box-sizing: border-box;
}
.cal-dev-hint {
  margin: 0;
  padding: 8px 0;
  border-radius: 0;
  border: none;
  background: transparent;
  font-size: 0.75rem;
  line-height: 1.4;
  color: var(--nc-text-muted);
}
.cal-dev-meta-line {
  margin: 0;
  font-size: 0.75rem;
  line-height: 1.4;
  font-family: var(--cal-mono);
  color: var(--nc-text-muted);
}
.cal-dev-code {
  font-family: var(--cal-mono);
  font-size: 0.6875rem;
  font-weight: 500;
  color: var(--nc-text);
  word-break: break-all;
}

/* Fields — same rhythm as settings */
.cal-dev-field {
  display: flex;
  flex-direction: column;
  gap: var(--sp-2);
  min-width: 0;
}
.cal-dev-field-label {
  font-size: 0.75rem;
  font-weight: 600;
  color: var(--nc-text);
  line-height: 1.3;
}
.cal-dev-field-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 8px;
  align-items: start;
  width: 100%;
  min-width: 0;
}
.cal-dev-field-grid > .cal-dev-field {
  min-width: 0;
}
@media (max-width: 420px) {
  .cal-dev-field-grid {
    grid-template-columns: 1fr;
  }
}
.cal-dev-input {
  width: 100%;
  max-width: 100%;
  box-sizing: border-box;
  min-height: var(--popup-control-h, 30px);
  height: var(--popup-control-h, 30px);
  padding: 0 10px;
  border-radius: var(--apple-radius-control);
  border: 1px solid var(--el-hairline);
  background: var(--nc-control-bg);
  color: var(--nc-text);
  font-size: 0.8125rem;
  line-height: 1.35;
  outline: none;
  transition: background var(--duration-instant) var(--ease-standard),
    border-color var(--duration-instant) var(--ease-standard),
    box-shadow var(--duration-instant) var(--ease-standard);
}
.cal-dev-input::placeholder {
  color: var(--nc-text-faint);
}
.cal-dev-input:hover:not(:focus) {
  background: var(--nc-control-bg-hover);
  border-color: var(--nc-glass-border-strong);
}
.cal-dev-input:focus {
  border-color: var(--el-ink);
  box-shadow: 0 0 0 2px var(--nc-accent-soft);
  background: var(--nc-menu-bg);
}
.cal-dev-textarea {
  min-height: 4rem;
  height: auto;
  resize: vertical;
  font-family: inherit;
  line-height: 1.45;
  padding: 8px 10px;
}

/* Buttons */
.cal-dev-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 8px;
  margin-top: 0;
  padding-top: 4px;
  width: 100%;
}
.cal-dev-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-height: var(--popup-control-h, 30px);
  height: var(--popup-control-h, 30px);
  padding: 0 12px;
  border-radius: var(--apple-radius-pill);
  border: none;
  background: var(--nc-fill-tertiary);
  color: var(--nc-text-secondary);
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  box-sizing: border-box;
  transition: background var(--duration-instant) var(--ease-standard),
    color var(--duration-instant) var(--ease-standard);
}
.cal-dev-btn:hover:not(:disabled) {
  background: var(--nc-fill-secondary);
  color: var(--nc-text);
}
.cal-dev-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}
.cal-dev-btn--primary {
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
  border: none;
  flex: 1 1 auto;
  min-width: 0;
}
.cal-dev-btn--primary:hover:not(:disabled) {
  background: color-mix(in srgb, var(--nc-primary-btn-bg) 90%, transparent);
  color: var(--nc-primary-btn-text);
  border-color: transparent;
}

/* Status footer — same padding as panel foot */
.cal-dev-feedback {
  flex-shrink: 0;
  border-top: none;
  padding: 6px var(--popup-pad-x, 12px) 8px;
  background: transparent;
  box-sizing: border-box;
}
.cal-dev-feedback-label {
  display: block;
  font-size: 0.75rem;
  font-weight: 600;
  letter-spacing: 0.96px;
  text-transform: uppercase;
  margin: 0 0 var(--sp-1);
  color: var(--nc-text-muted);
  opacity: 1;
}
.cal-dev-feedback-text {
  margin: 0;
  font-size: 0.75rem;
  line-height: 1.45;
  white-space: pre-wrap;
  word-break: break-word;
  font-family: var(--cal-mono);
}
.cal-dev-feedback--ok {
  color: var(--nc-success);
}
.cal-dev-feedback--error {
  color: var(--nc-error);
}

/* Lists */
.cal-dev-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: var(--sp-2);
  max-height: 14rem;
  overflow-y: auto;
  overscroll-behavior: contain;
}
.cal-dev-list-item,
.cal-dev-list-empty {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--sp-2);
  margin: 0;
  padding: var(--sp-3);
  border-radius: var(--apple-radius-control);
  border: 1px solid var(--nc-glass-border);
  background: var(--nc-control-bg);
  font-size: 0.75rem;
  line-height: 1.4;
  color: var(--nc-text-secondary);
  word-break: break-word;
  box-sizing: border-box;
}
.cal-dev-list-empty {
  justify-content: center;
  text-align: center;
  color: var(--nc-text-muted);
  font-style: italic;
  background: rgba(255, 255, 255, 0.02);
}
.cal-dev-list-item code,
.cal-dev-list-item .cal-dev-code {
  font-family: var(--cal-mono);
  font-size: 0.6875rem;
  color: var(--nc-text);
}
.cal-dev-link {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  margin: 0;
  min-height: 1.5rem;
  padding: 0 var(--sp-2);
  border-radius: 6px;
  border: 1px solid transparent;
  background: var(--nc-fill-secondary);
  color: var(--nc-link);
  font-size: 0.6875rem;
  font-weight: 600;
  cursor: pointer;
  transition: background var(--duration-instant) var(--ease-standard);
}
.cal-dev-link:hover {
  background: color-mix(in srgb, var(--nc-link) 15%, transparent);
}
.cal-dev-check {
  display: flex;
  align-items: center;
  gap: var(--sp-2);
  min-height: 2.25rem;
  margin: 0;
  font-size: 0.8125rem;
  color: var(--nc-text-secondary);
  cursor: pointer;
}
.cal-dev-check input {
  width: 1rem;
  height: 1rem;
  flex-shrink: 0;
  accent-color: var(--nc-text);
}
.cal-dev-file {
  width: 100%;
  box-sizing: border-box;
  min-height: 2.25rem;
  padding: var(--sp-2) 0;
  font-size: 0.75rem;
  color: var(--nc-text-muted);
}

/* Light theme — inherits token overrides from .cal-nc--light */
.cal-nc--light .cal-dev-shell,
.cal-nc--light .cal-dev-pane,
.cal-nc--light .cal-dev-pane-scroll {
  background: var(--nc-canvas);
}
.cal-nc--light .cal-dev-meta,
.cal-nc--light .cal-dev-tabs,
.cal-nc--light .cal-dev-actions-nav {
  background: transparent;
  border-color: var(--popup-hairline, #2e2e2e);
}

@media (max-width: 767px) {
  .cal-dev-split {
    flex-direction: column;
  }
  .cal-dev-actions-nav {
    width: 100%;
    flex-direction: row;
    overflow-x: auto;
    border-right: none;
    border-bottom: 1px solid var(--nc-separator);
    padding: var(--sp-2);
    gap: var(--sp-1);
  }
  .cal-dev-action-item {
    flex: 0 0 auto;
    width: auto;
    min-width: 4.5rem;
    justify-content: center;
    text-align: center;
    font-size: 0.75rem;
    padding: var(--sp-2);
  }
  .cal-dev-pane-scroll {
    padding: var(--sp-4) var(--sp-3);
  }
  .cal-dev-feedback {
    padding: var(--sp-3);
  }
  .cal-dev-field-grid {
    grid-template-columns: 1fr;
  }
}
@media (max-width: 420px) {
  .cal-tools-panel {
    width: min(100vw - 0.75rem, 28rem) !important;
  }
  .cal-dev-tabs {
    padding: var(--sp-2);
  }
  .cal-dev-tab {
    font-size: 0.75rem;
    min-height: 2.5rem;
  }
}

.cal-settings-body {
  flex: 1 1 auto;
  min-height: 0;
  min-width: 0;
  display: flex;
  overflow: hidden;
  box-sizing: border-box;
}
.cal-settings-nav {
  width: 8.5rem;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
  padding: 16px 10px;
  border-right: 1px solid var(--popup-hairline, #2e2e2e);
  background: transparent;
  box-sizing: border-box;
  overflow-y: auto;
  overscroll-behavior: contain;
}
.cal-settings-nav-btn {
  display: flex;
  align-items: center;
  justify-content: flex-start;
  width: 100%;
  min-height: 38px;
  padding: 9px 12px;
  border: none;
  border-radius: 8px;
  background: transparent;
  font-family: var(--el-font-body);
  font-size: 12.5px;
  font-weight: 500;
  letter-spacing: 0;
  text-transform: none;
  color: var(--popup-ink-muted, #9e9e9e);
  text-align: left;
  cursor: pointer;
  box-sizing: border-box;
  transition: background 100ms ease, color 100ms ease;
}
.cal-settings-nav-btn:hover {
  background: var(--popup-fill);
  color: var(--popup-ink, #fff);
}
.cal-settings-nav-btn--active {
  background: var(--popup-fill);
  color: var(--popup-ink);
  font-weight: 600;
  box-shadow: 0 0 0 1px var(--popup-hairline);
}
.cal-nc--dark .cal-settings-nav-btn--active {
  background: #201d1b;
  color: var(--nc-text);
  box-shadow: 0 0 0 1px #292524;
}
.cal-settings-scroll {
  flex: 1 1 auto;
  min-height: 0;
  min-width: 0;
  overflow-y: auto;
  overflow-x: hidden;
  overscroll-behavior: contain;
  padding: 12px 16px 20px;
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.cal-settings-section {
  padding: 0;
  border-radius: 0;
  background: transparent;
  box-sizing: border-box;
}
.cal-nc--dark .cal-settings-section {
  background: transparent;
}
.cal-settings-section + .cal-settings-section {
  margin-top: 20px;
  padding-top: 16px;
  border-top: 1px solid var(--popup-hairline, #2e2e2e);
}
.cal-settings-section:first-child {
  margin-top: 0;
}
.cal-settings-section-title {
  font-family: var(--el-font-display);
  font-size: 17px;
  font-weight: 600;
  letter-spacing: -0.374px;
  text-transform: none;
  color: var(--popup-ink, #ffffff);
  margin: 0 0 16px;
  line-height: 1.25;
}
/* Card-based sections — settings tabs */
.cal-settings-card {
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  box-sizing: border-box;
  padding: 16px;
  border-radius: 12px;
  border: 1px solid var(--popup-hairline);
  background: color-mix(in srgb, var(--popup-surface) 55%, var(--popup-fill));
}
.cal-nc--dark .cal-settings-card {
  background: #201d1b;
  border-color: #2c2926;
}
.cal-nc--light .cal-settings-card {
  background: #faf9f8;
  border-color: #e7e5e4;
}
.cal-settings-card--danger {
  border-color: rgba(224, 86, 79, 0.4);
  background: color-mix(in srgb, rgba(224, 86, 79, 0.06), var(--popup-surface));
}
.cal-settings-card-title {
  display: flex;
  align-items: center;
  gap: 8px;
  margin: 0 0 12px;
  font-family: var(--el-font-display);
  font-size: 15px;
  font-weight: 600;
  letter-spacing: -0.2px;
  text-transform: none;
  color: var(--popup-ink, #fff);
  line-height: 1.3;
}
.cal-settings-card--danger .cal-settings-card-title {
  color: #e0564f;
}
.cal-settings-card-body {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
.cal-settings-section-body {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.cal-settings-field {
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 0;
}
.cal-settings-label {
  font-family: var(--el-font-body);
  font-size: 13px;
  font-weight: 500;
  letter-spacing: 0;
  text-transform: none;
  color: var(--popup-ink, #000);
  line-height: 1.3;
}
.cal-settings-hint {
  font-family: var(--el-font-body);
  font-size: 12px;
  font-weight: 400;
  color: var(--popup-ink-muted, #888);
  line-height: 1.4;
  margin: 0;
}
/* Shared form control — inputs + native selects */
.cal-settings-input {
  width: 100%;
  box-sizing: border-box;
  min-height: 40px;
  height: 40px;
  border: none;
  border-radius: 8px;
  padding: 0 14px;
  font-family: var(--el-font-body);
  font-size: 14px;
  font-weight: 400;
  line-height: 1.3;
  letter-spacing: 0;
  background: #ffffff;
  color: var(--popup-ink);
  outline: none;
  box-shadow: 0 0 0 1px var(--popup-hairline);
  transition: box-shadow 120ms ease, background 120ms ease;
  max-width: 100%;
  -webkit-appearance: none;
  appearance: none;
}
.cal-nc--light .cal-settings-input {
  background: #ffffff;
  color: var(--popup-ink);
  box-shadow: 0 0 0 1px var(--popup-hairline);
}
.cal-nc--dark .cal-settings-input {
  background: var(--nc-control-bg);
  color: var(--nc-text);
  box-shadow: 0 0 0 1px var(--nc-glass-border);
}
/* Native select */
select.cal-settings-input,
select.cal-settings-select {
  height: 40px;
  min-height: 40px;
  line-height: normal;
  padding: 0 40px 0 14px;
  color: var(--popup-ink);
  font-weight: 500;
  letter-spacing: 0;
  text-transform: none;
  font-size: 13px;
  border-radius: 8px;
  background-color: #ffffff;
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='16' height='16' viewBox='0 0 16 16' fill='none'%3E%3Cpath d='M4 6.5L8 10.5L12 6.5' stroke='%236c6a64' stroke-width='1.5' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
  background-repeat: no-repeat;
  background-position: right 14px center;
  background-size: 16px;
  cursor: pointer;
  text-overflow: ellipsis;
  white-space: nowrap;
  overflow: hidden;
  box-shadow: 0 0 0 1px #e6dfd8;
  border: none;
}
.cal-nc--light select.cal-settings-input,
.cal-nc--light select.cal-settings-select {
  color: #141413;
  background-color: #ffffff;
  box-shadow: 0 0 0 1px #e6dfd8;
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='16' height='16' viewBox='0 0 16 16' fill='none'%3E%3Cpath d='M4 6.5L8 10.5L12 6.5' stroke='%236c6a64' stroke-width='1.5' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
}
.cal-nc--dark select.cal-settings-input,
.cal-nc--dark select.cal-settings-select {
  color: var(--nc-text);
  background-color: var(--nc-control-bg);
  box-shadow: 0 0 0 1px var(--nc-glass-border);
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='16' height='16' viewBox='0 0 16 16' fill='none'%3E%3Cpath d='M4 6.5L8 10.5L12 6.5' stroke='%23a8a29e' stroke-width='1.5' stroke-linecap='round' stroke-linejoin='round'/%3E%3C/svg%3E");
}
select.cal-settings-input option,
select.cal-settings-select option {
  color: #141413;
  background: #ffffff;
  font-weight: 400;
  text-transform: none;
  letter-spacing: 0;
  padding: 8px;
}
.cal-nc--light select.cal-settings-input option,
.cal-nc--light select.cal-settings-select option {
  color: #141413;
  background: #ffffff;
}
textarea.cal-settings-input {
  height: auto;
  min-height: 80px;
  padding: 10px 12px;
  line-height: 1.45;
  resize: vertical;
  font-weight: 400;
  border-radius: 8px;
}
.cal-settings-input:hover {
  background: var(--nc-control-bg-hover);
}
.cal-settings-input:hover:not(:focus) {
  background: var(--nc-control-bg-hover);
}
select.cal-settings-input:hover,
select.cal-settings-select:hover {
  background-color: var(--nc-control-bg-hover);
}
.cal-nc--dark .cal-settings-input:hover,
.cal-nc--dark select.cal-settings-input:hover,
.cal-nc--dark select.cal-settings-select:hover {
  background-color: #252320;
}
.cal-settings-input:focus {
  box-shadow: 0 0 0 2px rgba(204, 120, 92, 0.2);
  background: #ffffff;
  outline: none;
}
select.cal-settings-input:focus,
select.cal-settings-select:focus {
  box-shadow: 0 0 0 2px rgba(204, 120, 92, 0.2);
  background-color: #ffffff;
  outline: none;
}
.cal-nc--light .cal-settings-input:focus,
.cal-nc--light select.cal-settings-input:focus,
.cal-nc--light select.cal-settings-select:focus {
  box-shadow: 0 0 0 2px rgba(204, 120, 92, 0.2);
  background: #ffffff;
  background-color: #ffffff;
  outline: none;
}
.cal-nc--dark .cal-settings-input:focus,
.cal-nc--dark select.cal-settings-input:focus,
.cal-nc--dark select.cal-settings-select:focus {
  box-shadow: 0 0 0 2px rgba(204, 120, 92, 0.3);
  background: #1f1e1b;
  background-color: #1f1e1b;
  outline: none;
}
textarea.cal-settings-input:focus {
  padding: 10px 12px;
}
/* ── Account management (profile / security / MFA / sessions / danger) ── */
.cal-account-avatar-row {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}
.cal-account-avatar {
  width: 48px;
  height: 48px;
  border-radius: 50%;
  flex-shrink: 0;
  object-fit: cover;
  box-sizing: border-box;
}
.cal-account-avatar--img {
  display: block;
}
.cal-account-avatar--fallback {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-family: var(--el-font-display);
  font-size: 18px;
  font-weight: 600;
  color: #fff;
  background: #1d1c19;
  box-shadow: 0 0 0 1px var(--nc-glass-border);
  text-transform: uppercase;
}
.cal-account-email {
  display: flex;
  align-items: center;
  gap: 8px;
  font-family: var(--el-font-body);
  font-size: 13px;
  color: var(--popup-ink-muted, #888);
  word-break: break-all;
}
.cal-account-verified {
  display: inline-flex;
  align-items: center;
  padding: 2px 8px;
  border-radius: 999px;
  font-family: var(--el-font-body);
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0;
  text-transform: none;
  color: #3a7d44;
  background: rgba(58, 125, 68, 0.12);
  box-shadow: 0 0 0 1px rgba(58, 125, 68, 0.35);
  white-space: nowrap;
}
.cal-account-actions {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
  align-items: center;
}
.cal-account-error {
  font-family: var(--el-font-body);
  font-size: 12px;
  font-weight: 400;
  color: #e0564f;
  margin: 0;
  line-height: 1.4;
}
.cal-account-codes {
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.cal-account-codes-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(108px, 1fr));
  gap: 8px;
}
.cal-account-codes-grid code,
.cal-account-secret {
  font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
  font-size: 12.5px;
  color: var(--popup-ink);
  background: var(--nc-fill-tertiary);
  border: 1px solid var(--nc-glass-border);
  border-radius: 8px;
  padding: 8px 10px;
  box-sizing: border-box;
  word-break: break-all;
  display: inline-block;
}
.cal-account-secret {
  width: 100%;
}
.cal-account-qr {
  width: 168px;
  height: 168px;
  border-radius: 8px;
  box-shadow: 0 0 0 1px var(--nc-glass-border);
  background: #ffffff;
  display: block;
}
.cal-account-session {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
  padding: 12px 0;
  border-top: 1px solid var(--popup-hairline);
  flex-wrap: wrap;
}
.cal-account-session:first-of-type {
  border-top: none;
  padding-top: 0;
}
.cal-account-session-meta {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}
.cal-account-session-meta .cal-settings-label {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}
.cal-account-session-confirm {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.cal-settings-section-body .cal-nc-btn--danger,
.cal-settings-card-body .cal-nc-btn--danger {
  color: #e0564f;
  border-color: rgba(224, 86, 79, 0.4);
}
.cal-settings-section-body .cal-nc-btn--danger:hover:not(:disabled),
.cal-settings-card-body .cal-nc-btn--danger:hover:not(:disabled) {
  background: rgba(224, 86, 79, 0.12);
}
.cal-settings-section-body .cal-nc-btn--danger:disabled,
.cal-settings-card-body .cal-nc-btn--danger:disabled {
  opacity: 0.5;
}
.cal-settings-section-body .cal-nc-btn:disabled,
.cal-settings-card-body .cal-nc-btn:disabled {
  cursor: not-allowed;
  opacity: 0.55;
}
.cal-settings-section-body .cal-nc-btn,
.cal-settings-card-body .cal-nc-btn {
  cursor: pointer;
}
.cal-settings-cal-dot {
  width: 10px;
  height: 10px;
  border-radius: 999px;
  flex-shrink: 0;
  box-shadow: 0 0 0 1px rgba(0, 0, 0, 0.12);
  display: inline-block;
}
.cal-settings-btn-block {
  width: 100%;
}
.cal-settings-segment {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  padding: 4px;
  border-radius: 8px;
  background: var(--nc-fill-tertiary);
  border: 1px solid var(--nc-glass-border);
  box-sizing: border-box;
  width: 100%;
  min-width: 0;
}
.cal-nc--dark .cal-settings-segment {
  background: #1f1e1b;
  border: 1px solid #2e2e2e;
}
.cal-settings-segment-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex: 1 1 auto;
  min-width: 2.5rem;
  min-height: 32px;
  padding: 6px 12px;
  border: none;
  border-radius: 6px;
  background: transparent;
  font-family: var(--el-font-body);
  font-size: 12px;
  font-weight: 500;
  color: #6c6a64;
  cursor: pointer;
  box-sizing: border-box;
  text-align: center;
  transition: background 100ms ease, color 100ms ease, box-shadow 100ms ease;
  box-shadow: none;
}
.cal-settings-segment-btn:hover {
  color: var(--nc-text);
  background: var(--nc-fill-secondary);
}
.cal-settings-segment-btn--active {
  background: var(--nc-canvas-elevated);
  color: var(--nc-text);
  font-weight: 500;
  box-shadow: var(--cal-shadow-sm);
}
.cal-nc--dark .cal-settings-segment-btn {
  color: var(--nc-text-muted);
}
.cal-nc--dark .cal-settings-segment-btn:hover {
  color: var(--nc-text);
  background: var(--nc-fill-tertiary);
}
.cal-nc--dark .cal-settings-segment-btn--active {
  background: var(--nc-canvas-elevated);
  color: var(--nc-text);
  box-shadow: none;
}

.cal-settings-toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  width: 100%;
  margin: 0;
  padding: 2px 0;
  border: none;
  border-bottom: none;
  border-radius: 0;
  background: transparent;
  text-align: left;
  cursor: pointer;
  transition: opacity 100ms ease;
  box-sizing: border-box;
  min-height: 30px;
}
.cal-settings-toggle-row:last-child {
  border-bottom: none;
}
.cal-settings-toggle-row:hover {
  background: transparent;
  opacity: 0.92;
}
.cal-settings-toggle-row:focus-visible {
  outline: 2px solid var(--nc-glass-border-strong);
  outline-offset: 2px;
  border-radius: 8px;
}
.cal-settings-toggle-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
  flex: 1;
}
.cal-settings-switch {
  position: relative;
  flex-shrink: 0;
  width: 36px;
  height: 20px;
  padding: 2px;
  border-radius: 999px;
  background: var(--nc-switch-off);
  transition: background 200ms cubic-bezier(0.16, 1, 0.3, 1);
}
.cal-settings-switch--on {
  background: var(--nc-primary-btn-bg);
}
.cal-settings-switch-knob {
  display: block;
  width: 16px;
  height: 16px;
  border-radius: 999px;
  background: #ffffff;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.15);
  transition: transform 200ms cubic-bezier(0.16, 1, 0.3, 1);
}
.cal-settings-switch--on .cal-settings-switch-knob {
  transform: translateX(16px);
  background: #ffffff;
}
.cal-nc--light .cal-settings-nav-btn--active {
  color: #141413;
  background: #f0efed;
  box-shadow: 0 0 0 1px #e7e5e4;
}
.cal-nc--light .cal-settings-segment {
  background: var(--nc-fill-tertiary, #1a1a1a);
  border: none;
}
.cal-nc--light .cal-settings-switch-knob {
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.18);
}
.cal-nc-main {
  flex: 1 1 0%;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  position: relative;
  overflow: hidden;
  background: transparent;
}
.cal-nc-chrome {
  flex: 0 0 auto;
  display: flex;
  flex-direction: column;
  flex-shrink: 0;
  position: relative;
  z-index: var(--z-chrome);
}
.cal-nc-body {
  flex: 1 1 0%;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  position: relative;
  z-index: var(--z-surface);
}
.cal-nc-topbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--sp-3);
  min-height: var(--topbar-h);
  height: auto;
  padding: 6px 12px;
  border-bottom: 1px solid var(--nc-glass-border);
  background: var(--nc-canvas);
  flex-shrink: 0;
  position: relative;
  box-sizing: border-box;
  isolation: isolate;
  box-shadow: none;
}
.cal-nc-topbar-left {
  display: flex;
  align-items: center;
  gap: var(--sp-2);
  min-width: 0;
  flex: 0 1 auto;
}
.cal-nc-topbar-title {
  font-family: var(--el-font-display);
  font-size: 1.15rem;
  font-weight: 300;
  letter-spacing: 0;
  line-height: 1.2;
  color: var(--nc-text);
  margin: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.cal-nc-topbar-center {
  display: flex;
  align-items: center;
  gap: var(--sp-2);
  flex: 0 1 auto;
}
.cal-nc-topbar-nav {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  min-height: 30px;
  height: auto;
  padding: 2px;
  border-radius: var(--apple-radius-pill);
  border: 1px solid var(--nc-glass-border);
  background: var(--nc-fill-secondary);
  box-sizing: border-box;
}
.cal-nc-topbar-icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: var(--topbar-control);
  height: var(--topbar-control);
  aspect-ratio: 1;
  padding: 0;
  border: none;
  border-radius: var(--apple-radius-pill);
  background: transparent;
  color: var(--nc-text-muted);
  cursor: pointer;
  flex-shrink: 0;
  transition: background var(--duration-instant) var(--ease-standard),
    color var(--duration-instant) var(--ease-standard);
}
.cal-nc-topbar-icon-btn:hover:not(:disabled) {
  background: var(--nc-glass-fill-hover);
  color: var(--nc-text);
}
.cal-nc-topbar-icon-btn--muted {
  color: var(--nc-text-faint);
}
.cal-nc-topbar-icon-btn--active {
  background: var(--nc-glass-fill-active);
  color: var(--nc-text);
}
.cal-nc-topbar-chip {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: var(--sp-1);
  min-height: 30px;
  height: auto;
  padding: 0 14px;
  border-radius: var(--apple-radius-pill);
  border: 1px solid var(--nc-glass-border);
  background: var(--nc-glass-fill);
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0.96px;
  text-transform: uppercase;
  color: var(--nc-text);
  cursor: pointer;
  white-space: nowrap;
  transition: background 100ms ease, color 100ms ease, border-color 100ms ease;
}
.cal-nc-topbar-chip:hover:not(:disabled) {
  background: var(--nc-glass-fill-hover);
  border-color: var(--nc-glass-border-strong);
}
.cal-nc-topbar-chip--open {
  background: var(--nc-fill-secondary);
  border-color: var(--nc-glass-border-strong);
}
.cal-nc-topbar-chip-label {
  min-width: 2.25rem;
  text-align: left;
}
/* Live status chip — same shell as view chips; non-interactive indicator */
.cal-nc-topbar-chip--live {
  cursor: default;
  pointer-events: none;
  gap: var(--sp-2);
  color: var(--nc-text-secondary);
  border-color: transparent;
}
.cal-nc-topbar-chip--live .cal-nc-topbar-chip-label {
  min-width: 0;
}
.cal-nc-live-dot {
  width: 0.4rem;
  height: 0.4rem;
  border-radius: 999px;
  background: var(--nc-success);
  box-shadow: 0 0 0 2px var(--nc-success-soft);
  flex-shrink: 0;
}
.cal-nc-topbar-chip-chevron {
  opacity: 0.55;
  transition: transform var(--duration-standard) var(--ease-standard);
}
.cal-nc-topbar-chip--open .cal-nc-topbar-chip-chevron {
  transform: rotate(180deg);
  opacity: 0.85;
}
.cal-nc-topbar-btn-white {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  height: auto;
  min-height: 34px;
  padding: 7px 18px;
  border: none;
  border-radius: var(--apple-radius-pill);
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
  font-family: var(--el-font-body);
  font-size: 14px;
  font-weight: 500;
  letter-spacing: 0;
  text-transform: none;
  line-height: 1;
  cursor: pointer;
  flex-shrink: 0;
  white-space: nowrap;
  box-shadow: none;
  transition: background 150ms ease;
}
.cal-nc-topbar-btn-white:hover:not(:disabled) {
  background: var(--nc-primary-btn-hover);
  color: var(--nc-primary-btn-hover-text);
  opacity: 1;
  box-shadow: none;
}
.cal-nc-topbar-btn-white:active:not(:disabled) {
  transform: none;
  background: var(--nc-primary-btn-hover);
}
.cal-nc-topbar-btn-white--sm {
  flex-shrink: 0;
  min-height: 32px;
  padding: 8px 18px;
  font-size: 13px;
  font-weight: 500;
  border-radius: var(--apple-radius-pill);
  background: #ffffff;
  color: #000000;
  border: 1px solid var(--nc-glass-border);
  transition: background 150ms ease, border-color 150ms ease;
}
.cal-nc-topbar-btn-white--sm:hover:not(:disabled) {
  background: #f0efed;
  border-color: var(--nc-glass-border-strong);
}
.cal-nc-topbar-btn-white-label {
  white-space: nowrap;
}
.cal-nc-topbar-actions {
  display: flex;
  align-items: center;
  gap: var(--sp-2);
  flex-shrink: 0;
  overflow: visible;
}
.cal-nc-topbar-actions-divider {
  width: 1px;
  height: 1.25rem;
  background: var(--nc-glass-border);
  flex-shrink: 0;
  margin: 0 var(--sp-1);
}

/* ── View dropdown — pill trigger + white elevated menu ── */
.cal-nc-view-dropdown {
  position: relative;
  flex-shrink: 0;
}
.cal-nc-view-dropdown-dismiss {
  position: fixed;
  inset: 0;
  z-index: var(--z-dropdown-backdrop);
  border: none;
  padding: 0;
  background: rgba(12, 10, 9, 0.12);
  backdrop-filter: blur(2px);
  -webkit-backdrop-filter: blur(2px);
  cursor: default;
  animation: cal-dropdown-dismiss-in 120ms ease both;
}
@keyframes cal-dropdown-dismiss-in {
  from { opacity: 0; }
  to { opacity: 1; }
}
.cal-nc-view-dropdown-menu {
  position: absolute;
  top: calc(100% + 6px);
  left: 50%;
  transform: translateX(-50%);
  z-index: var(--z-dropdown);
  min-width: 10rem;
  max-width: min(16rem, calc(100vw - 1.5rem));
  padding: 6px;
  border-radius: 12px;
  border: 1px solid var(--popup-hairline);
  background: var(--nc-menu-bg);
  box-shadow: var(--cal-shadow-md);
  animation: cal-dropdown-in 140ms ease both;
  box-sizing: border-box;
}
.cal-nc-view-dropdown-head {
  padding: 6px 10px 8px;
  margin: 0 0 2px;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.96px;
  text-transform: uppercase;
  color: var(--nc-text-muted);
  user-select: none;
  border-bottom: 1px solid var(--popup-hairline);
}
@keyframes cal-dropdown-in {
  from { opacity: 0; transform: translateX(-50%) translateY(-4px); }
  to { opacity: 1; transform: translateX(-50%) translateY(0); }
}
.cal-nc-view-dropdown-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  width: 100%;
  min-height: 34px;
  padding: 8px 12px;
  border: none;
  border-radius: 8px;
  background: transparent;
  font-family: var(--el-font-body);
  font-size: 13px;
  font-weight: 400;
  letter-spacing: 0;
  text-transform: none;
  color: var(--nc-text-secondary);
  text-align: left;
  cursor: pointer;
  box-sizing: border-box;
  transition: background 80ms ease, color 80ms ease;
}
.cal-nc-view-dropdown-item:hover {
  background: var(--nc-fill-tertiary);
  color: var(--nc-text);
}
.cal-nc-view-dropdown-item--active {
  color: var(--nc-accent);
  font-weight: 500;
  background: var(--nc-fill-tertiary);
}
.cal-nc-view-dropdown-check {
  color: var(--nc-accent);
  flex-shrink: 0;
  width: 0.875rem;
  height: 0.875rem;
}
.cal-nc-view-dropdown-sub {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 4px;
  margin: 2px 0;
  border-radius: 8px;
  background: var(--nc-glass-fill);
}
.cal-nc-view-dropdown-sub-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  width: 100%;
  min-height: 30px;
  padding: 6px 10px;
  border: none;
  border-radius: 6px;
  background: transparent;
  font-family: var(--el-font-body);
  font-size: 12px;
  font-weight: 400;
  letter-spacing: 0;
  text-transform: none;
  color: var(--nc-text-secondary);
  text-align: left;
  cursor: pointer;
  box-sizing: border-box;
  transition: background 80ms ease, color 80ms ease;
}
.cal-nc-view-dropdown-sub-item:hover {
  background: var(--nc-glass-fill-hover);
  color: var(--nc-text);
}
.cal-nc-view-dropdown-sub-item--active {
  color: var(--nc-accent);
  font-weight: 500;
  background: var(--nc-glass-fill-hover);
}

/* ── Account switcher (Google-style one-click multi-account) ── */
.cal-account-menu-root {
  position: relative;
  flex-shrink: 0;
}
.cal-account-menu-trigger {
  width: 30px;
  height: 30px;
  padding: 0;
  border: none;
  border-radius: 999px;
  background: transparent;
  cursor: pointer;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  color: var(--nc-text-secondary);
  transition: box-shadow 80ms ease, transform 80ms ease;
  box-sizing: border-box;
}
.cal-account-menu-trigger:hover {
  box-shadow: 0 0 0 2px var(--nc-glass-border-strong);
}
.cal-account-menu-trigger--open {
  box-shadow: 0 0 0 2px var(--nc-accent);
}
.cal-account-menu-trigger-initial {
  font-family: var(--el-font-body);
  font-size: 12px;
  font-weight: 600;
  letter-spacing: 0;
  color: var(--nc-text);
  background: var(--nc-fill-tertiary);
  width: 100%;
  height: 100%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: 999px;
}
.cal-account-menu-trigger-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  border-radius: 999px;
  display: block;
}
.cal-account-menu-dismiss {
  position: fixed;
  inset: 0;
  z-index: var(--z-dropdown-backdrop);
  border: none;
  padding: 0;
  background: rgba(12, 10, 9, 0.12);
  backdrop-filter: blur(2px);
  -webkit-backdrop-filter: blur(2px);
  cursor: default;
  animation: cal-dropdown-dismiss-in 120ms ease both;
}
.cal-account-menu-panel {
  position: absolute;
  top: calc(100% + 6px);
  right: 0;
  z-index: var(--z-dropdown);
  width: 15.5rem;
  max-width: calc(100vw - 1.5rem);
  padding: 6px;
  border-radius: 12px;
  border: 1px solid var(--popup-hairline);
  background: var(--nc-menu-bg);
  box-shadow: var(--cal-shadow-md);
  animation: cal-account-menu-in 140ms ease both;
  box-sizing: border-box;
}
@keyframes cal-account-menu-in {
  from { opacity: 0; transform: translateY(-4px); }
  to { opacity: 1; transform: translateY(0); }
}
.cal-account-menu-head {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  margin: 0 0 2px;
}
.cal-account-menu-avatar {
  position: relative;
  width: 34px;
  height: 34px;
  flex-shrink: 0;
  border-radius: 999px;
  object-fit: cover;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  background: var(--nc-fill-tertiary);
  color: var(--nc-text);
  font-family: var(--el-font-body);
  font-size: 13px;
  font-weight: 600;
  letter-spacing: 0;
}
.cal-account-menu-avatar--sm {
  width: 26px;
  height: 26px;
  font-size: 11px;
}
.cal-account-menu-avatar-img {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: cover;
}
.cal-account-menu-avatar-initial {
  z-index: 1;
}
.cal-account-menu-head-text {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
}
.cal-account-menu-name {
  font-family: var(--el-font-body);
  font-size: 13px;
  font-weight: 600;
  letter-spacing: 0;
  color: var(--nc-text);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.cal-account-menu-email {
  font-family: var(--el-font-body);
  font-size: 12px;
  font-weight: 400;
  letter-spacing: 0;
  color: var(--nc-text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.cal-account-menu-divider {
  height: 1px;
  margin: 4px 6px;
  background: var(--popup-hairline);
  flex-shrink: 0;
}
.cal-account-menu-label {
  padding: 6px 10px 4px;
  margin: 0;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.96px;
  text-transform: uppercase;
  color: var(--nc-text-muted);
  user-select: none;
}
.cal-account-menu-row {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  min-height: 38px;
  padding: 6px 10px;
  border: none;
  border-radius: 8px;
  background: transparent;
  font-family: var(--el-font-body);
  text-align: left;
  cursor: pointer;
  box-sizing: border-box;
  transition: background 80ms ease;
}
.cal-account-menu-row:hover {
  background: var(--nc-fill-tertiary);
}
.cal-account-menu-row-text {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
}
.cal-account-menu-row-name {
  font-size: 13px;
  font-weight: 500;
  letter-spacing: 0;
  color: var(--nc-text);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.cal-account-menu-row-email {
  font-size: 12px;
  font-weight: 400;
  letter-spacing: 0;
  color: var(--nc-text-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.cal-account-menu-action {
  display: flex;
  align-items: center;
  gap: 10px;
  width: 100%;
  min-height: 34px;
  padding: 8px 10px;
  border: none;
  border-radius: 8px;
  background: transparent;
  font-family: var(--el-font-body);
  font-size: 13px;
  font-weight: 400;
  letter-spacing: 0;
  color: var(--nc-text-secondary);
  text-align: left;
  cursor: pointer;
  box-sizing: border-box;
  transition: background 80ms ease, color 80ms ease;
}
.cal-account-menu-action:hover {
  background: var(--nc-fill-tertiary);
  color: var(--nc-text);
}
.cal-account-menu-action--danger {
  color: var(--nc-danger, #b3261e);
}
.cal-account-menu-action--danger:hover {
  background: color-mix(in srgb, var(--nc-danger, #b3261e) 10%, transparent);
  color: var(--nc-danger, #b3261e);
}
.cal-account-menu-action-icon {
  width: 1rem;
  height: 1rem;
  flex-shrink: 0;
  color: var(--nc-text-muted);
}
.cal-account-menu-action--danger .cal-account-menu-action-icon {
  color: inherit;
}
.cal-account-menu-trigger:focus-visible,
.cal-account-menu-row:focus-visible,
.cal-account-menu-action:focus-visible {
  outline: 2px solid var(--nc-glass-border-strong);
  outline-offset: 2px;
}

.cal-nc-alert-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  flex-shrink: 0;
  padding: 6px 10px;
  border-bottom: none;
  background: transparent;
  font-size: 0.75rem;
  color: var(--nc-text-secondary);
}
.cal-nc-alert-bar-text {
  margin: 0;
  flex: 1;
  min-width: 0;
}
.cal-nc-alert-bar-btn {
  flex-shrink: 0;
}
.cal-nc-timeline-body {
  position: relative;
  z-index: var(--z-timeline-grid);
}
.cal-nc-btn:focus-visible,
.cal-nc-topbar-icon-btn:focus-visible,
.cal-nc-topbar-chip:focus-visible,
.cal-nc-topbar-btn-white:focus-visible,
.cal-nc-view-dropdown-item:focus-visible,
.cal-nav-day:focus-visible,
.cal-settings-nav-btn:focus-visible,
.cal-settings-segment-btn:focus-visible,
.cal-settings-toggle-row:focus-visible,
.cal-popup-close:focus-visible,
.cal-sheet-close:focus-visible {
  outline: 2px solid var(--nc-glass-border-strong);
  outline-offset: 2px;
}
.cal-nc-btn--primary:focus-visible {
  outline: 2px solid var(--nc-primary-btn-bg);
  outline-offset: 2px;
}
.cal-nc-timeline-xscroll,
.cal-nc-timeline-yscroll,
.cal-popup-panel-scroll,
.cal-settings-scroll,
.cal-nc-context-body {
  scrollbar-width: thin;
  scrollbar-color: color-mix(in srgb, var(--nc-text-muted) 45%, transparent) transparent;
}
.cal-settings-head {
  background: transparent;
}
@media (max-width: 900px) {
  .cal-nc-topbar {
    flex-wrap: wrap;
    row-gap: var(--sp-2);
    padding: 6px 10px;
  }
  .cal-nc-topbar-left {
    flex: 1 1 0%;
    min-width: 0;
  }
  .cal-nc-topbar-center {
    order: 3;
    flex: 0 0 100%;
    justify-content: center;
    padding: 2px 0 0;
    border-top: 1px solid var(--nc-glass-border);
    margin-top: var(--sp-1);
    padding-top: var(--sp-2);
  }
  .cal-nc-topbar-nav {
    min-height: 2.5rem;
  }
  .cal-nc-topbar-actions {
    flex: 0 0 auto;
    flex-wrap: nowrap;
  }
  .cal-nc-topbar-btn-white-label { display: none; }
  .cal-nc-topbar-btn-white {
    width: var(--topbar-control);
    padding: 0;
    aspect-ratio: 1;
    min-height: var(--topbar-control);
  }
  .cal-nc-topbar-chip {
    min-height: 2.25rem;
    padding: 0 var(--sp-3);
  }
}
@media (max-width: 767px) {
  .cal-nc-btn,
  .cal-nc-icon-btn,
  .cal-nc-topbar-icon-btn {
    min-height: 2.5rem;
    min-width: 2.5rem;
  }
  .cal-sheet-close,
  .cal-popup-close,
  .cal-popup-panel-head .cal-sheet-close {
    width: 32px;
    height: 32px;
    min-width: 32px;
    min-height: 32px;
  }
  .cal-settings-body {
    flex-direction: column;
  }
  .cal-settings-nav {
    width: 100%;
    flex-direction: row;
    flex-wrap: nowrap;
    overflow-x: auto;
    border-right: none;
    border-bottom: none;
    padding: 6px var(--popup-pad-x, 12px);
    gap: 2px;
  }
  .cal-settings-nav-btn {
    flex: 1 1 auto;
    min-width: 4.25rem;
    justify-content: center;
    text-align: center;
    font-size: 0.6875rem;
    padding: 8px 6px;
  }
  .cal-settings-nav-btn:hover {
    transform: none;
  }
  .cal-settings-scroll {
    padding: var(--popup-pad-y, 12px) var(--popup-pad-x, 14px);
  }
  .cal-nc-context-section {
    padding: 12px var(--popup-pad-x, 14px);
  }
  .cal-nc-context-row {
    flex-wrap: wrap;
  }
  .cal-nc-context-row .cal-nc-context-input--grow {
    flex: 1 1 100%;
  }
  .cal-popup-panel-foot {
    padding: var(--popup-pad-y, 12px) var(--popup-pad-x, 14px);
  }
  .cal-popup-panel-foot .cal-nc-btn {
    flex: 1 1 auto;
    min-width: 0;
  }
  .cal-dev-split {
    flex-direction: column;
  }
  .cal-dev-actions-nav {
    width: 100%;
    flex-direction: row;
    overflow-x: auto;
    border-right: none;
    border-bottom: none;
    padding: 6px var(--popup-pad-x, 12px);
  }
  .cal-dev-action-item {
    flex: 0 0 auto;
    white-space: nowrap;
  }
}
.cal-nc-density {
  display: flex;
  gap: var(--sp-1);
  padding: var(--sp-1);
  border-radius: var(--apple-radius-control);
  background: var(--nc-grid-faint);
}
.cal-nc-density-btn {
  min-width: 1.5rem;
  height: 1.5rem;
  border: none;
  border-radius: var(--apple-radius-control);
  background: transparent;
  font-size: 0.6875rem;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  color: var(--nc-text-muted);
  cursor: pointer;
  transition: background var(--duration-instant) var(--ease-standard),
    color var(--duration-instant) var(--ease-standard);
}
.cal-nc-density-btn:hover,
.cal-nc-density-btn--active {
  background: var(--nc-canvas);
  color: var(--nc-text);
  box-shadow: var(--cal-shadow-sm);
}

.cal-nc-filter-chip {
  display: inline-flex;
  align-items: center;
  gap: var(--sp-1);
  padding: var(--sp-1) var(--sp-2);
  border-radius: 999px;
  border: 1px solid var(--nc-grid);
  background: var(--nc-grid-faint);
  font-size: 0.6875rem;
  color: var(--nc-text-secondary);
  cursor: pointer;
}
.cal-nc-filter-chip-x { opacity: 0.6; }
.cal-nc-title {
  font-family: var(--el-font-display);
  font-size: 1.5rem;
  font-weight: 700;
  line-height: 1.15;
  letter-spacing: -0.02em;
  color: var(--nc-text);
  white-space: nowrap;
}
.cal-nc-subtitle {
  font-size: 12px;
  font-weight: 400;
  line-height: 1.3;
  letter-spacing: -0.12px;
  text-transform: none;
  color: var(--nc-text-kicker);
  white-space: nowrap;
}
.cal-nc-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: var(--sp-1);
  min-height: 32px;
  padding: 6px 14px;
  border-radius: var(--apple-radius-pill);
  border: none;
  background: transparent;
  font-family: var(--el-font-body);
  font-size: 13px;
  font-weight: 500;
  letter-spacing: 0;
  line-height: 1;
  color: var(--nc-text);
  cursor: pointer;
  user-select: none;
  transition: background var(--duration-instant) var(--ease-standard),
    color var(--duration-instant) var(--ease-standard),
    border-color var(--duration-instant) var(--ease-standard),
    opacity var(--duration-instant) var(--ease-standard),
    transform var(--duration-instant) var(--ease-standard);
  box-shadow: none;
}
.cal-nc-btn:hover:not(:disabled) {
  background: var(--nc-fill-tertiary);
}
.cal-nc-btn:active:not(:disabled) {
  transform: scale(0.98);
  opacity: 0.88;
}
.cal-nc-btn--primary {
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
  font-weight: 500;
  letter-spacing: 0;
  text-transform: none;
  border: none;
  box-shadow: none;
  min-height: 40px;
  padding: 10px 20px;
  border-radius: 9999px;
}
.cal-nc-btn--primary:hover:not(:disabled) {
  background: var(--nc-primary-btn-hover);
  color: var(--nc-primary-btn-hover-text);
  opacity: 1;
  transform: none;
  box-shadow: none;
}
.cal-nc-btn--primary:active:not(:disabled) {
  background: var(--nc-primary-btn-active);
  opacity: 0.9;
  transform: none;
}
.cal-nc-btn--ghost {
  border: 1px solid var(--nc-glass-border);
  background: transparent;
  color: var(--nc-text-muted);
  padding: 10px 18px;
  min-height: 40px;
  border-radius: 9999px;
  font-weight: 500;
  letter-spacing: 0;
  text-transform: none;
}
.cal-nc-btn--ghost:hover:not(:disabled) {
  background: var(--nc-fill-tertiary);
  border-color: var(--nc-glass-border-strong);
  color: var(--nc-text);
  opacity: 1;
}
.cal-nc-btn--danger {
  color: var(--nc-error);
}
.cal-nc-btn--danger:hover:not(:disabled) {
  background: color-mix(in srgb, var(--nc-error) 12%, transparent);
  color: var(--nc-error);
}
.cal-nc-btn--compact {
  min-height: 1.5rem;
  padding: 0 var(--sp-2);
  font-size: 0.75rem;
}
.cal-nc-btn:disabled { opacity: 0.4; cursor: not-allowed; }
.cal-nc-kbd {
  font-family: var(--cal-mono);
  font-size: 0.625rem;
  font-weight: 600;
  padding: 2px var(--sp-1);
  border-radius: var(--apple-radius-control);
  border: none;
  background: var(--nc-fill-tertiary);
  color: var(--nc-text-muted);
}
.cal-nc-timeline-wrap {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  position: relative;
  z-index: var(--z-surface);
}
.cal-nc-timeline-xscroll {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow-x: auto;
  overflow-y: hidden;
  overscroll-behavior-x: contain;
  -webkit-overflow-scrolling: touch;
}
.cal-nc-timeline {
  min-width: 100%;
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.cal-nc-timeline-yscroll {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overflow-x: hidden;
  overscroll-behavior-y: contain;
  touch-action: pan-x pan-y;
  scroll-behavior: smooth;
  -webkit-overflow-scrolling: touch;
  background: var(--nc-canvas);
}
.cal-nc-timeline-head {
  display: flex;
  flex-shrink: 0;
  z-index: var(--z-timeline-head);
  background: var(--nc-canvas);
  border-bottom: 1px solid var(--nc-glass-border);
  box-shadow: none;
  isolation: isolate;
}
.cal-nc-time-gutter {
  width: 3.25rem;
  flex-shrink: 0;
}
.cal-nc-timeline-head .cal-nc-time-gutter {
  position: sticky;
  left: 0;
  z-index: var(--z-timeline-corner);
  background: var(--nc-canvas);
}
.cal-nc-days-head {
  display: flex;
  flex: 1;
  min-width: 0;
}
.cal-nc-day-head {
  flex: 1 0 var(--cal-day-w, 9rem);
  min-width: var(--cal-day-w, 9rem);
  padding: 10px 4px;
  text-align: center;
  border-right: 0.5px solid var(--nc-separator);
}
.cal-nc-day-head:last-child { border-right: none; }
.cal-nc-day-head--today .cal-nc-day-num {
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
  box-shadow: none;
}
.cal-nc-day-head--today .cal-nc-day-name {
  color: var(--nc-text);
  font-weight: 600;
}
.cal-nc-day-name {
  display: block;
  font-size: 9px;
  font-weight: 500;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--nc-text-muted);
  line-height: 1.2;
  margin-bottom: 2px;
}
.cal-nc-day-num {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 26px;
  height: 26px;
  border-radius: 9999px;
  font-size: 13px;
  font-weight: 500;
  letter-spacing: 0;
  font-variant-numeric: tabular-nums;
  color: var(--nc-text);
  transition: background 80ms ease, box-shadow 80ms ease;
}
.cal-nc-day-head:not(.cal-nc-day-head--today):hover .cal-nc-day-num {
  background: var(--nc-glass-fill-hover);
}
.cal-nc-timeline-body {
  display: flex;
  position: relative;
  background: var(--nc-canvas);
}
.cal-nc-time-axis {
  width: 2.75rem;
  flex-shrink: 0;
  position: sticky;
  left: 0;
  z-index: var(--z-timeline-axis);
  background: var(--nc-canvas);
  box-shadow: none;
  border-right: 1px solid var(--nc-glass-border);
}
.cal-nc-time-label {
  position: absolute;
  right: var(--sp-1);
  font-size: 0.5625rem;
  font-variant-numeric: tabular-nums;
  color: var(--nc-text-muted);
  transform: translateY(-50%);
}
.cal-nc-days-grid {
  display: flex;
  flex: 1;
  position: relative;
  background: var(--nc-canvas);
}
.cal-nc-day-col {
  flex: 1 0 var(--cal-day-w, 9rem);
  min-width: var(--cal-day-w, 9rem);
  position: relative;
  overflow: hidden;
  border-right: 0.5px solid var(--nc-separator);
  background: transparent;
}
.cal-nc-day-col:last-child { border-right: none; }
.cal-nc-day-col--today {
  background: var(--nc-today-wash);
}
.cal-nc-hour-line {
  border-top: 0.5px solid var(--nc-separator);
}
.cal-nc-half-line {
  border-top: 0.5px dashed var(--nc-grid-faint);
}
.cal-nc-slot {
  height: var(--cal-slot-h);
  min-height: var(--cal-slot-h);
  box-sizing: border-box;
  border-bottom: 1px solid var(--nc-grid-faint);
  cursor: pointer;
  transition: background 60ms ease;
}
.cal-nc-slot:hover {
  background: color-mix(in srgb, var(--nc-accent) 5%, var(--nc-grid-faint));
}
.cal-nc-slot--selected {
  background: color-mix(in srgb, var(--nc-accent) 10%, transparent);
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--nc-accent) 18%, transparent);
}
.cal-nc-slot--busy {
  opacity: 0.3;
  pointer-events: none;
}
.cal-nc-events-layer {
  position: absolute;
  inset: 0;
  overflow: visible;
  pointer-events: none;
  z-index: var(--z-timeline-event);
}
.cal-nc-event {
  position: absolute;
  border-radius: 8px;
  padding: var(--sp-1) var(--sp-2) var(--sp-1) var(--sp-3);
  overflow: visible;
  pointer-events: auto;
  z-index: var(--z-timeline-event);
  cursor: grab;
  border: 0.5px solid color-mix(in srgb, var(--event-accent, var(--nc-accent)) 18%, transparent);
  background: var(--event-fill, var(--nc-fill-tertiary));
  box-shadow: 0 1px 3px rgba(20, 20, 19, 0.04);
  transition:
    box-shadow var(--duration-instant) var(--ease-standard),
    border-color var(--duration-instant) var(--ease-standard),
    transform var(--duration-instant) var(--ease-standard);
}
.cal-nc-event::before {
  content: "";
  position: absolute;
  left: 0;
  top: 0;
  bottom: 0;
  width: 3px;
  border-radius: 8px 0 0 8px;
  background: var(--event-accent, var(--nc-accent));
}
.cal-nc-event::after {
  content: none;
}
.cal-nc-event-body {
  position: relative;
  z-index: 1;
  overflow: hidden;
  pointer-events: none;
}
.cal-nc-event:hover {
  border-color: color-mix(in srgb, var(--event-accent, #9e9e9e) 32%, transparent);
  box-shadow: 0 2px 10px color-mix(in srgb, var(--event-accent, #9e9e9e) 12%, transparent);
  z-index: var(--z-timeline-event-hover);
}
.cal-nc-event--selected {
  border-color: color-mix(in srgb, var(--event-accent, #9e9e9e) 40%, transparent);
  box-shadow: 0 0 0 1.5px color-mix(in srgb, var(--event-accent, #9e9e9e) 35%, transparent);
  z-index: var(--z-timeline-event-active);
}
.cal-nc-event--dragging {
  opacity: 0.96;
  cursor: grabbing;
  z-index: var(--z-timeline-event-active);
  transform: scale(1.025) translateY(-2px);
  box-shadow: var(--cal-shadow-lg);
  transition: box-shadow var(--duration-instant) var(--ease-standard),
    transform var(--duration-instant) var(--ease-standard);
}
.cal-nc-event--conflict::before {
  background: repeating-linear-gradient(
    -45deg,
    #e03e3e,
    #e03e3e 3px,
    #ff6b6b 3px,
    #ff6b6b 6px
  );
}
.cal-nc-event--tentative {
  border: 1.5px dashed color-mix(in srgb, var(--event-accent, #9e9e9e) 55%, transparent);
  background: color-mix(in srgb, var(--event-fill, #f0efed) 60%, transparent);
}
.cal-nc-mini-day--range {
  background: color-mix(in srgb, #9e9e9e 18%, transparent);
  color: var(--nc-text);
}
.cal-nc-now-line {
  position: absolute;
  left: 0;
  right: 0;
  height: 2px;
  background: linear-gradient(90deg, transparent 0%, var(--nc-now) 6%, var(--nc-now) 94%, transparent 100%);
  box-shadow: 0 0 14px var(--nc-now-glow), 0 0 4px var(--nc-now-glow);
  z-index: var(--z-timeline-now);
  pointer-events: none;
  animation: cal-now-pulse 4s ease-in-out infinite;
}
.cal-nc-now-line::before {
  content: "";
  position: absolute;
  left: -5px;
  top: -4px;
  width: 10px;
  height: 10px;
  border-radius: 999px;
  background: var(--nc-now);
  box-shadow:
    0 0 0 3px color-mix(in srgb, var(--nc-now) 25%, transparent),
    0 0 12px var(--nc-now-glow);
}
@keyframes cal-now-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.82; }
}
.cal-nc-empty {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--sp-2);
  color: var(--nc-text-muted);
  font-size: 0.875rem;
  opacity: 0.55;
  pointer-events: none;
  animation: cal-empty-in var(--duration-emphasis) var(--ease-entrance);
}
@keyframes cal-empty-in {
  from { opacity: 0; transform: translateY(6px); }
  to { opacity: 0.55; transform: translateY(0); }
}
.cal-nc-event-title {
  display: block;
  position: relative;
  z-index: 1;
  font-size: 0.6875rem;
  font-weight: 500;
  letter-spacing: -0.01em;
  color: var(--event-text, var(--nc-text));
  line-height: 1.2;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.cal-nc-event-time {
  display: block;
  position: relative;
  z-index: 1;
  font-size: 0.5rem;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
  letter-spacing: 0.02em;
  color: color-mix(in srgb, var(--event-text, var(--nc-text-secondary)) 72%, var(--nc-text-secondary));
  margin-top: 0.04rem;
  opacity: 0.9;
}
.cal-nc-month {
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: var(--sp-4);
  display: flex;
  flex-direction: column;
  gap: var(--sp-2);
}
.cal-nc-month-weekdays {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: 4px;
  padding: 0 4px;
}
.cal-nc-month-weekday {
  text-align: center;
  font-size: 0.5625rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--nc-text-faint);
}
.cal-nc-month-grid {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: var(--sp-1);
}
.cal-nc-month-cell {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  min-height: 5.5rem;
  padding: 6px 8px;
  border-radius: 8px;
  background: var(--nc-canvas-elevated);
  border: 1px solid var(--nc-grid-faint);
  text-align: left;
  cursor: pointer;
  transition: border-color 80ms ease, box-shadow 80ms ease, background 80ms ease;
}
.cal-nc-month-cell:hover {
  border-color: var(--nc-glass-border);
  background: var(--nc-glass-fill);
}
.cal-nc-month-cell--muted {
  opacity: 0.4;
}
.cal-nc-month-cell--today {
  border-color: var(--nc-glass-border-strong);
  background: var(--nc-today-wash);
}
.cal-nc-month-day-num {
  font-size: 0.8125rem;
  font-weight: 500;
  color: var(--nc-text-secondary);
  margin-bottom: 2px;
}
.cal-nc-month-pills {
  display: flex;
  flex-direction: column;
  gap: 0.12rem;
  flex: 1;
  min-height: 0;
}
.cal-nc-month-pill {
  display: block;
  width: 100%;
  text-align: left;
  font-size: 0.625rem;
  font-weight: 500;
  padding: 2px 6px 2px 8px;
  border-radius: 4px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  border-left: 3px solid var(--event-accent, var(--nc-accent));
  background: linear-gradient(135deg, var(--event-shine, var(--event-fill)) 0%, var(--event-fill, var(--nc-fill-tertiary)) 100%);
  color: var(--event-text, var(--nc-text));
  cursor: pointer;
  transition: background 80ms ease;
}
.cal-nc-month-pill:hover {
  background: var(--event-fill, var(--nc-fill-secondary));
}
.cal-nc-month-more {
  font-size: 0.5625rem;
  font-weight: 600;
  color: var(--nc-text-muted);
  padding: 1px 4px;
}
.cal-nc-context {
  gap: 0;
  display: flex;
  flex-direction: column;
}
.cal-nc-context-head {
  align-items: center;
  padding: 12px 16px;
  min-height: 48px;
}
.cal-nc-context-head-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
  margin-top: 0;
  align-self: center;
}
.cal-nc-context-when {
  margin: 2px 0 0;
  font-size: 12px;
  color: #888;
  line-height: 1.35;
  letter-spacing: 0;
}
.cal-nc-context:not(.cal-nc-context--compose) > .cal-popup-panel-scroll {
  padding: 0;
  gap: 0;
}
.cal-dock-saved {
  display: inline-flex;
  align-items: center;
  font-size: 11px;
  font-weight: 500;
  color: #666;
  opacity: 0;
  animation: cal-saved-flick 500ms ease forwards;
}
@keyframes cal-saved-flick {
  0%, 100% { opacity: 0; }
  30%, 70% { opacity: 1; }
}
.cal-nc-context-title-input {
  width: 100%;
  border: none;
  background: transparent;
  font-family: var(--el-font-body);
  font-size: 15px;
  font-weight: 600;
  letter-spacing: -0.01em;
  color: var(--nc-text, #000);
  outline: none;
  padding: 0;
  line-height: 1.3;
}
.cal-nc-context-title-input::placeholder {
  color: #999;
  font-weight: 500;
}
.cal-nc-context-title-input:hover::placeholder,
.cal-nc-context-title-input:focus::placeholder {
  color: #888;
}
.cal-nc-context-section {
  padding: 12px 16px;
  border-bottom: 1px solid #1a1a1a;
  border-radius: 0;
  background: transparent;
  box-sizing: border-box;
  transition: none;
}
.cal-nc-context-section:last-child,
.cal-nc-context-section--last {
  border-bottom: none;
  padding-bottom: 12px;
}
.cal-nc-context-section:hover {
  background: transparent;
}
.cal-nc--dark .cal-nc-context-section {
  border-bottom-color: #222;
  background: transparent;
}
.cal-nc-context-label {
  display: block;
  font-size: 12px;
  font-weight: 500;
  letter-spacing: 0;
  text-transform: none;
  color: #666;
  margin: 0 0 6px;
  line-height: 1.3;
}
.cal-nc-subtitle {
  font-size: 12px;
  font-weight: 400;
  line-height: 1.3;
  letter-spacing: -0.12px;
  text-transform: none;
  color: var(--nc-text-kicker);
  white-space: nowrap;
}
.cal-nc-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: var(--sp-1);
  min-height: 32px;
  padding: 6px 14px;
  border-radius: var(--apple-radius-pill);
  border: none;
  background: transparent;
  font-family: var(--el-font-body);
  font-size: 13px;
  font-weight: 500;
  letter-spacing: 0;
  line-height: 1;
  color: var(--nc-text);
  cursor: pointer;
  user-select: none;
  transition: background var(--duration-instant) var(--ease-standard),
    color var(--duration-instant) var(--ease-standard),
    border-color var(--duration-instant) var(--ease-standard),
    opacity var(--duration-instant) var(--ease-standard),
    transform var(--duration-instant) var(--ease-standard);
  box-shadow: none;
}
.cal-nc-btn:hover:not(:disabled) {
  background: var(--nc-fill-tertiary);
}
.cal-nc-btn:active:not(:disabled) {
  transform: scale(0.98);
  opacity: 0.88;
}
.cal-nc-btn--primary {
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
  font-weight: 500;
  letter-spacing: 0;
  text-transform: none;
  border: none;
  box-shadow: none;
  min-height: 40px;
  padding: 10px 20px;
  border-radius: 9999px;
}
.cal-nc-btn--primary:hover:not(:disabled) {
  background: var(--nc-primary-btn-hover);
  color: var(--nc-primary-btn-hover-text);
  opacity: 1;
  transform: none;
  box-shadow: none;
}
.cal-nc-btn--primary:active:not(:disabled) {
  background: var(--nc-primary-btn-active);
  opacity: 0.9;
  transform: none;
}
.cal-nc-btn--ghost {
  border: 1px solid var(--nc-glass-border);
  background: transparent;
  color: var(--nc-text-muted);
  padding: 10px 18px;
  min-height: 40px;
  border-radius: 9999px;
  font-weight: 500;
  letter-spacing: 0;
  text-transform: none;
}
.cal-nc-btn--ghost:hover:not(:disabled) {
  background: var(--nc-fill-tertiary);
  border-color: var(--nc-glass-border-strong);
  color: var(--nc-text);
  opacity: 1;
}
.cal-nc-btn--danger {
  color: var(--nc-error);
}
.cal-nc-btn--danger:hover:not(:disabled) {
  background: color-mix(in srgb, var(--nc-error) 12%, transparent);
  color: var(--nc-error);
}
.cal-nc-btn--compact {
  min-height: 1.5rem;
  padding: 0 var(--sp-2);
  font-size: 0.75rem;
}
.cal-nc-btn:disabled { opacity: 0.4; cursor: not-allowed; }
.cal-nc-kbd {
  font-family: var(--cal-mono);
  font-size: 0.625rem;
  font-weight: 600;
  padding: 2px var(--sp-1);
  border-radius: var(--apple-radius-control);
  border: none;
  background: var(--nc-fill-tertiary);
  color: var(--nc-text-muted);
}
.cal-nc-timeline-wrap {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  position: relative;
  z-index: var(--z-surface);
}
.cal-nc-timeline-xscroll {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow-x: auto;
  overflow-y: hidden;
  overscroll-behavior-x: contain;
  -webkit-overflow-scrolling: touch;
}
.cal-nc-timeline {
  min-width: 100%;
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}
.cal-nc-timeline-yscroll {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overflow-x: hidden;
  overscroll-behavior-y: contain;
  touch-action: pan-x pan-y;
  scroll-behavior: smooth;
  -webkit-overflow-scrolling: touch;
  background: var(--nc-canvas);
}
.cal-nc-timeline-head {
  display: flex;
  flex-shrink: 0;
  z-index: var(--z-timeline-head);
  background: var(--nc-canvas);
  border-bottom: 1px solid var(--nc-glass-border);
  box-shadow: none;
  isolation: isolate;
}
.cal-nc-time-gutter {
  width: 3.25rem;
  flex-shrink: 0;
}
.cal-nc-timeline-head .cal-nc-time-gutter {
  position: sticky;
  left: 0;
  z-index: var(--z-timeline-corner);
  background: var(--nc-canvas);
}
.cal-nc-days-head {
  display: flex;
  flex: 1;
  min-width: 0;
}
.cal-nc-day-head {
  flex: 1 0 var(--cal-day-w, 9rem);
  min-width: var(--cal-day-w, 9rem);
  padding: 10px 4px;
  text-align: center;
  border-right: 0.5px solid var(--nc-separator);
}
.cal-nc-day-head:last-child { border-right: none; }
.cal-nc-day-head--today .cal-nc-day-num {
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
  box-shadow: none;
}
.cal-nc-day-head--today .cal-nc-day-name {
  color: var(--nc-text);
  font-weight: 600;
}
.cal-nc-day-name {
  display: block;
  font-size: 9px;
  font-weight: 500;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--nc-text-muted);
  line-height: 1.2;
  margin-bottom: 2px;
}
.cal-nc-day-num {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 26px;
  height: 26px;
  border-radius: 9999px;
  font-size: 13px;
  font-weight: 500;
  letter-spacing: 0;
  font-variant-numeric: tabular-nums;
  color: var(--nc-text);
  transition: background 80ms ease, box-shadow 80ms ease;
}
.cal-nc-day-head:not(.cal-nc-day-head--today):hover .cal-nc-day-num {
  background: var(--nc-glass-fill-hover);
}
.cal-nc-timeline-body {
  display: flex;
  position: relative;
  background: var(--nc-canvas);
}
.cal-nc-time-axis {
  width: 2.75rem;
  flex-shrink: 0;
  position: sticky;
  left: 0;
  z-index: var(--z-timeline-axis);
  background: var(--nc-canvas);
  box-shadow: none;
  border-right: 1px solid var(--nc-glass-border);
}
.cal-nc-time-label {
  position: absolute;
  right: var(--sp-1);
  font-size: 0.5625rem;
  font-variant-numeric: tabular-nums;
  color: var(--nc-text-muted);
  transform: translateY(-50%);
}
.cal-nc-days-grid {
  display: flex;
  flex: 1;
  position: relative;
  background: var(--nc-canvas);
}
.cal-nc-day-col {
  flex: 1 0 var(--cal-day-w, 9rem);
  min-width: var(--cal-day-w, 9rem);
  position: relative;
  overflow: hidden;
  border-right: 0.5px solid var(--nc-separator);
  background: transparent;
}
.cal-nc-day-col:last-child { border-right: none; }
.cal-nc-day-col--today {
  background: var(--nc-today-wash);
}
.cal-nc-hour-line {
  border-top: 0.5px solid var(--nc-separator);
}
.cal-nc-half-line {
  border-top: 0.5px dashed var(--nc-grid-faint);
}
.cal-nc-slot {
  height: var(--cal-slot-h);
  min-height: var(--cal-slot-h);
  box-sizing: border-box;
  border-bottom: 1px solid var(--nc-grid-faint);
  cursor: pointer;
  transition: background 60ms ease;
}
.cal-nc-slot:hover {
  background: color-mix(in srgb, var(--nc-accent) 5%, var(--nc-grid-faint));
}
.cal-nc-slot--selected {
  background: color-mix(in srgb, var(--nc-accent) 10%, transparent);
  box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--nc-accent) 18%, transparent);
}
.cal-nc-slot--busy {
  opacity: 0.3;
  pointer-events: none;
}
.cal-nc-events-layer {
  position: absolute;
  inset: 0;
  overflow: visible;
  pointer-events: none;
  z-index: var(--z-timeline-event);
}
.cal-nc-event {
  position: absolute;
  border-radius: 8px;
  padding: var(--sp-1) var(--sp-2) var(--sp-1) var(--sp-3);
  overflow: visible;
  pointer-events: auto;
  z-index: var(--z-timeline-event);
  cursor: grab;
  border: 0.5px solid color-mix(in srgb, var(--event-accent, var(--nc-accent)) 18%, transparent);
  background: var(--event-fill, var(--nc-fill-tertiary));
  box-shadow: 0 1px 3px rgba(20, 20, 19, 0.04);
  transition:
    box-shadow var(--duration-instant) var(--ease-standard),
    border-color var(--duration-instant) var(--ease-standard),
    transform var(--duration-instant) var(--ease-standard);
}
.cal-nc-event::before {
  content: "";
  position: absolute;
  left: 0;
  top: 0;
  bottom: 0;
  width: 3px;
  border-radius: 8px 0 0 8px;
  background: var(--event-accent, var(--nc-accent));
}
.cal-nc-event::after {
  content: none;
}
.cal-nc-event-body {
  position: relative;
  z-index: 1;
  overflow: hidden;
  pointer-events: none;
}
.cal-nc-event:hover {
  border-color: color-mix(in srgb, var(--event-accent, #9e9e9e) 32%, transparent);
  box-shadow: 0 2px 10px color-mix(in srgb, var(--event-accent, #9e9e9e) 12%, transparent);
  z-index: var(--z-timeline-event-hover);
}
.cal-nc-event--selected {
  border-color: color-mix(in srgb, var(--event-accent, #9e9e9e) 40%, transparent);
  box-shadow: 0 0 0 1.5px color-mix(in srgb, var(--event-accent, #9e9e9e) 35%, transparent);
  z-index: var(--z-timeline-event-active);
}
.cal-nc-event--dragging {
  opacity: 0.96;
  cursor: grabbing;
  z-index: var(--z-timeline-event-active);
  transform: scale(1.025) translateY(-2px);
  box-shadow: var(--cal-shadow-lg);
  transition: box-shadow var(--duration-instant) var(--ease-standard),
    transform var(--duration-instant) var(--ease-standard);
}
.cal-nc-event--conflict::before {
  background: repeating-linear-gradient(
    -45deg,
    #e03e3e,
    #e03e3e 3px,
    #ff6b6b 3px,
    #ff6b6b 6px
  );
}
.cal-nc-event--tentative {
  border: 1.5px dashed color-mix(in srgb, var(--event-accent, #9e9e9e) 55%, transparent);
  background: color-mix(in srgb, var(--event-fill, #f0efed) 60%, transparent);
}
.cal-nc-mini-day--range {
  background: color-mix(in srgb, #9e9e9e 18%, transparent);
  color: var(--nc-text);
}
.cal-nc-now-line {
  position: absolute;
  left: 0;
  right: 0;
  height: 2px;
  background: linear-gradient(90deg, transparent 0%, var(--nc-now) 6%, var(--nc-now) 94%, transparent 100%);
  box-shadow: 0 0 14px var(--nc-now-glow), 0 0 4px var(--nc-now-glow);
  z-index: var(--z-timeline-now);
  pointer-events: none;
  animation: cal-now-pulse 4s ease-in-out infinite;
}
.cal-nc-now-line::before {
  content: "";
  position: absolute;
  left: -5px;
  top: -4px;
  width: 10px;
  height: 10px;
  border-radius: 999px;
  background: var(--nc-now);
  box-shadow:
    0 0 0 3px color-mix(in srgb, var(--nc-now) 25%, transparent),
    0 0 12px var(--nc-now-glow);
}
@keyframes cal-now-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.82; }
}
.cal-nc-empty {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--sp-2);
  color: var(--nc-text-muted);
  font-size: 0.875rem;
  opacity: 0.55;
  pointer-events: none;
  animation: cal-empty-in var(--duration-emphasis) var(--ease-entrance);
}
@keyframes cal-empty-in {
  from { opacity: 0; transform: translateY(6px); }
  to { opacity: 0.55; transform: translateY(0); }
}
.cal-nc-event-title {
  display: block;
  position: relative;
  z-index: 1;
  font-size: 0.6875rem;
  font-weight: 500;
  letter-spacing: -0.01em;
  color: var(--event-text, var(--nc-text));
  line-height: 1.2;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.cal-nc-event-time {
  display: block;
  position: relative;
  z-index: 1;
  font-size: 0.5rem;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
  letter-spacing: 0.02em;
  color: color-mix(in srgb, var(--event-text, var(--nc-text-secondary)) 72%, var(--nc-text-secondary));
  margin-top: 0.04rem;
  opacity: 0.9;
}
.cal-nc-month {
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: var(--sp-4);
  display: flex;
  flex-direction: column;
  gap: var(--sp-2);
}
.cal-nc-month-weekdays {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: 4px;
  padding: 0 4px;
}
.cal-nc-month-weekday {
  text-align: center;
  font-size: 0.5625rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--nc-text-faint);
}
.cal-nc-month-grid {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: var(--sp-1);
}
.cal-nc-month-cell {
  display: flex;
  flex-direction: column;
  align-items: stretch;
  min-height: 5.5rem;
  padding: 6px 8px;
  border-radius: 8px;
  background: var(--nc-canvas-elevated);
  border: 1px solid var(--nc-grid-faint);
  text-align: left;
  cursor: pointer;
  transition: border-color 80ms ease, box-shadow 80ms ease, background 80ms ease;
}
.cal-nc-month-cell:hover {
  border-color: var(--nc-glass-border);
  background: var(--nc-glass-fill);
}
.cal-nc-month-cell--muted {
  opacity: 0.4;
}
.cal-nc-month-cell--today {
  border-color: var(--nc-glass-border-strong);
  background: var(--nc-today-wash);
}
.cal-nc-month-day-num {
  font-size: 0.8125rem;
  font-weight: 500;
  color: var(--nc-text-secondary);
  margin-bottom: 2px;
}
.cal-nc-month-pills {
  display: flex;
  flex-direction: column;
  gap: 0.12rem;
  flex: 1;
  min-height: 0;
}
.cal-nc-month-pill {
  display: block;
  width: 100%;
  text-align: left;
  font-size: 0.625rem;
  font-weight: 500;
  padding: 2px 6px 2px 8px;
  border-radius: 4px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  border-left: 3px solid var(--event-accent, var(--nc-accent));
  background: linear-gradient(135deg, var(--event-shine, var(--event-fill)) 0%, var(--event-fill, var(--nc-fill-tertiary)) 100%);
  color: var(--event-text, var(--nc-text));
  cursor: pointer;
  transition: background 80ms ease;
}
.cal-nc-month-pill:hover {
  background: var(--event-fill, var(--nc-fill-secondary));
}
.cal-nc-month-more {
  font-size: 0.5625rem;
  font-weight: 600;
  color: var(--nc-text-muted);
  padding: 1px 4px;
}
.cal-nc-context {
  gap: 0;
  display: flex;
  flex-direction: column;
}
.cal-nc-context-head {
  align-items: center;
  padding: 16px var(--popup-pad-x, 16px) 12px;
  min-height: var(--popup-head-min, 52px);
}
.cal-nc-context-head-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-shrink: 0;
  margin-top: 0;
  align-self: center;
}
.cal-nc-context-when {
  margin: 4px 0 0;
  font-size: 0.75rem;
  color: var(--nc-text-muted);
  line-height: 1.35;
  letter-spacing: 0.01em;
}
/* Edit dock: soft stacked cards */
.cal-nc-context:not(.cal-nc-context--compose) > .cal-popup-panel-scroll {
  padding: 4px 12px 14px;
  gap: 8px;
}
.cal-dock-saved {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  min-height: 22px;
  padding: 0 8px;
  border-radius: 999px;
  font-size: 0.625rem;
  font-weight: 600;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: #fff;
  background: #000;
  opacity: 0;
  animation: cal-saved-flick 900ms var(--ease-standard) forwards;
}
@keyframes cal-saved-flick {
  0% { opacity: 0; transform: scale(0.9); }
  20% { opacity: 1; transform: scale(1.05); }
  70% { opacity: 1; transform: scale(1); }
  100% { opacity: 0; transform: scale(0.96); }
}
.cal-nc-context-title-input {
  width: 100%;
  border: none;
  background: transparent;
  font-family: var(--el-font-display);
  font-size: 1.35rem;
  font-weight: 300;
  letter-spacing: -0.03em;
  color: var(--nc-text);
  outline: none;
  padding: 0;
  line-height: 1.2;
  transition: color var(--duration-instant) var(--ease-standard);
}
.cal-nc-context-title-input::placeholder {
  color: var(--nc-text-muted);
  font-weight: 300;
  transition: color var(--duration-instant) var(--ease-standard);
}
.cal-nc-context-title-input:hover::placeholder,
.cal-nc-context-title-input:focus::placeholder {
  color: color-mix(in srgb, var(--nc-text-muted) 70%, var(--nc-text-secondary));
}

.cal-nc-context-section {
  padding: 12px;
  border-bottom: none;
  border-radius: 12px;
  background: var(--nc-fill-tertiary);
  transition: background 160ms var(--ease-standard);
  box-sizing: border-box;
}
.cal-nc-context-section:last-child,
.cal-nc-context-section--last {
  border-bottom: none;
  padding-bottom: 12px;
}
.cal-nc-context-section:hover {
  background: var(--nc-fill-secondary);
}
.cal-nc--dark .cal-nc-context-section {
  background: var(--nc-fill-tertiary);
}
.cal-nc-context-label {
  display: block;
  font-size: 0.625rem;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
  color: var(--nc-text-muted);
  margin: 0 0 6px;
  line-height: 1.3;
}
.cal-nc-context-row {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  width: 100%;
}
.cal-nc-context-stack {
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 0;
  width: 100%;
}
.cal-nc-context-chips {
  display: flex;
  flex-wrap: wrap;
  gap: var(--sp-1);
  margin: 0 0 var(--sp-2);
}
.cal-nc-context-list {
  display: flex;
  flex-direction: column;
  gap: var(--sp-1);
  margin: 0 0 var(--sp-2);
}
.cal-nc-context-list-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--sp-2);
  min-height: 1.75rem;
  font-size: 0.75rem;
  color: var(--nc-text-secondary);
}
.cal-nc-context-empty {
  font-size: 0.75rem;
  color: var(--nc-text-faint);
  line-height: 1.4;
}
.cal-nc-context-link {
  display: block;
  font-size: 0.8125rem;
  color: var(--nc-text-secondary);
  text-decoration: none;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.cal-nc-context-link:hover {
  color: var(--nc-text);
  text-decoration: underline;
}
.cal-nc-context-input {
  width: 100%;
  box-sizing: border-box;
  min-height: 36px;
  height: 36px;
  border: none;
  background: var(--nc-control-bg);
  border-radius: 8px;
  padding: 0 12px;
  font-size: 14px;
  line-height: 1.5;
  color: var(--nc-text);
  outline: none;
  box-shadow: 0 0 0 1px var(--nc-glass-border);
  transition: box-shadow 100ms ease, background 100ms ease;
}
.cal-nc-context-input--grow {
  flex: 1 1 0;
  min-width: 0;
  width: auto;
}
.cal-nc-context-input--area {
  min-height: 72px;
  height: auto;
  resize: vertical;
  line-height: 1.45;
  font-family: inherit;
  padding: 10px 14px;
  border-radius: 8px;
}
.cal-nc-context-input:hover:not(:focus) {
  background: var(--nc-control-bg-hover);
}
.cal-nc-context-input:focus {
  box-shadow: 0 0 0 2px rgba(204, 120, 92, 0.2);
  background: var(--nc-control-bg);
}

.cal-nc-join-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  margin-top: 6px;
  min-height: 32px;
  height: 32px;
  padding: 0 16px;
  border-radius: 9999px;
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
  font-size: 14px;
  font-weight: 500;
  text-decoration: none;
  border: none;
  box-sizing: border-box;
  box-shadow: none;
  transition: background 100ms ease;
}
.cal-nc-join-btn:hover {
  background: var(--nc-primary-btn-hover);
  color: var(--nc-primary-btn-hover-text);
}

.cal-nc-guest-chip {
  display: inline-flex;
  align-items: center;
  gap: var(--sp-1);
  padding: var(--sp-1) var(--sp-2);
  border-radius: 999px;
  font-size: 0.75rem;
  line-height: 1.3;
  background: var(--nc-fill-secondary);
  color: var(--nc-text-secondary);
  margin: 0;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  transition: background var(--duration-instant) var(--ease-standard);
}
.cal-nc-guest-chip:hover {
  background: var(--nc-glass-fill-active);
}
.cal-nc-guest-dot {
  width: 0.375rem;
  height: 0.375rem;
  border-radius: 999px;
  flex-shrink: 0;
}
.cal-nc-command-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(20, 20, 19, 0.4);
  backdrop-filter: blur(6px);
  -webkit-backdrop-filter: blur(6px);
  z-index: var(--z-modal);
  display: flex;
  align-items: flex-start;
  justify-content: center;
  padding: 12vh var(--sp-4) var(--sp-4);
  animation: cal-backdrop-in 180ms var(--ease-entrance);
}
.cal-nc-command {
  width: min(32rem, 100%);
  background: var(--nc-canvas-elevated);
  color: var(--nc-text);
  border-radius: var(--apple-radius-sheet);
  box-shadow: var(--cal-shadow-sheet);
  overflow: hidden;
  border: 1px solid var(--nc-glass-border);
  animation: cal-command-in 220ms var(--ease-spring);
}
.cal-nc-command-input {
  flex: 1;
  min-width: 0;
  border: none;
  padding: var(--sp-4) 0;
  font-size: 0.9375rem;
  font-weight: 500;
  background: transparent;
  color: var(--nc-text);
  outline: none;
}
.cal-nc-command-input::placeholder {
  color: var(--sidebar-muted);
}
.cal-nc-command-input:focus {
  outline: none;
}
.cal-nc-command-list {
  max-height: 18rem;
  overflow-y: auto;
  padding: var(--sp-1);
}
.cal-nc-command-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--sp-3);
  width: 100%;
  padding: var(--sp-2) var(--sp-3);
  border: none;
  border-radius: var(--apple-radius-control);
  background: transparent;
  text-align: left;
  cursor: pointer;
  font-size: 0.8125rem;
  color: var(--color-sage-dark);
  transition: background var(--duration-instant) var(--ease-standard),
    transform var(--duration-instant) var(--ease-bounce),
    padding-left var(--duration-instant) var(--ease-spring);
}
.cal-nc-command-item:hover,
.cal-nc-command-item--active {
  background: var(--nc-fill-tertiary);
  color: var(--nc-text);
}
.cal-nc-command-item--active {
  background: var(--nc-fill-secondary);
  font-weight: 600;
}
.cal-nc-toast {
  position: absolute;
  top: var(--sp-2);
  left: 50%;
  transform: translateX(-50%);
  z-index: var(--z-floating);
  padding: var(--sp-2) var(--sp-4);
  border-radius: 999px;
  font-size: 0.8125rem;
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
  box-shadow: var(--cal-shadow-md);
  pointer-events: none;
}

@media (max-width: 767px) {
  .cal-popup-panel--left,
  .cal-popup-panel--right {
    top: 0;
    bottom: 0;
    left: 0;
    right: 0;
    width: 100vw;
    max-width: 100vw;
    border-radius: 0;
    border-left: none;
    border-right: none;
    transform: translateX(105%);
  }
  .cal-popup-panel--left {
    transform: translateX(-105%);
  }
  .cal-popup-panel--left.cal-popup-panel--open,
  .cal-popup-panel--right.cal-popup-panel--open {
    transform: translateX(0);
  }
}

/* ── Dashboard-inspired widget strip ── */
.cal-dash-strip {
  flex-shrink: 0;
  padding: var(--sp-3) var(--sp-4) 0;
  max-width: 64rem;
  width: 100%;
  margin: 0 auto;
  box-sizing: border-box;
}
@media (max-width: 767px) {
  .cal-dash-strip {
    padding: var(--sp-2) var(--sp-3) 0;
  }
}
.cal-dash-kicker {
  font-size: 0.625rem;
  font-weight: 500;
  line-height: 1.2;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--nc-text-kicker);
  margin: 0 0 var(--sp-1);
}
.cal-dash-card {
  padding: var(--sp-6);
  border-radius: var(--radius-xl);
  background: var(--nc-canvas-elevated);
  border: 1px solid var(--nc-glass-border);
  box-shadow: none;
  transition: border-color var(--duration-instant) var(--ease-standard),
    box-shadow var(--duration-instant) var(--ease-standard);
}
.cal-dash-card:hover {
  border-color: var(--nc-glass-border-strong);
  box-shadow: var(--el-shadow);
}
.cal-dash-hero-title {
  margin: 0;
  font-size: 0.9375rem;
  font-weight: 600;
  line-height: 1.3;
  letter-spacing: normal;
  color: var(--nc-text);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.cal-dash-hero-meta {
  margin: var(--sp-1) 0 0;
  font-size: 0.6875rem;
  line-height: 1.4;
  color: var(--nc-text-muted);
  font-variant-numeric: tabular-nums;
}
.cal-dash-hero--soon {
  border-color: color-mix(in srgb, var(--nc-warning) 40%, var(--elev-1-border));
}
.cal-dash-hero--soon .cal-dash-kicker {
  color: var(--nc-warning);
}
.cal-dash-hero-row {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: var(--sp-3);
}
.cal-dash-hero-body {
  min-width: 0;
  flex: 1;
}
.cal-dash-join {
  flex-shrink: 0;
  min-height: 1.75rem;
  padding: 0 var(--sp-3);
  border-radius: var(--apple-radius-control);
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
  font-size: 0.6875rem;
  font-weight: 600;
  text-decoration: none;
  display: inline-flex;
  align-items: center;
  gap: var(--sp-1);
  transition: opacity var(--duration-instant) var(--ease-standard);
}
.cal-dash-join:hover {
  opacity: 0.88;
}
.cal-dash-join:active {
  transform: scale(0.98);
}
.cal-dash-section {
  flex-shrink: 0;
  margin: var(--sp-3) var(--sp-4) 0;
  max-width: 64rem;
  width: calc(100% - var(--sp-8));
  align-self: center;
  border-radius: var(--elev-1-radius);
  background: var(--elev-1-fill);
  border: 1px solid var(--elev-1-border);
  box-shadow: var(--elev-1-shadow);
  overflow: hidden;
  box-sizing: border-box;
}
.cal-dash-section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: var(--sp-2);
  padding: var(--sp-2) var(--sp-3);
  border-bottom: 1px solid var(--nc-glass-border);
}
.cal-dash-section-title {
  margin: 0;
  font-size: 0.625rem;
  font-weight: 500;
  line-height: 1.2;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--nc-text-kicker);
}
.cal-dash-section-count {
  font-size: 0.5625rem;
  color: var(--nc-text-muted);
  font-variant-numeric: tabular-nums;
}
.cal-dash-carousel {
  display: flex;
  gap: var(--sp-3);
  overflow-x: auto;
  padding: var(--sp-3) var(--sp-4) var(--sp-4);
  scroll-snap-type: x mandatory;
  overscroll-behavior-x: contain;
}
.cal-dash-conflict-card {
  flex: 0 0 min(85%, 16rem);
  scroll-snap-align: start;
  padding: var(--sp-3);
  border-radius: var(--elev-1-radius);
  border: 1px solid var(--elev-1-border);
  background: var(--elev-1-fill);
  box-shadow: var(--elev-1-shadow);
  transition: background var(--duration-instant) var(--ease-standard),
    border-color var(--duration-instant) var(--ease-standard);
}
.cal-dash-conflict-card:hover {
  background: var(--nc-glass-fill-hover);
  border-color: var(--nc-glass-border-strong);
}
.cal-dash-conflict-head {
  display: flex;
  align-items: flex-start;
  gap: var(--sp-2);
}
.cal-dash-conflict-icon {
  flex-shrink: 0;
  width: var(--sp-4);
  height: var(--sp-4);
  color: var(--nc-warning);
  margin-top: 1px;
}
.cal-dash-conflict-title {
  margin: 0;
  font-size: 0.8125rem;
  font-weight: 600;
  color: var(--nc-text);
  line-height: 1.3;
}
.cal-dash-conflict-desc {
  margin: var(--sp-1) 0 0;
  font-size: 0.6875rem;
  color: var(--nc-text-muted);
  line-height: 1.4;
}
.cal-dash-conflict-action {
  margin-top: var(--sp-2);
  min-height: 1.65rem;
  padding: 0 var(--sp-2);
  font-size: 0.6875rem;
}

/* ── Canvas ── */
.cal-canvas {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  position: relative;
  overflow: hidden;
}
.cal-canvas-timeline {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.cal-canvas--focus .cal-nc-event--dimmed {
  opacity: 0.38;
}

.cal-density-preview {
  position: absolute;
  top: var(--sp-1);
  left: 50%;
  transform: translateX(-50%);
  z-index: var(--z-chrome);
  padding: var(--sp-1) var(--sp-3);
  border-radius: 999px;
  font-size: 0.6875rem;
  font-family: var(--cal-mono);
  background: var(--nc-primary-btn-bg);
  color: var(--nc-primary-btn-text);
  pointer-events: none;
}

/* ── Ghost / draft / peek ── */
.cal-nc-ghost {
  position: absolute;
  left: var(--sp-1);
  right: var(--sp-1);
  display: flex;
  align-items: flex-start;
  gap: var(--sp-1);
  border-radius: var(--apple-radius-control);
  border: 1.5px dashed color-mix(in srgb, var(--color-brand) 45%, transparent);
  background: color-mix(in srgb, var(--color-brand) 6%, transparent);
  padding: var(--sp-1) var(--sp-1) var(--sp-1) var(--sp-1);
  pointer-events: auto;
  z-index: var(--z-timeline-event-hover);
  transition: background 120ms ease, border-color 120ms ease;
}
.cal-nc-ghost:hover {
  background: color-mix(in srgb, var(--color-brand) 12%, transparent);
  border-color: var(--color-brand);
}
.cal-nc-ghost-accept {
  flex: 1;
  min-width: 0;
  border: none;
  background: transparent;
  text-align: left;
  cursor: pointer;
  padding: 0.05rem 0;
}
.cal-nc-ghost-dismiss {
  flex-shrink: 0;
  width: 1.1rem;
  height: 1.1rem;
  border: none;
  border-radius: var(--apple-radius-control);
  background: transparent;
  font-size: 0.75rem;
  line-height: 1;
  color: var(--color-sage-faint);
  cursor: pointer;
  opacity: 0;
  transition: opacity 120ms ease, background 120ms ease;
}
.cal-nc-ghost:hover .cal-nc-ghost-dismiss { opacity: 1; }
.cal-nc-ghost-dismiss:hover {
  background: color-mix(in srgb, var(--color-line) 50%, transparent);
  color: var(--color-sage-dark);
}
.cal-nc-ghost-title {
  font-size: 0.6875rem;
  font-weight: 600;
  color: var(--color-sage-dark);
  opacity: 0.85;
}
.cal-nc-draft-label {
  font-family: var(--cal-mono);
  font-size: 0.625rem;
  font-weight: 600;
  color: var(--color-brand);
  padding: var(--sp-1) var(--sp-1);
}
.cal-nc-draft {
  position: absolute;
  left: var(--sp-1);
  right: var(--sp-1);
  border-radius: var(--apple-radius-control);
  border: 1.5px solid var(--color-brand);
  background: color-mix(in srgb, var(--color-brand) 12%, var(--color-canvas));
  pointer-events: none;
  z-index: var(--z-timeline-draft);
  animation: cal-draft-spring 150ms cubic-bezier(0.34, 1.4, 0.64, 1);
}
.cal-nc-draft--span {
  border-radius: var(--apple-radius-control);
  background: color-mix(in srgb, var(--color-brand) 10%, var(--color-canvas));
}
.cal-nc-event--ghost-drag {
  opacity: 0.82;
  pointer-events: none;
  z-index: var(--z-timeline-drag);
  box-shadow: 0 8px 24px color-mix(in srgb, var(--color-brand) 20%, transparent);
}
@keyframes cal-draft-spring {
  from { transform: scaleY(0.85); opacity: 0.6; }
  to { transform: scaleY(1); opacity: 1; }
}
.cal-nc-peek {
  position: absolute;
  left: 0;
  right: 0;
  bottom: calc(100% + 4px);
  padding: var(--sp-2) var(--sp-2);
  border-radius: var(--apple-radius-control);
  background: var(--color-hero);
  color: var(--color-canvas);
  font-size: 0.6875rem;
  line-height: 1.35;
  box-shadow: var(--cal-shadow-md);
  opacity: 0;
  pointer-events: none;
  transform: translateY(4px);
  transition: opacity 150ms ease 400ms, transform 150ms ease 400ms;
  z-index: var(--z-timeline-peek);
}
.cal-nc-event:hover .cal-nc-peek,
.cal-nc-event:focus-within .cal-nc-peek {
  opacity: 1;
  transform: translateY(0);
}
.cal-nc-event--dimmed { opacity: 0.35; }



/* ── Command palette ── */
.cal-command-layer {
  position: fixed;
  inset: 0;
  z-index: var(--z-modal);
  display: flex;
  align-items: flex-start;
  justify-content: center;
  padding: 12vh 16px 16px;
  outline: none;
  background: rgba(12, 10, 9, 0.35);
  backdrop-filter: blur(6px);
  -webkit-backdrop-filter: blur(6px);
  animation: cal-command-layer-in 120ms ease both;
}
.cal-nc--dark .cal-command-layer {
  background: rgba(0, 0, 0, 0.5);
}
@keyframes cal-command-layer-in {
  from { opacity: 0; }
  to { opacity: 1; }
}
.cal-command {
  width: min(34rem, calc(100vw - 2rem));
  display: flex;
  flex-direction: column;
  background: var(--nc-canvas-elevated);
  border-radius: 16px;
  border: 1px solid var(--nc-glass-border);
  box-shadow: var(--el-shadow-product);
  overflow: hidden;
  animation: cal-command-in 160ms ease both;
}
.cal-nc--dark .cal-command {
  background: var(--nc-canvas-elevated);
  border: 1px solid var(--nc-glass-border);
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.5);
}
@keyframes cal-command-in {
  from { opacity: 0; transform: translateY(-6px) scale(0.98); }
  to { opacity: 1; transform: translateY(0) scale(1); }
}
.cal-command-input-row {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 18px 22px;
  border-bottom: 1px solid var(--nc-glass-border);
}
.cal-command-input-icon {
  color: var(--nc-text-kicker);
  flex-shrink: 0;
  width: 1.125rem;
  height: 1.125rem;
}
.cal-command-input {
  flex: 1;
  min-width: 0;
  border: none;
  padding: 0;
  font-family: var(--el-font-body);
  font-size: 15px;
  font-weight: 400;
  letter-spacing: 0;
  background: transparent;
  color: var(--nc-text);
  outline: none;
}
.cal-command-input::placeholder {
  color: var(--nc-text-faint);
  font-weight: 400;
  text-transform: none;
  letter-spacing: 0;
  font-size: 14px;
}
.cal-command-input-status {
  flex-shrink: 0;
  font-size: 12px;
  font-weight: 500;
  letter-spacing: 0.02em;
  text-transform: none;
  color: var(--nc-text-muted);
  white-space: nowrap;
  padding: 4px 10px;
  border-radius: 9999px;
  background: var(--nc-glass-fill-hover);
  animation: cal-thinking-pulse 1.4s ease infinite;
}
.cal-command-note {
  margin: 0;
  padding: 12px 16px;
  font-size: 13px;
  line-height: 1.5;
  color: var(--nc-text-secondary);
  border-radius: 0;
  background: var(--nc-fill-tertiary);
  border-bottom: 1px solid var(--nc-glass-border);
}
.cal-nc--dark .cal-command-note {
  background: var(--nc-fill-tertiary);
}
.cal-command-note--reply {
  white-space: pre-wrap;
}
.cal-command-note--preview {
  padding: 12px 16px;
  background: var(--nc-fill-tertiary);
}
.cal-command-note-title {
  margin: 0;
  font-family: var(--el-font-display);
  font-size: 15px;
  font-weight: 300;
  color: var(--nc-text);
  line-height: 1.35;
}
.cal-command-note-meta {
  margin: 6px 0 0;
  font-size: 12px;
  color: var(--nc-text-muted);
}
.cal-command-ghost {
  font-family: var(--cal-mono);
  font-size: 11px;
  color: var(--nc-text-muted);
}
.cal-command-list {
  max-height: 20rem;
  overflow-y: auto;
  padding: 6px;
  border-top: none;
}
.cal-command-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  width: 100%;
  padding: 10px 14px;
  border: none;
  border-radius: 8px;
  background: transparent;
  text-align: left;
  cursor: pointer;
  font-size: 13px;
  font-weight: 400;
  letter-spacing: 0;
  text-transform: none;
  color: var(--nc-text-secondary);
  transition: background 80ms ease, color 80ms ease;
}
.cal-command-item:hover,
.cal-command-item--active {
  background: var(--nc-glass-fill-hover);
  color: var(--nc-text);
  transform: none;
}
.cal-command-item:hover .cal-command-kbd,
.cal-command-item--active .cal-command-kbd {
  background: var(--nc-glass-fill-active);
  border-color: var(--nc-glass-border-strong);
  color: var(--nc-text);
}
.cal-command-kbd {
  font-family: var(--el-font-body);
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.03em;
  text-transform: none;
  padding: 3px 8px;
  border-radius: 9999px;
  border: 1px solid var(--nc-glass-border);
  background: transparent;
  color: var(--nc-text-faint);
  flex-shrink: 0;
}

.cal-command-input:focus-visible {
  outline: none;
}
.cal-command-item:focus-visible {
  outline: 2px solid var(--nc-glass-border-strong);
  outline-offset: 1px;
}
.cal-nc--light .cal-settings-nav {
  background: transparent;
}
.cal-nc--light .cal-settings-nav-btn--active {
  background: transparent;
  color: #ffffff;
  box-shadow: inset 2px 0 0 #292524;
}
.cal-nc--light .cal-settings-segment-btn--active {
  background: #ffffff;
  color: #0c0a09;
}
.cal-nc--light .cal-settings-input {
  background: #0c0a09;
  color: #ffffff;
  box-shadow: 0 0 0 1px #292524;
}
.cal-nc--light .cal-panel-status {
  background: var(--nc-fill-tertiary, #f0efed);
}
.cal-nc--light .cal-compose-chip--active,
.cal-nc--light .cal-compose-cal-btn--active {
  background: var(--nc-canvas-elevated);
  border-color: var(--nc-glass-border-strong);
}

/* ── Alternate lenses ── */
.cal-radial {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: var(--sp-8);
  padding: var(--sp-6);
  overflow: auto;
}
.cal-radial-svg {
  width: min(14rem, 40vw);
  height: min(14rem, 40vw);
  color: var(--color-sage-faint);
}
.cal-radial-list {
  display: flex;
  flex-direction: column;
  gap: var(--sp-1);
  min-width: 12rem;
  max-height: 20rem;
  overflow-y: auto;
}
.cal-radial-item {
  display: flex;
  align-items: center;
  gap: var(--sp-2);
  padding: var(--sp-2) var(--sp-3);
  border-radius: var(--apple-radius-control);
  border: 1px solid color-mix(in srgb, var(--color-line) 50%, transparent);
  background: color-mix(in srgb, var(--color-canvas-muted) 50%, transparent);
  text-align: left;
  cursor: pointer;
  border-left: 3px solid color-mix(in srgb, var(--color-brand) calc(var(--slot-score, 50) * 1%), transparent);
}
.cal-radial-score {
  font-family: var(--cal-mono);
  font-size: 0.625rem;
  font-weight: 700;
  color: var(--color-brand);
  min-width: 1.5rem;
}
.cal-radial-title {
  font-size: 0.8125rem;
  font-weight: 600;
  color: var(--color-sage-dark);
  flex: 1;
}
.cal-radial-when {
  font-size: 0.625rem;
  color: var(--color-sage-faint);
}
.cal-kanban,
.cal-map {
  flex: 1;
  overflow: auto;
  padding: var(--sp-4);
}
.cal-kanban-columns {
  display: flex;
  gap: var(--sp-3);
  min-height: 12rem;
}
.cal-kanban-col {
  flex: 1;
  min-width: 8rem;
  padding: var(--sp-3);
  border-radius: var(--elev-1-radius);
  background: color-mix(in srgb, var(--color-canvas-muted) 55%, transparent);
  border: 1px solid color-mix(in srgb, var(--color-line) 45%, transparent);
}
.cal-kanban-head {
  font-size: 0.6875rem;
  font-weight: 700;
  letter-spacing: 0.04em;
  text-transform: uppercase;
  color: var(--color-sage-faint);
  margin-bottom: var(--sp-2);
}
.cal-kanban-card {
  display: block;
  width: 100%;
  margin-bottom: var(--sp-1);
  padding: var(--sp-2) var(--sp-2);
  border-radius: var(--apple-radius-control);
  border: 1px solid color-mix(in srgb, var(--color-line) 50%, transparent);
  background: var(--color-canvas);
  font-size: 0.75rem;
  font-weight: 500;
  color: var(--color-sage-dark);
  text-align: left;
  cursor: grab;
}
.cal-map-canvas {
  min-height: 16rem;
  border-radius: var(--elev-1-radius);
  background: color-mix(in srgb, var(--color-line) 25%, var(--color-canvas-muted));
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--color-sage-faint);
  font-size: 0.8125rem;
}
.cal-map-commute {
  border: 1px dashed color-mix(in srgb, var(--color-sage-faint) 50%, transparent);
  background: color-mix(in srgb, var(--color-sage-faint) 8%, transparent);
  opacity: 0.7;
}

/* ── Hyperion v2.0 ── */
.cal-trust {
  display: flex;
  align-items: center;
  gap: var(--sp-3);
  flex-wrap: wrap;
  padding: var(--sp-1) var(--sp-4);
  border-bottom: 1px solid color-mix(in srgb, var(--color-line) 35%, transparent);
  background: color-mix(in srgb, var(--color-brand) 3%, var(--color-canvas));
  font-size: 0.6875rem;
}
.cal-trust-badge {
  color: var(--color-sage-dark);
  font-weight: 500;
}
.cal-trust-sync {
  font-family: var(--cal-mono);
  color: var(--color-sage-faint);
}
.cal-trust-toggle {
  margin-left: auto;
  display: inline-flex;
  align-items: center;
  gap: var(--sp-2);
  border: none;
  border-radius: 0;
  padding: var(--sp-1) 0;
  font-size: 0.6875rem;
  background: transparent;
  color: var(--nc-text-muted);
  cursor: pointer;
}
.cal-trust-toggle--on {
  color: var(--nc-text);
}
.cal-trust-toggle-track {
  position: relative;
  width: 2rem;
  height: 1.125rem;
  padding: 2px;
  border-radius: 999px;
  background: var(--nc-switch-off);
  transition: background var(--duration-standard) var(--ease-spring);
}
.cal-trust-toggle--on .cal-trust-toggle-track {
  background: var(--nc-primary-btn-bg);
}
.cal-trust-toggle-knob {
  display: block;
  width: 0.875rem;
  height: 0.875rem;
  border-radius: 999px;
  background: #ffffff;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.32);
  transition: transform var(--duration-standard) var(--ease-spring),
    background var(--duration-standard) var(--ease-standard);
}
.cal-trust-toggle--on .cal-trust-toggle-knob {
  transform: translateX(0.875rem);
  background: var(--nc-primary-btn-text);
}
.cal-presence-layer {
  position: absolute;
  inset: 0;
  pointer-events: none;
  z-index: var(--z-timeline-now);
}
.cal-presence-cursor {
  position: absolute;
  display: flex;
  align-items: center;
  gap: var(--sp-1);
  transform: translateX(-50%);
}
.cal-presence-dot {
  width: 10px;
  height: 10px;
  border-radius: 999px;
  box-shadow: 0 0 0 2px var(--color-canvas);
}
.cal-presence-name {
  font-size: 0.5625rem;
  font-weight: 600;
  padding: 2px var(--sp-1);
  border-radius: var(--apple-radius-control);
  background: var(--presence-color);
  color: white;
  white-space: nowrap;
}
.cal-presence-cursor--dragging .cal-presence-dot {
  animation: cal-presence-drag 0.8s ease infinite alternate;
}
@keyframes cal-presence-drag {
  from { transform: scale(1); }
  to { transform: scale(1.25); }
}
.cal-group-overlay {
  padding: var(--sp-1) var(--sp-4) var(--sp-1) 3.25rem;
  border-bottom: 1px solid color-mix(in srgb, var(--color-line) 30%, transparent);
}
.cal-group-overlay-label {
  font-size: 0.625rem;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: var(--color-sage-faint);
  margin-bottom: var(--sp-1);
}
.cal-group-count {
  margin-left: var(--sp-1);
  font-family: var(--cal-mono);
}
.cal-group-strip {
  display: flex;
  gap: 2px;
  height: var(--sp-1);
}
.cal-group-segment {
  flex: 1;
  min-width: 3px;
  border: none;
  border-radius: 1px;
  cursor: pointer;
  background: color-mix(in srgb, #98c379 calc(var(--free-score, 50) * 1%), transparent);
}
.cal-nc-proposal {
  position: absolute;
  left: var(--sp-1);
  right: var(--sp-1);
  border-radius: var(--apple-radius-control);
  border: 2px dashed var(--proposal-color);
  background: repeating-linear-gradient(
    -45deg,
    color-mix(in srgb, var(--proposal-color) 8%, transparent),
    color-mix(in srgb, var(--proposal-color) 8%, transparent) 6px,
    transparent 6px,
    transparent 12px
  );
  padding: var(--sp-1) var(--sp-2);
  pointer-events: none;
  z-index: var(--z-timeline-draft);
}
.cal-nc-proposal-title {
  font-size: 0.6875rem;
  font-weight: 600;
  color: var(--color-sage-dark);
}
.cal-dock-proposals,
.cal-dock-merge,
.cal-dock-voice,
.cal-dock-luna-log {
  padding: var(--sp-3) var(--sp-4);
  border-bottom: 1px solid color-mix(in srgb, var(--color-line) 35%, transparent);
}
.cal-dock-log-list {
  list-style: none;
  padding: 0;
  margin: 0;
  display: flex;
  flex-direction: column;
  gap: var(--sp-2);
}
.cal-dock-log-item {
  padding: var(--sp-2) var(--sp-2);
  border-radius: var(--apple-radius-control);
  background: color-mix(in srgb, var(--color-canvas-muted) 50%, transparent);
}
.cal-dock-merge-diff {
  display: flex;
  gap: var(--sp-1);
  font-family: var(--cal-mono);
  font-size: 0.625rem;
  margin-top: var(--sp-1);
}
.cal-dock-merge-local { color: var(--color-brand); }
.cal-dock-merge-remote { color: var(--color-sage-faint); }
.cal-command-voice-row {
  display: flex;
  align-items: center;
  gap: var(--sp-2);
  padding: var(--sp-2) var(--sp-4) 0;
}
.cal-voice-hint {
  font-size: 0.6875rem;
  color: var(--color-sage-faint);
}
.cal-voice-hint--active { color: var(--color-brand); font-weight: 600; }
@keyframes cal-thinking-pulse {
  0%, 100% { opacity: 0.5; }
  50% { opacity: 1; }
}
.cal-command-listening {
  color: var(--nc-error);
  font-size: 0.75rem;
}
.cal-plugins {
  display: flex;
  flex-direction: column;
  gap: var(--sp-2);
}
.cal-plugin-card {
  padding: var(--sp-2) var(--sp-3);
  border-radius: var(--apple-radius-control);
  border: 1px solid color-mix(in srgb, var(--color-line) 50%, transparent);
}
.cal-plugin-head {
  display: flex;
  justify-content: space-between;
  align-items: center;
}
.cal-plugin-ver {
  font-family: var(--cal-mono);
  font-size: 0.5625rem;
  color: var(--color-sage-faint);
}

/* ── Toast layer (v3.0 §8) ── */
.cal-nc-shell:has(.cal-nc-alert-bar) .cal-toast-layer {
  top: calc(var(--topbar-h) + 2.5rem + var(--sp-3));
}
.cal-toast-layer {
  position: fixed;
  top: calc(var(--topbar-h) + var(--sp-3));
  bottom: auto;
  left: 50%;
  transform: translateX(-50%);
  z-index: var(--z-toast);
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--sp-2);
  pointer-events: none;
  max-width: min(28rem, calc(100vw - 2rem));
  padding: 0 var(--sp-4);
}
.cal-toast {
  position: relative;
  display: flex;
  align-items: center;
  gap: var(--sp-2);
  padding: 6px 12px;
  border-radius: var(--apple-radius-pill);
  background: var(--nc-canvas-elevated);
  border: none;
  box-shadow: var(--cal-shadow-sheet);
  color: var(--nc-text);
  font-size: 0.75rem;
  pointer-events: auto;
  transform: scale(calc(1 - var(--toast-stack, 0) * 0.04));
  opacity: calc(1 - var(--toast-stack, 0) * 0.12);
  animation: cal-toast-in var(--duration-standard) var(--ease-bounce);
  overflow: hidden;
}
.cal-toast-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 1rem;
  height: 1rem;
}
.cal-toast-icon svg {
  display: block;
  width: 100%;
  height: 100%;
}
.cal-toast--success .cal-toast-icon { color: var(--nc-accent); }
.cal-toast--error .cal-toast-icon { color: var(--nc-error); }
@keyframes cal-toast-in {
  from { opacity: 0; transform: translateY(-6px) scale(0.98); }
  to { opacity: 1; transform: translateY(0) scale(1); }
}
.cal-toast--success {
  border: none;
  background: var(--nc-canvas-elevated);
}
.cal-toast--sync { background: var(--elev-2-fill); color: var(--nc-text); }
.cal-toast--error {
  border-color: color-mix(in srgb, var(--nc-error) 55%, var(--elev-2-border));
  background: color-mix(in srgb, var(--nc-error) 90%, var(--elev-2-fill));
}
.cal-toast--undo { background: var(--elev-2-fill); min-width: 14rem; }
.cal-toast-undo {
  border: none;
  background: transparent;
  color: var(--nc-accent);
  font-size: 0.75rem;
  font-weight: 600;
  cursor: pointer;
  text-decoration: underline;
  padding: 0;
  transition: color var(--duration-instant) var(--ease-standard);
}
.cal-toast-undo:hover {
  color: color-mix(in srgb, var(--nc-accent) 75%, var(--nc-text));
}
.cal-toast-progress {
  position: absolute;
  left: 0;
  right: 0;
  bottom: 0;
  height: 2px;
  background: color-mix(in srgb, var(--nc-accent) 80%, transparent);
  transform-origin: left;
  animation: cal-toast-countdown linear forwards;
}
@keyframes cal-toast-countdown {
  from { transform: scaleX(1); }
  to { transform: scaleX(0); }
}

@media (prefers-reduced-motion: reduce) {
  .cal-popup-backdrop,
  .cal-popup-panel,
  .cal-nav-panel,
  .cal-nc-context,
  .cal-nc-context-head,
  .cal-nc-context-body,
  .cal-nc-context-foot,
  .cal-nc-context-kicker,
  .cal-nc-event,
  .cal-nc-draft,
  .cal-nc-peek,
  .cal-toast,
  .cal-command,
  .cal-command-layer,
  .cal-nc-command,
  .cal-tools-panel,
  .cal-settings-panel,
  .cal-settings-nav-btn {
    transition: none !important;
    animation: none !important;
  }
  .cal-popup-panel--left,
  .cal-popup-panel--right {
    transform: none !important;
  }
  .cal-popup-panel:not(.cal-popup-panel--open) {
    display: none;
  }
  .cal-nc-draft { animation: none; }
  .cal-nc-peek { transition: opacity 80ms ease; }
  .cal-nc-btn:active:not(:disabled),
  .cal-nc-btn--primary:hover:not(:disabled),
  .cal-nav-day:hover,
  .cal-nc-command-item:hover {
    transform: none !important;
  }
}
"#;
