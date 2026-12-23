import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    { title: "Company \\ Nexxupp" },
    { title: "会社概要 \\ Nexxupp" },
    { title: "公司简介 \\ Nexxupp" },
    { title: "회사 소개 \\ Nexxupp" },
    { title: "कंपनी \\ Nexxupp" },
    { title: "Empresa \\ Nexxupp" },
    { title: "Unternehmen \\ Nexxupp" },
    { title: "Entreprise \\ Nexxupp" },
    { title: "Empresa \\ Nexxupp" }
  );
}

// Placeholder route. The company page will be built later.
export default function CompanyPage() {
  return <main />;
}
