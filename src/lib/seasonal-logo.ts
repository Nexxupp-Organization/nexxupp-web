export const DEFAULT_SITE_LOGO = {
  src: "/nexxupp-logo.png",
  width: 364,
  height: 87,
} as const;

export const WINTER_SITE_LOGO = {
  src: "/winter-logo.png",
  width: 828,
  height: 251,
} as const;

/** Winter branding runs for the whole of December and resets in January. */
export function isWinterLogoSeason(date: Date = new Date()): boolean {
  return date.getMonth() === 11;
}

/** Active site wordmark for the given date. */
export function getSiteLogo(date: Date = new Date()) {
  return isWinterLogoSeason(date) ? WINTER_SITE_LOGO : DEFAULT_SITE_LOGO;
}
