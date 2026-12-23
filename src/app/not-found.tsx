import type { Metadata } from "next";
import BackButton from "@/components/BackButton/BackButton";
import { getServerLocale } from "@/features/i18n/server";
import styles from "./not-found.module.css";

export async function generateMetadata(): Promise<Metadata> {
  const locale = await getServerLocale();
  if (locale === "ko") {
    return {
      title: "페이지를 찾을 수 없습니다 \\ Nexxupp",
      description: "찾으시는 페이지가 존재하지 않습니다.",
    };
  }
  if (locale === "hi") {
    return {
      title: "पेज नहीं मिला \\ Nexxupp",
      description: "आप जिस पेज को खोज रहे हैं वह मौजूद नहीं है।",
    };
  }
  if (locale === "pt-BR") {
    return {
      title: "Página não encontrada \\ Nexxupp",
      description: "A página que você está procurando não existe.",
    };
  }
  if (locale === "de") {
    return {
      title: "Seite nicht gefunden \\ Nexxupp",
      description: "Die gesuchte Seite existiert nicht.",
    };
  }
  if (locale === "fr") {
    return {
      title: "Page introuvable \\ Nexxupp",
      description: "La page que vous recherchez n’existe pas.",
    };
  }
  if (locale === "es") {
    return {
      title: "Página no encontrada \\ Nexxupp",
      description: "La página que estás buscando no existe.",
    };
  }
  return {
    title: "Page not found \\ Nexxupp",
    description: "The page you were looking for doesn’t exist.",
  };
}

export default async function NotFound() {
  const locale = await getServerLocale();
  return (
    <main className={styles.main}>
      <p className={styles.code} aria-hidden="true">
        4<span className={styles.zero}>0</span>4
      </p>
      <h1 className={styles.heading}>
        {locale === "ko"
          ? "이 페이지는 존재하지 않습니다"
          : locale === "hi"
            ? "यह पेज मौजूद नहीं है"
            : locale === "pt-BR"
              ? "Esta página não existe"
              : locale === "de"
                ? "Diese Seite existiert nicht"
                : locale === "fr"
                  ? "Cette page n’existe pas"
                  : locale === "es"
                    ? "Esta página no existe"
                    : "This page doesn’t exist"}
      </h1>
      <BackButton />
    </main>
  );
}
