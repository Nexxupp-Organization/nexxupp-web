import styles from "./HeroImage.module.css";

interface HeroImageProps {
  /** Copy centred over the image. Omitted on pages that just want the photo. */
  overlay?: React.ReactNode;
  /** Show the bottom-right photo credit. Defaults to on. */
  credit?: boolean;
}

// Temporary home-hero media: a static blossom image (replaces the canvas
// ribbons). Drop the `media` prop to restore them. Reused as the panel
// image after the text on the Cortex Companion hero.
export default function HeroImage({ overlay, credit = true }: HeroImageProps) {
  return (
    <>
      <img
        className={styles.image}
        src="https://res.cloudinary.com/dzulab559/image/upload/v1796993428/Blossoms_at_Night_rngkfv.png"
        alt=""
        aria-hidden="true"
      />
      {overlay && (
        <>
          {/* Soft vignette so the centred copy stays legible on the photo. */}
          <div className={styles.scrim} aria-hidden="true" />
          <p className={styles.overlay}>{overlay}</p>
        </>
      )}
      {credit && (
        <span className={styles.credit}>
          Created by{" "}
          <a
            className={styles.creditLink}
            href="https://www.lummi.ai/creator/tanzim"
            target="_blank"
            rel="noreferrer"
          >
            Tanzim
          </a>
        </span>
      )}
    </>
  );
}
