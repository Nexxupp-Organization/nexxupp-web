import type { Metadata } from "next";
import { Suspense } from "react";
import VerifyEmail from "@/features/auth/components/VerifyEmail";
import styles from "@/features/auth/components/AuthPage.module.css";

export const metadata: Metadata = {
  title: "Verify email — Nexxupp",
  description: "Confirm your Nexxupp account email address.",
};

export default function VerifyPage() {
  return (
    <main className={styles.page}>
      <Suspense>
        <VerifyEmail />
      </Suspense>
    </main>
  );
}
