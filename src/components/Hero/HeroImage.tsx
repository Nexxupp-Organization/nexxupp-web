import Image from "next/image";
import { isWinterLogoSeason } from "@/lib/seasonal-logo";
import styles from "./HeroImage.module.css";

const DEFAULT_SRC =
  "https://res.cloudinary.com/dzulab559/image/upload/v1796993428/Blossoms_at_Night_rngkfv.png";

const WINTER_SRC =
  "https://res.cloudinary.com/dzulab559/image/upload/v1798036777/hero-winter_vyvjud.png";

export function getHeroImageSrc(date: Date = new Date()): string {
  return isWinterLogoSeason(date) ? WINTER_SRC : DEFAULT_SRC;
}

interface HeroImageProps {
  /** Copy centred over the image. Omitted on pages that just want the photo. */
  overlay?: React.ReactNode;
  /** Photo URL; defaults to the blossom shot. */
  src?: string;
  /** Darken the photo behind the overlay copy (default true). */
  scrim?: boolean;
}

// Temporary home-hero media: a static blossom image (replaces the canvas
// ribbons). Drop the `media` prop to restore them. Reused as the panel
// image after the text on the Cortex mode heroes.
export default function HeroImage({
  overlay,
  src,
  scrim = true,
}: HeroImageProps) {
  const resolvedSrc = src ?? getHeroImageSrc();
  return (
    <>
      <Image
        className={styles.image}
        src={resolvedSrc}
        alt=""
        aria-hidden="true"
        fill
        priority
        sizes="100vw"
      />
      {overlay && (
        <>
          {/* Soft vignette so the centred copy stays legible on the photo. */}
          {scrim && <div className={styles.scrim} aria-hidden="true" />}
          <p className={styles.overlay}>{overlay}</p>
        </>
      )}
    </>
  );
}
