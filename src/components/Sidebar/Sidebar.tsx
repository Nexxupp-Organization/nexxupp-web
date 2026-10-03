"use client";

import type { ReactNode } from "react";
import styles from "./Sidebar.module.css";

export interface SidebarItem {
  id: string;
  label: string;
  icon: ReactNode;
}

interface SidebarProps {
  items: SidebarItem[];
  active: string;
  onSelect: (id: string) => void;
  label?: string;
}

/**
 * Floating sidenav: fixed dark panel, icon + label rows, accent bar on the
 * active item. Hover states via Framer Motion; active switches instantly.
 */
export default function Sidebar({
  items,
  active,
  onSelect,
  label = "Account",
}: SidebarProps) {
  return (
    <nav className={styles.sidenav} aria-label={label}>
      <ul className={styles.links}>
        {items.map((item) => {
          const isActive = item.id === active;
          return (
            <li key={item.id}>
              <button
                type="button"
                className={`${styles.link} ${isActive ? styles.active : ""}`}
                aria-current={isActive ? "page" : undefined}
                onClick={() => onSelect(item.id)}
              >
                <svg
                  viewBox="0 0 24 24"
                  fill="none"
                  stroke="currentColor"
                  strokeWidth="2"
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  aria-hidden="true"
                >
                  {item.icon}
                </svg>
                <span className={styles.linkText}>{item.label}</span>
                {isActive && (
                  <span className={styles.check} aria-hidden="true">
                    ✓
                  </span>
                )}
              </button>
            </li>
          );
        })}
      </ul>
    </nav>
  );
}
