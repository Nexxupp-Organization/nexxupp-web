/**
 * Shared, deterministic artwork for products that have no uploaded image.
 * Keeps a product's tile and detail panel on the same visual identity.
 */

const GRADIENTS = [
  "linear-gradient(135deg, #1b2a4a, #070a12 62%, #000)",
  "radial-gradient(circle at 32% 22%, #3a2a66, #0a0614 68%, #000)",
  "linear-gradient(135deg, #0d3a2d, #030b08 70%, #000)",
  "linear-gradient(135deg, #3a210d, #0d0602 70%, #000)",
  "linear-gradient(135deg, #2b0f2b, #0a030a 70%, #000)",
  "linear-gradient(135deg, #14202e, #04070b 70%, #000)",
];

export function productGradient(slug: string): string {
  let h = 0;
  for (let i = 0; i < slug.length; i++) {
    h = (h * 31 + slug.charCodeAt(i)) >>> 0;
  }
  return GRADIENTS[h % GRADIENTS.length];
}

export function productInitial(name: string): string {
  return name.trim().charAt(0).toUpperCase() || "?";
}
