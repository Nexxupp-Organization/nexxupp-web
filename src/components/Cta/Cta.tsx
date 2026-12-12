"use client";

import { motion } from "framer-motion";
import styles from "./Cta.module.css";

interface CtaProps {
  /** Section copy. Defaults to the site-wide closing tile. */
  title?: string;
  /** Destination of the button. */
  href?: string;
  label?: string;
}

export default function Cta({
  title = "Get started with NEXXUPP",
  href = "#download",
  label = "Download",
}: CtaProps = {}) {
  return (
    <section className={styles.wrap}>
      <div className={styles.cta}>
        {/* Test background image (same blossom shot as the hero). Swap the
            img/scrim out to restore the plain tile. */}
        <img
          className={styles.bg}
          src="https://res.cloudinary.com/dzulab559/image/upload/v1796993428/Blossoms_at_Night_rngkfv.png"
          alt=""
          aria-hidden="true"
        />
        <div className={styles.scrim} aria-hidden="true" />
        <h2>{title}</h2>
        <motion.a href={href} whileTap={{ scale: 0.97 }}>
          {label}
        </motion.a>
      </div>
    </section>
  );
}
