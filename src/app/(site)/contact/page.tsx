import type { Metadata } from "next";
import { localizedMetadata } from "@/features/i18n/metadata";
import Footer from "@/components/Footer/Footer";
import ContactHero from "./ContactHero";

export async function generateMetadata(): Promise<Metadata> {
  return localizedMetadata(
    { title: "Contact \\ Nexxupp" },
    { title: "お問い合わせ \\ Nexxupp" },
    { title: "联系我们 \\ Nexxupp" },
    { title: "문의하기 \\ Nexxupp" },
    { title: "संपर्क करें \\ Nexxupp" },
    { title: "Contato \\ Nexxupp" },
    { title: "Kontakt \\ Nexxupp" },
    { title: "Contact \\ Nexxupp" },
    { title: "Contacto \\ Nexxupp" }
  );
}

export default function ContactPage() {
  return (
    <main>
      <ContactHero />
      <Footer />
    </main>
  );
}
