import type { Metadata } from "next";
import Hero from "@/components/Hero/Hero";

export const metadata: Metadata = {
  title: "Jobs \\ Nexxupp",
};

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
