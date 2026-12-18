import { permanentRedirect } from "next/navigation";
import { localizePath } from "@/features/i18n/paths";
import { getServerLocale } from "@/features/i18n/server";

export default async function CortexPage() {
  const locale = await getServerLocale();
  permanentRedirect(localizePath(locale, "/cortex/companion"));
}
