import styles from "./NewsFeatureSkeleton.module.css";

/**
 * Home-page feature loader template: large cover tile with a title line and
 * tag/date bars underneath. Shared by the home "Latest" feature and the
 * /news hero panel so both show the same loading placeholder.
 */
export default function NewsFeatureSkeleton({
  className = "",
  bodyClassName = "",
}: {
  className?: string;
  bodyClassName?: string;
}) {
  return (
    <div
      className={`${styles.feature} ${className}`}
      aria-hidden="true"
    >
      <div className={styles.thumb} />
      <div className={`${styles.body} ${bodyClassName}`}>
        <span className={styles.line} />
        <span className={styles.meta}>
          <span className={styles.tag} />
          <span className={styles.date} />
        </span>
      </div>
    </div>
  );
}
