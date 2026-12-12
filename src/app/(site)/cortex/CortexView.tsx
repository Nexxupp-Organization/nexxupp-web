import Hero from "@/components/Hero/Hero";
import HeroImage from "@/components/Hero/HeroImage";
import Cta from "@/components/Cta/Cta";
import BenefitRow from "./BenefitRow/BenefitRow";
import PrivacySplit from "./PrivacySplit/PrivacySplit";
import WhyDifferent from "./WhyDifferent";
import BenefitGrid from "./BenefitGrid";
import ModeLinks from "./ModeLinks";
import CompanionFaq from "./CompanionFaq";
import CortexModeToggle from "./CortexModeToggle";
import { CORTEX_MODES } from "./modes";

export default function CortexView({ active }: { active: number }) {
  const mode = CORTEX_MODES[active];
  // Companion carries the full page (image, benefits, trust, FAQ, CTA).
  // Other modes remain text-only until their content is written.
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
            <HeroImage overlay="Learn about Cortex Companion" credit={false} />
          ) : (
            undefined
          )
        }
      />
      {isCompanion && (
        <>
          <BenefitRow />
          <PrivacySplit />
          <WhyDifferent />
          <BenefitGrid />
          <ModeLinks active={active} />
          <CompanionFaq />
          <Cta
            title="Give it a week. It’ll know your work."
            href="/api"
            label="Get API access"
          />
        </>
      )}
    </main>
  );
}
