"use client";

import { motion, useReducedMotion } from "framer-motion";
import type { PublicProductSummary } from "@/features/products/types";
import { productGradient, productInitial } from "@/features/products/visual";
import styles from "./ProductShowcase.module.css";

/**
 * Product hero panel. There are no catalog images yet, so the panel presents
 * the three products as floating, connected surfaces with a deterministic
 * gradient identity per product.
 */
export default function ProductShowcase({
  products,
}: {
  products: PublicProductSummary[];
}) {
  const reduce = useReducedMotion();

  if (products.length === 0) {
    return <div className={styles.empty}>The catalog is warming up.</div>;
  }

  return (
    <div className={styles.showcase}>
      <div className={styles.glow} aria-hidden="true" />
      {products.map((product, i) => (
        <motion.div
          key={product.slug}
          className={`${styles.row} ${i % 2 === 1 ? styles.offset : ""}`}
          initial={reduce ? false : { opacity: 0, y: 18 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, ease: "easeOut", delay: i * 0.1 }}
        >
          <motion.div
            className={styles.rowInner}
            animate={reduce ? undefined : { y: [0, -6, 0] }}
            transition={{
              duration: 6 + i,
              repeat: Infinity,
              ease: "easeInOut",
              delay: i * 0.5,
            }}
          >
            <span
              className={styles.badge}
              style={{ backgroundImage: productGradient(product.slug) }}
              aria-hidden="true"
            >
              {productInitial(product.name)}
            </span>
            <span className={styles.text}>
              <span className={styles.name}>{product.name}</span>
              {product.tag && (
                <span className={styles.tag}>{product.tag}</span>
              )}
            </span>
            {product.is_live && (
              <span className={styles.dot} aria-hidden="true" />
            )}
          </motion.div>
        </motion.div>
      ))}
    </div>
  );
}
