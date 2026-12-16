import type { Metadata } from "next";
import BackButton from "@/components/BackButton/BackButton";
import styles from "./not-found.module.css";

export const metadata: Metadata = {
  title: "Page not found \\ Nexxupp",
  description: "The page you were looking for doesn’t exist.",
};

export default function NotFound() {
  return (
    <main className={styles.main}>
      <p className={styles.code} aria-hidden="true">
        4<span className={styles.zero}>0</span>4
      </p>
      <h1 className={styles.heading}>This page doesn’t exist</h1>
      <BackButton />
    </main>
  );
}
