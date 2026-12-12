"use client";

import { motion } from "framer-motion";
import styles from "./Cta.module.css";

export default function Cta() {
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
        <h2>Get started with NEXXUPP</h2>
        <motion.a href="#download" whileTap={{ scale: 0.97 }}>
          Download
        </motion.a>
      </div>
    </section>
  );
}
