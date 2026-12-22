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
  const isKo = locale === "ko";
  const isHi = locale === "hi";
  const isPt = locale === "pt-BR";
  const isDe = locale === "de";
  const isFr = locale === "fr";
  const isEs = locale === "es";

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
                    : isKo
                      ? "곧 출시 예정"
                      : isHi
                        ? "जल्द आ रहा है"
                        : isPt
                          ? "Em breve"
                          : isDe
                            ? "Demnächst verfügbar"
                            : isFr
                              ? "Bientôt disponible"
                              : isEs
                                ? "Próximamente"
                                : "Coming soon"
                : isJa
                  ? `${mode.label}について詳しく見る`
                  : isZh
                    ? `详细了解 ${mode.label}`
                    : isKo
                      ? `${mode.label} 자세히 알아보기`
                      : isHi
                        ? `${mode.label} के बारे में जानें`
                        : isPt
                          ? `Saiba mais sobre ${mode.label}`
                          : isDe
                            ? `Mehr über ${mode.label} erfahren`
                            : isFr
                              ? `En savoir plus sur ${mode.label}`
                              : isEs
                                ? `Conoce más sobre ${mode.label}`
                                : `Learn about ${mode.label}`
            }
          />
        }
      />
    </main>
  );
}
