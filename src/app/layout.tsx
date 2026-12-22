import type { Metadata } from "next";
import { Inter } from "next/font/google";
import LocaleSync from "@/features/i18n/LocaleSync";
import { localizedMetadata } from "@/features/i18n/metadata";
import { getServerLocale } from "@/features/i18n/server";
import "./globals.css";

const inter = Inter({
  subsets: ["latin"],
  variable: "--font-inter",
});

const ICONS: Metadata["icons"] = {
  icon: [
    { url: "/favicon-16x16.png", sizes: "16x16", type: "image/png" },
    { url: "/favicon-32x32.png", sizes: "32x32", type: "image/png" },
  ],
  apple: [
    { url: "/favicon-192x192.png", sizes: "192x192", type: "image/png" },
  ],
  other: [
    { rel: "manifest", url: "/site.webmanifest" },
    { rel: "icon", url: "/favicon.ico", sizes: "any" },
  ],
};

export async function generateMetadata(): Promise<Metadata> {
  const metadata = await localizedMetadata(
    {
      title: "Nexxupp Web",
      description: "Nexxupp web application",
    },
    {
      title: "Nexxupp ウェブ",
      description: "Nexxuppのウェブアプリケーション",
    },
    {
      title: "Nexxupp 网页",
      description: "Nexxupp 网页应用",
    },
    {
      title: "Nexxupp 웹",
      description: "Nexxupp 웹 애플리케이션",
    },
    {
      title: "Nexxupp वेब",
      description: "Nexxupp वेब एप्लिकेशन",
    },
    {
      title: "Nexxupp Web",
      description: "Aplicativo web da Nexxupp",
    },
    {
      title: "Nexxupp Web",
      description: "Nexxupp-Webanwendung",
    },
    {
      title: "Nexxupp Web",
      description: "Application web Nexxupp",
    },
    {
      title: "Nexxupp Web",
      description: "Aplicación web de Nexxupp",
    }
  );
  return { ...metadata, icons: ICONS };
}

export default async function RootLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  const locale = await getServerLocale();
  return (
    <html lang={locale} className={`${inter.className} ${inter.variable}`}>
      <body className="min-h-screen bg-black text-white antialiased">
        <LocaleSync />
        {children}
      </body>
    </html>
  );
}
