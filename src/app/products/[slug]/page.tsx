import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import ProductCard from "@/components/ProductCard/ProductCard";
import Cta from "@/components/Cta/Cta";
import Footer from "@/components/Footer/Footer";
import { getProductBySlug, getProducts } from "@/features/products/api";
import type {
  PublicProductDetail,
  PublicProductSummary,
} from "@/features/products/types";
import { productGradient, productInitial } from "@/features/products/visual";
import styles from "./page.module.css";

const REVALIDATE = 60;
type Params = { slug: string };

async function resolveProduct(
  slug: string
): Promise<PublicProductDetail | null> {
  try {
    return await getProductBySlug(slug, { next: { revalidate: REVALIDATE } });
  } catch {
    return null;
  }
}

async function relatedProducts(
  slug: string
): Promise<PublicProductSummary[]> {
  try {
    const res = await getProducts({ next: { revalidate: REVALIDATE } });
    return res.products.filter((p) => p.slug !== slug).slice(0, 2);
  } catch {
    return [];
  }
}

/** Turn a YouTube/Vimeo watch URL into an embeddable player URL. */
function embedVideoUrl(url: string, provider: string): string | null {
  if (provider === "youtube") {
    if (url.includes("youtu.be/")) {
      const id = url.split("youtu.be/")[1];
      return id ? `https://www.youtube.com/embed/${id}` : null;
    }
    if (url.includes("watch?v=")) {
      const id = url.split("watch?v=")[1]?.split("&")[0];
      return id ? `https://www.youtube.com/embed/${id}` : null;
    }
    return url;
  }
  if (provider === "vimeo") {
    if (url.includes("vimeo.com/")) {
      const id = url.split("vimeo.com/")[1]?.split("/")[0];
      return id ? `https://player.vimeo.com/video/${id}` : null;
    }
    return url;
  }
  return null;
}

export async function generateMetadata({
  params,
}: {
  params: Promise<Params>;
}): Promise<Metadata> {
  const { slug } = await params;
  const product = await resolveProduct(slug);
  if (!product) return { title: "Product not found — Nexxupp" };

  const title = product.seo_title || `${product.name} — Nexxupp`;
  const description =
    product.seo_description ||
    product.tagline ||
    product.description ||
    undefined;
  const image =
    product.og_image ?? product.hero_image ?? product.card_image ?? undefined;

  return {
    title,
    description,
    openGraph: { title, description, images: image ? [image] : undefined },
  };
}

export default async function ProductPage({
  params,
}: {
  params: Promise<Params>;
}) {
  const { slug } = await params;
  const product = await resolveProduct(slug);
  if (!product) notFound();

  const related = await relatedProducts(slug);
  const media = product.media ?? [];
  const images = media.filter((item) => item.kind === "image");
  const videos = media.filter((item) => item.kind === "video");
  const cover = product.hero_image ?? product.card_image;

  return (
    <main className={styles.page}>
      <div className={styles.inner}>
        <Link href="/products" className={styles.back}>
          <svg
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="2"
            aria-hidden="true"
          >
            <path d="m15 18-6-6 6-6" />
          </svg>
          All products
        </Link>

        <div className={styles.hero}>
          <div className={styles.metaRow}>
            {product.tag && <span className={styles.tag}>{product.tag}</span>}
            {product.is_live && (
              <span className={styles.live}>
                <i aria-hidden="true" />
                Live now
              </span>
            )}
          </div>

          <h1 className={styles.title}>{product.name}</h1>
          {product.tagline && (
            <p className={styles.tagline}>{product.tagline}</p>
          )}
          {product.description && (
            <p className={styles.lede}>{product.description}</p>
          )}

          <div className={styles.actions}>
            <Link href="/register" className={styles.primary}>
              Create your account
            </Link>
            {product.app_url && (
              <a
                href={product.app_url}
                className={styles.secondary}
                target="_blank"
                rel="noopener noreferrer"
              >
                Open app
              </a>
            )}
            {product.docs_url && (
              <a
                href={product.docs_url}
                className={styles.secondary}
                target="_blank"
                rel="noopener noreferrer"
              >
                Documentation
              </a>
            )}
          </div>
        </div>
      </div>

      <div className={styles.panelWrap}>
        <div
          className={styles.panel}
          style={
            cover ? undefined : { backgroundImage: productGradient(product.slug) }
          }
        >
          {cover ? (
            <img className={styles.cover} src={cover} alt={product.name} />
          ) : (
            <span className={styles.monogram} aria-hidden="true">
              {productInitial(product.name)}
            </span>
          )}
        </div>
      </div>

      {product.features.length > 0 && (
        <section className={styles.section} aria-labelledby="features-heading">
          <h2 id="features-heading" className={styles.sectionTitle}>
            What you get
          </h2>
          <ul className={styles.features}>
            {product.features.map((feature) => (
              <li key={feature} className={styles.feature}>
                <span className={styles.check} aria-hidden="true">
                  <svg
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="3"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  >
                    <polyline points="20 6 9 17 4 12" />
                  </svg>
                </span>
                <span>{feature}</span>
              </li>
            ))}
          </ul>
        </section>
      )}

      {product.long_description && (
        <section className={styles.section} aria-label="About this product">
          {/* Admin-authored rich HTML, same trust level as news content. */}
          <div
            className={styles.prose}
            dangerouslySetInnerHTML={{ __html: product.long_description }}
          />
        </section>
      )}

      {images.length > 0 && (
        <section className={styles.section} aria-labelledby="gallery-heading">
          <h2 id="gallery-heading" className={styles.sectionTitle}>
            Gallery
          </h2>
          <div className={styles.gallery}>
            {images.map((item) => (
              <figure key={item.id} className={styles.figure}>
                <img
                  src={item.url}
                  alt={item.alt_text ?? product.name}
                  loading="lazy"
                />
                {item.caption && <figcaption>{item.caption}</figcaption>}
              </figure>
            ))}
          </div>
        </section>
      )}

      {videos.length > 0 && (
        <section className={styles.section} aria-labelledby="video-heading">
          <h2 id="video-heading" className={styles.sectionTitle}>
            Video
          </h2>
          <div className={styles.videos}>
            {videos.map((item) => {
              const embed = embedVideoUrl(item.url, item.provider);
              return (
                <figure key={item.id} className={styles.figure}>
                  {embed ? (
                    <div className={styles.videoFrame}>
                      <iframe
                        src={embed}
                        title={item.alt_text ?? product.name}
                        allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
                        allowFullScreen
                      />
                    </div>
                  ) : (
                    <video
                      src={item.url}
                      controls
                      className={styles.video}
                    />
                  )}
                  {item.caption && <figcaption>{item.caption}</figcaption>}
                </figure>
              );
            })}
          </div>
        </section>
      )}

      {related.length > 0 && (
        <section className={styles.section} aria-labelledby="related-heading">
          <h2 id="related-heading" className={styles.sectionTitle}>
            More from Nexxupp
          </h2>
          <div className={styles.relatedGrid}>
            {related.map((item) => (
              <ProductCard key={item.slug} product={item} />
            ))}
          </div>
        </section>
      )}

      <Cta />
      <Footer />
    </main>
  );
}
