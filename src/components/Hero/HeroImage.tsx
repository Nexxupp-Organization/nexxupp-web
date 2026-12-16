import styles from "./HeroImage.module.css";

const DEFAULT_SRC =
  "https://res.cloudinary.com/dzulab559/image/upload/v1796993428/Blossoms_at_Night_rngkfv.png";

interface HeroImageProps {
  /** Copy centred over the image. Omitted on pages that just want the photo. */
  overlay?: React.ReactNode;
  /** Photo URL; defaults to the blossom shot. */
  src?: string;
}

// Temporary home-hero media: a static blossom image (replaces the canvas
// ribbons). Drop the `media` prop to restore them. Reused as the panel
// image after the text on the Cortex mode heroes.
export default function HeroImage({ overlay, src = DEFAULT_SRC }: HeroImageProps) {
  return (
    <>
      <img
        className={styles.image}
        src={src}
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
    </>
  );
}
