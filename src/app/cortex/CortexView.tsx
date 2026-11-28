import Hero from "@/components/Hero/Hero";
import CompanionMotion from "./CompanionMotion";
import CortexModeToggle from "./CortexModeToggle";
import { CORTEX_MODES } from "./modes";

export default function CortexView({ active }: { active: number }) {
  const mode = CORTEX_MODES[active];

  return (
    <main>
      <Hero
        aboveHeader={<CortexModeToggle active={active} />}
        titleLines={[mode.headline]}
        subtitle={mode.subtitle}
        showPanel={false}
      />
      {mode.slug === "companion" && <CompanionMotion />}
    </main>
  );
}
