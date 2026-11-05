"use client";

import { useState } from "react";
import { motion, useReducedMotion } from "framer-motion";
import Link from "next/link";
import type { PublicProductSummary } from "@/features/products/types";
import { productGradient, productInitial } from "@/features/products/visual";
import styles from "./ProductCard.module.css";

/** Catalog card: deterministic artwork (or cover), tag/status, name and lead. */
export default function ProductCard({
  product,
}: {
  product: PublicProductSummary;
}) {
  const [hovered, setHovered] = useState(false);
  const reduce = useReducedMotion();
  const cover = product.card_image ?? product.hero_image;
  const lead = product.tagline || product.description;

  return (
    <div
      className={styles.wrap}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      onFocus={() => setHovered(true)}
      onBlur={() => setHovered(false)}
    >
      <Link
        href={`/products/${product.slug}`}
        className={styles.card}
        aria-label={`${product.name} — learn more`}
      >
        <div
          className={styles.visual}
          style={{ backgroundImage: productGradient(product.slug) }}
        >
          <motion.div
            className={styles.visualInner}
            style={cover ? { backgroundImage: `url("${cover}")` } : undefined}
            animate={{ scale: hovered && !reduce ? 1.05 : 1 }}
            transition={{ duration: 0.5, ease: "easeOut" }}
          />
          {!cover && (
            <span className={styles.monogram} aria-hidden="true">
              {productInitial(product.name)}
            </span>
          )}
          {product.tag && <span className={styles.tag}>{product.tag}</span>}
          {product.is_live && (
            <span className={styles.live}>
              <i aria-hidden="true" />
              Live
            </span>
          )}
        </div>
        <div className={styles.body}>
          <h3 className={styles.name}>{product.name}</h3>
          {lead && <p className={styles.lead}>{lead}</p>}
          <span className={styles.explore}>
            Explore{" "}
            <motion.span
              aria-hidden="true"
              animate={{ x: hovered && !reduce ? 4 : 0 }}
              transition={{ duration: 0.2, ease: "easeOut" }}
            >
              →
            </motion.span>
          </span>
        </div>
      </Link>
    </div>
  );
}
