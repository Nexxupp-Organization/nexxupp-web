import type { Metadata } from "next";
import { Suspense } from "react";
import ResetPassword from "@/features/auth/components/ResetPassword";
import styles from "@/features/auth/components/AuthPage.module.css";

export const metadata: Metadata = {
  title: "Reset password — Nexxupp",
  description: "Choose a new password for your Nexxupp account.",
};

export default function ResetPasswordPage() {
  return (
    <main className={styles.page}>
      <Suspense>
        <ResetPassword />
      </Suspense>
    </main>
  );
}
