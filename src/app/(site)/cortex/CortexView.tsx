import Hero from "@/components/Hero/Hero";
import HeroImage from "@/components/Hero/HeroImage";
import CortexModeToggle from "./CortexModeToggle";
import { CORTEX_MODES, localizedCortexMode } from "./modes";

export default function CortexView({
  active,
  locale = "en",
}: {
  active: number;
  locale?: string;
}) {
  const mode = localizedCortexMode(CORTEX_MODES[active], locale);
  const isJa = locale === "ja";
  const isZh = locale === "zh-CN";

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
              mode.slug === "eon"
                ? isJa
                  ? "近日公開"
                  : isZh
                    ? "即将推出"
                    : "Coming soon"
                : isJa
                  ? `${mode.label}について詳しく見る`
                  : isZh
                    ? `详细了解 ${mode.label}`
                    : `Learn about ${mode.label}`
            }
          />
        }
      />
    </main>
  );
}
