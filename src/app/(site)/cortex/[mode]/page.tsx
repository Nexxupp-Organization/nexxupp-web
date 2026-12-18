import type { Metadata } from "next";
import { notFound } from "next/navigation";
import { getServerLocale } from "@/features/i18n/server";
import CortexView from "../CortexView";
import { CORTEX_MODES, cortexModeIndex, cortexModeMetadata } from "../modes";

interface CortexModePageProps {
  params: Promise<{ mode: string }>;
}

export function generateStaticParams() {
  return CORTEX_MODES.map((mode) => ({ mode: mode.slug }));
}

export async function generateMetadata({
  params,
}: CortexModePageProps): Promise<Metadata> {
  const { mode } = await params;
  const locale = await getServerLocale();
  const index = cortexModeIndex(mode);
  if (index === -1) return {};
  return cortexModeMetadata(index, locale);
}

export default async function CortexModePage({ params }: CortexModePageProps) {
  const { mode } = await params;
  const locale = await getServerLocale();
  const index = cortexModeIndex(mode);
  if (index === -1) notFound();
  return <CortexView active={index} locale={locale} />;
}
