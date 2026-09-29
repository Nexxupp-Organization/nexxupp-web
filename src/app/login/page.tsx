import type { Metadata } from "next";
import AuthPage from "@/features/auth/components/AuthPage";
import styles from "@/features/auth/components/AuthPage.module.css";

export const metadata: Metadata = {
  title: "Log in — Nexxupp",
  description: "Sign into your Nexxupp account.",
};

export default function LoginPage() {
  return (
    <main className={styles.page}>
      <AuthPage mode="login" />
    </main>
  );
}
