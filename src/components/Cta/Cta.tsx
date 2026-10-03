"use client";

import { motion } from "framer-motion";
import styles from "./Cta.module.css";

export default function Cta() {
  return (
    <section className={styles.wrap}>
      <div className={styles.cta}>
        <h2>Get started with NEXXUPP</h2>
        <motion.a href="#download" whileTap={{ scale: 0.97 }}>
          Download
        </motion.a>
      </div>
    </section>
  );
}
