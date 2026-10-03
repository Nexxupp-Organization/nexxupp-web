"use client";

import { motion } from "framer-motion";
import styles from "./HeroNews.module.css";

export default function HeroNews() {
  return (
    <section className={styles.hero}>
      <div className={styles.inner}>
        <motion.div
          className={styles.content}
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.6, ease: "easeOut" }}
        >
          <h1 className={styles.title}>News</h1>
          <p className={styles.subtitle}>
            Latest updates, announcements, and insights from our team.
          </p>
        </motion.div>
      </div>
    </section>
  );
}