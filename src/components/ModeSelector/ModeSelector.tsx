"use client";

import { motion } from "framer-motion";
import styles from "./ModeSelector.module.css";

interface ModeSelectorProps {
  modes: string[];
  value: number;
  onChange: (index: number) => void;
}

export default function ModeSelector({
  modes,
  value,
  onChange,
}: ModeSelectorProps) {
  return (
    <div className={styles.pill} role="group" aria-label="API type">
      {modes.map((mode, i) => (
        <motion.button
          key={mode}
          type="button"
          className={styles.modeBtn}
          aria-pressed={i === value}
          onClick={() => onChange(i)}
          initial={false}
          animate={{ color: i === value ? "#fff" : "#b5b5b5" }}
          transition={{ duration: 0.15 }}
        >
          {i === value && (
            <motion.span
              className={styles.circle}
              layoutId="api-mode-disc"
              transition={{ type: "spring", stiffness: 400, damping: 40 }}
            />
          )}
          <span className={styles.modeLabel}>{mode}</span>
        </motion.button>
      ))}
    </div>
  );
}
