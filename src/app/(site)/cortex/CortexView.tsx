import Hero from "@/components/Hero/Hero";
import HeroImage from "@/components/Hero/HeroImage";
import CortexModeToggle from "./CortexModeToggle";
import { CORTEX_MODES } from "./modes";

export default function CortexView({ active }: { active: number }) {
  const mode = CORTEX_MODES[active];
  // Companion keeps the hero image; other modes are text-only.
  const isCompanion = mode.slug === "companion";

  return (
    <main>
      <Hero
        aboveHeader={<CortexModeToggle active={active} />}
        titleLines={[mode.headline]}
        subtitle={mode.subtitle}
        showPanel={isCompanion}
        media={
          isCompanion ? (
            <HeroImage overlay="Learn about Cortex Companion" />
          ) : (
            undefined
          )
        }
      />
    </main>
  );
}
