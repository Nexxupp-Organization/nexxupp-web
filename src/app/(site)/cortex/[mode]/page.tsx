import type { Metadata } from "next";
import { notFound } from "next/navigation";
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
  const index = cortexModeIndex(mode);
  if (index === -1) return {};
  return cortexModeMetadata(index);
}

export default async function CortexModePage({ params }: CortexModePageProps) {
  const { mode } = await params;
  const index = cortexModeIndex(mode);
  if (index === -1) notFound();
  return <CortexView active={index} />;
}
