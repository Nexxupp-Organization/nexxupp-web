"use client";

import Link from "next/link";
import type { ComponentProps } from "react";
import { localizePath } from "./paths";
import { useLocale } from "./useLocale";

/** Next.js Link that prefixes internal hrefs with the active locale. */
export default function LocalizedLink({
  href,
  ...props
}: ComponentProps<typeof Link>) {
  const { locale } = useLocale();
  const localizedHref =
    typeof href === "string" ? localizePath(locale, href) : href;
  return <Link href={localizedHref} {...props} />;
}
