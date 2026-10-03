import type { Metadata } from "next";
import ProfilePage from "@/features/auth/components/ProfilePage";

export const metadata: Metadata = {
  title: "Your profile — Nexxupp",
  description: "View and update your Nexxupp profile.",
};

export default function ProfileRoute() {
  return (
    <main>
      <ProfilePage canonicalize />
    </main>
  );
}
