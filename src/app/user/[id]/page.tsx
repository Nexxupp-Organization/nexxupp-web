import type { Metadata } from "next";
import ProfilePage from "@/features/auth/components/ProfilePage";

export const metadata: Metadata = {
  title: "User profile — Nexxupp",
  description: "View a Nexxupp user profile.",
};

export default async function UserRoute({
  params,
}: {
  params: Promise<{ id: string }>;
}) {
  const { id } = await params;
  return (
    <main>
      <ProfilePage userId={id} />
    </main>
  );
}
