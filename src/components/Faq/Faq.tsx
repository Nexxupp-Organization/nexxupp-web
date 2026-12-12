"use client";

import { useId, useState, type ReactNode } from "react";
import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import styles from "./Faq.module.css";

export interface FaqItem {
  question: string;
  /** Answers may contain inline markup (links, code). */
  answer: ReactNode;
}

interface FaqProps {
  items: FaqItem[];
  /** Section heading. Defaults to the API page's copy. */
  title?: string;
}

/**
 * Accordion FAQ: sticky heading on the left, questions on the right, one open
 * at a time. Shared by the API and Cortex mode pages.
 */
export default function Faq({ items, title = "Frequently asked questions" }: FaqProps) {
  const [open, setOpen] = useState<number | null>(0);
  const baseId = useId();
  const headingId = `${baseId}-heading`;
  const reduce = useReducedMotion();

  return (
    <section className={styles.section} aria-labelledby={headingId}>
      <div className={styles.layout}>
        <header className={styles.head}>
          <h2 id={headingId}>{title}</h2>
        </header>

        <div className={styles.list}>
          {items.map((item, i) => {
            const isOpen = open === i;
            const buttonId = `${baseId}-question-${i}`;
            const panelId = `${baseId}-answer-${i}`;
            return (
              <div key={item.question} className={styles.item}>
                <button
                  type="button"
                  id={buttonId}
                  className={styles.question}
                  aria-expanded={isOpen}
                  aria-controls={panelId}
                  onClick={() => setOpen(isOpen ? null : i)}
                >
                  <span>{item.question}</span>
                  <motion.span
                    className={styles.sign}
                    aria-hidden="true"
                    animate={{ rotate: isOpen ? 45 : 0 }}
                    transition={{ duration: reduce ? 0 : 0.2, ease: "easeOut" }}
                  >
                    +
                  </motion.span>
                </button>

                <AnimatePresence initial={false}>
                  {isOpen && (
                    <motion.div
                      key="panel"
                      id={panelId}
                      role="region"
                      aria-labelledby={buttonId}
                      className={styles.panel}
                      initial={reduce ? false : { height: 0, opacity: 0 }}
                      animate={{ height: "auto", opacity: 1 }}
                      exit={reduce ? { opacity: 0 } : { height: 0, opacity: 0 }}
                      transition={{
                        duration: reduce ? 0 : 0.28,
                        ease: "easeOut",
                      }}
                    >
                      <p className={styles.answer}>{item.answer}</p>
                    </motion.div>
                  )}
                </AnimatePresence>
              </div>
            );
          })}
        </div>
      </div>
    </section>
  );
}
