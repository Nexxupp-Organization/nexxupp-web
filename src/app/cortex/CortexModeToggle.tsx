"use client";

import ModeSelector from "@/components/ModeSelector/ModeSelector";
import { CORTEX_MODES, cortexModeHref } from "./modes";

export default function CortexModeToggle({ active }: { active: number }) {
  return (
    <ModeSelector
      modes={CORTEX_MODES.map((mode) => mode.label)}
      hrefs={CORTEX_MODES.map((mode) => cortexModeHref(mode.slug))}
      value={active}
      label="Cortex product"
    />
  );
}
