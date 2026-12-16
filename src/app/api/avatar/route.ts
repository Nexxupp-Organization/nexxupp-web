import { NextResponse } from "next/server";
import { PROFILE_IMAGES } from "@/components/Navbar/profileImages";

// Redirect to a random profile image on every request. The navbar points at
// this URL, so each page load gets a fresh avatar without any client-side
// image swapping (and without making every page render per request).
export const dynamic = "force-dynamic";

export function GET() {
  const src =
    PROFILE_IMAGES[Math.floor(Math.random() * PROFILE_IMAGES.length)];
  return NextResponse.redirect(src, {
    status: 307,
    headers: { "Cache-Control": "no-store" },
  });
}
