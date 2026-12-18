import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";
import Hero from "@/components/Hero/Hero";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    { title: "Jobs \\ Nexxupp" },
    { title: "求人 \\ Nexxupp" }
  );
}

export default function JobsPage() {
  return (
    <main>
      <Hero
        showPanel={false}
        titleLines={["Careers at Nexxupp"]}
        subtitle="Join our team and help build a more dependable future with AI."
      />
    </main>
  );
}
