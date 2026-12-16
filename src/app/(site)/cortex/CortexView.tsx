import Hero from "@/components/Hero/Hero";
import HeroImage from "@/components/Hero/HeroImage";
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
        media={
          <HeroImage
            src="https://res.cloudinary.com/dzulab559/image/upload/v1797456407/Abstract_Vortex_e6xrcy.png"
            overlay={
              mode.slug === "eon" ? "Coming soon" : `Learn about ${mode.label}`
            }
          />
        }
      />
    </main>
  );
}
