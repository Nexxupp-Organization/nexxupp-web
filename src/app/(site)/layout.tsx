import Navbar from "@/components/Navbar/Navbar";
import BackToTop from "@/components/BackToTop/BackToTop";

/**
 * Chrome for the public site. Kept out of the root layout so the 404 page
 * (rendered above this group) can stand alone without navbar or back-to-top.
 */
export default function SiteLayout({
  children,
}: {
  children: React.ReactNode;
}) {
  return (
    <>
      <Navbar />
      {children}
      <BackToTop />
    </>
  );
}
