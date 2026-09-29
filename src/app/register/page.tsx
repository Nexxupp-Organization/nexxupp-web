import type { Metadata } from "next";
import AuthPage from "@/features/auth/components/AuthPage";
import styles from "@/features/auth/components/AuthPage.module.css";

export const metadata: Metadata = {
  title: "Sign up — Nexxupp",
  description: "Create your Nexxupp account.",
};

export default function RegisterPage() {
  return (
    <main className={styles.page}>
      <AuthPage mode="register" />
    </main>
  );
}
