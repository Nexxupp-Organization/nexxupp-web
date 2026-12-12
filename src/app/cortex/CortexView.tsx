import Hero from "@/components/Hero/Hero";
import HeroImage from "@/components/Hero/HeroImage";
import CortexModeToggle from "./CortexModeToggle";
import { CORTEX_MODES } from "./modes";

export default function CortexView({ active }: { active: number }) {
  const mode = CORTEX_MODES[active];
  // Companion shows the same blossom image as the home hero, in the panel
  // after its headline/subtitle text. Other modes remain text-only.
  const showPanel = mode.slug === "companion";

  return (
    <main>
      <Hero
        aboveHeader={<CortexModeToggle active={active} />}
        titleLines={[mode.headline]}
        subtitle={mode.subtitle}
        showPanel={showPanel}
        media={
          showPanel ? (
            <HeroImage overlay="Learn about Cortex Companion" credit={false} />
          ) : (
            undefined
          )
        }
      />
    </main>
  );
}
