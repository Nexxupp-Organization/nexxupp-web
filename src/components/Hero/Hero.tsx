"use client";

import { useEffect, useRef, useState, type CSSProperties } from "react";
import LocalizedLink from "@/features/i18n/LocalizedLink";
import { useLocale } from "@/features/i18n/useLocale";
import styles from "./Hero.module.css";

// Soft, slow silvery ribbons that drift across the dark panel.
// Ported from the reference (raw canvas — per-frame path drawing
// provably can't be expressed with Framer Motion).
const LINES = 28;

function draw(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  t: number
) {
  ctx.clearRect(0, 0, w, h);
  ctx.lineCap = "round";

  // One horizontal fade reused by every ribbon: the lines dissolve into
  // the panel edges instead of being cut off by a hard stroke.
  const fade = ctx.createLinearGradient(0, 0, w, 0);
  fade.addColorStop(0, "rgba(215,220,232,0)");
  fade.addColorStop(0.16, "rgba(215,220,232,1)");
  fade.addColorStop(0.84, "rgba(215,220,232,1)");
  fade.addColorStop(1, "rgba(215,220,232,0)");
  ctx.strokeStyle = fade;

  for (let i = 0; i < LINES; i++) {
    const p = i / LINES;
    // Brighter and slightly thicker in the middle of the stack, so the
    // ribbons read as depth rather than a flat set of parallel lines.
    const edge = Math.sin(p * Math.PI);
    ctx.globalAlpha = 0.03 + 0.1 * edge;
    ctx.lineWidth = 0.6 + 0.8 * edge;
    ctx.beginPath();
    for (let x = 0; x <= w; x += 8) {
      const nx = x / w;
      const y =
        h * (0.55 + p * 0.22) -
        Math.sin(nx * 3.2 + t * 0.0003 + p * 2.4) * h * 0.09 * (1 - nx * 0.4) -
        Math.pow(nx, 2.2) * h * 0.12 +
        Math.sin(nx * 7 - t * 0.0002 + i) * 3;
      if (x === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.stroke();
  }

  ctx.globalAlpha = 1;
}

interface HeroProps {
  titleLines?: React.ReactNode[];
  subtitle?: React.ReactNode;
  media?: React.ReactNode;
  belowHeader?: React.ReactNode;
  /** Rendered above the headline/subtitle row. */
  aboveHeader?: React.ReactNode;
  /** Render only the headline/subtitle, without the media panel. */
  showPanel?: boolean;
  /** Let the media panel size to its content instead of the fixed height. */
  panelAuto?: boolean;
  /**
   * On small screens, let the hero take the rest of the first screen so the
   * section below starts past the fold instead of peeking in.
   */
  fillViewport?: boolean;
}

export default function Hero({
  titleLines,
  subtitle,
  media,
  belowHeader,
  aboveHeader,
  showPanel = true,
  panelAuto = false,
  fillViewport = false,
}: HeroProps) {
  const { locale } = useLocale();
  const resolvedTitleLines = titleLines ?? (locale === "ja" ? [
    <LocalizedLink key="1" href="/news?tag=research">研究</LocalizedLink>,
    "し、",
    <LocalizedLink key="2" href="/news?tag=build">構築</LocalizedLink>,
    "するAI",
    <br key="break" />,
    "より確かな未来のために",
  ] : locale === "zh-CN" ? [
    <LocalizedLink key="1" href="/news?tag=research">研究</LocalizedLink>,
    "并",
    <LocalizedLink key="2" href="/news?tag=build">构建</LocalizedLink>,
    " AI",
    <br key="break" />,
    "为了更可靠的未来",
  ] : locale === "ko" ? [
    <LocalizedLink key="1" href="/news?tag=research">연구</LocalizedLink>,
    "하고 ",
    <LocalizedLink key="2" href="/news?tag=build">구축</LocalizedLink>,
    "하는 AI",
    <br key="break" />,
    "더 신뢰할 수 있는 미래를 위해",
  ] : locale === "hi" ? [
    <LocalizedLink key="1" href="/news?tag=research">रिसर्च</LocalizedLink>,
    " और ",
    <LocalizedLink key="2" href="/news?tag=build">बिल्ड</LocalizedLink>,
    " करने वाला AI",
    <br key="break" />,
    "एक ज़्यादा भरोसेमंद भविष्य के लिए",
  ] : locale === "pt-BR" ? [
    <LocalizedLink key="1" href="/news?tag=research">Pesquisando</LocalizedLink>,
    " e ",
    <LocalizedLink key="2" href="/news?tag=build">construindo</LocalizedLink>,
    " IA",
    <br key="break" />,
    "para um futuro mais confiável",
  ] : locale === "de" ? [
    "KI ",
    <LocalizedLink key="1" href="/news?tag=research">erforschen</LocalizedLink>,
    " und ",
    <LocalizedLink key="2" href="/news?tag=build">bauen</LocalizedLink>,
    <br key="break" />,
    "für eine verlässlichere Zukunft",
  ] : locale === "fr" ? [
    <LocalizedLink key="1" href="/news?tag=research">Rechercher</LocalizedLink>,
    " et ",
    <LocalizedLink key="2" href="/news?tag=build">construire</LocalizedLink>,
    " l’IA",
    <br key="break" />,
    "pour un avenir plus fiable",
  ] : locale === "es" ? [
    <LocalizedLink key="1" href="/news?tag=research">Investigando</LocalizedLink>,
    " y ",
    <LocalizedLink key="2" href="/news?tag=build">construyendo</LocalizedLink>,
    " IA",
    <br key="break" />,
    "para un futuro más fiable",
  ] : [
    <LocalizedLink key="1" href="/news?tag=research">Researching</LocalizedLink>,
    " and ",
    <LocalizedLink key="2" href="/news?tag=build">building</LocalizedLink>,
    " AI",
    <br key="break" />,
    "for a more dependable future",
  ]);
  const resolvedSubtitle = subtitle ?? (locale === "ja" ? (
    <>
      AIは世界を変革します。私たちは、その変革がすべての人に恩恵をもたらす
      未来に向けて取り組んでいます。
    </>
  ) : locale === "zh-CN" ? (
    <>
      AI 将改变世界。我们正致力于构建一个让这场变革惠及每个人的未来。
    </>
  ) : locale === "ko" ? (
    <>
      AI는 세상을 바꿀 것입니다. 우리는 그 변화가 모두에게 혜택이 돌아가는
      미래를 만들어 가고 있습니다.
    </>
  ) : locale === "hi" ? (
    <>
      AI दुनिया को बदल देगा। हम एक ऐसे भविष्य की दिशा में काम कर रहे हैं जहाँ
      यह बदलाव हर किसी के लिए फ़ायदेमंद हो।
    </>
  ) : locale === "pt-BR" ? (
    <>
      A IA vai transformar o mundo. Estamos construindo um futuro em que essa
      transformação beneficia todos.
    </>
  ) : locale === "de" ? (
    <>
      KI wird die Welt verändern. Wir arbeiten auf eine Zukunft hin, in der
      dieser Wandel allen zugutekommt.
    </>
  ) : locale === "fr" ? (
    <>
      L’IA va transformer le monde. Nous travaillons à un avenir où cette
      transformation profite à tous.
    </>
  ) : locale === "es" ? (
    <>
      La IA transformará el mundo. Estamos trabajando para un futuro en el que
      esa transformación beneficie a todos.
    </>
  ) : (
    <>
      AI will transform the world. We are building toward a future where
      that transformation benefits everyone.
    </>
  ));
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const panelRef = useRef<HTMLDivElement>(null);
  const [mediaAspect, setMediaAspect] = useState<string | null>(null);

  // On desktop, match the panel's aspect ratio to the loaded hero image so the
  // whole image fits edge-to-edge without cropping. Mobile keeps the fixed
  // panel height and cover crop.
  useEffect(() => {
    if (!showPanel || panelAuto || media === undefined) return;
    const panel = panelRef.current;
    if (!panel) return;

    const update = () => {
      const img = panel.querySelector("img");
      if (img && img.naturalWidth > 0 && img.naturalHeight > 0) {
        setMediaAspect(`${img.naturalWidth} / ${img.naturalHeight}`);
      } else {
        setMediaAspect(null);
      }
    };

    update();
    const onLoad = () => update();
    panel.addEventListener("load", onLoad, true);
    const observer = new MutationObserver(update);
    observer.observe(panel, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ["src", "srcset"],
    });
    return () => {
      panel.removeEventListener("load", onLoad, true);
      observer.disconnect();
    };
  }, [media, showPanel, panelAuto]);

  useEffect(() => {
    if (media !== undefined || !showPanel) return;
    // Asserted once after the guards: closures below capture these, so
    // they need non-null declared types (control-flow narrowing alone
    // does not persist into nested function scopes here).
    const el = canvasRef.current as HTMLCanvasElement | null;
    if (!el) return;
    const canvas = el as HTMLCanvasElement;
    const context = canvas.getContext("2d") as CanvasRenderingContext2D | null;
    if (!context) return;
    const ctx = context as CanvasRenderingContext2D;
    const reduce = window.matchMedia(
      "(prefers-reduced-motion: reduce)"
    ).matches;
    let raf = 0;
    let w = 0;
    let h = 0;

    function resize() {
      const dpr = Math.min(window.devicePixelRatio || 1, 2);
      w = canvas.clientWidth;
      h = canvas.clientHeight;
      canvas.width = w * dpr;
      canvas.height = h * dpr;
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    }

    function onResize() {
      resize();
      draw(ctx, w, h, 0);
    }

    function loop(t: number) {
      draw(ctx, w, h, t);
      raf = requestAnimationFrame(loop);
    }

    resize();
    if (reduce) draw(context, w, h, 0);
    else raf = requestAnimationFrame(loop);
    window.addEventListener("resize", onResize);
    // The tile's height comes from the flex layout, so it can change without a
    // window resize (font load, rotation). Keep the bitmap matched to it.
    const ro = new ResizeObserver(onResize);
    ro.observe(canvas);
    return () => {
      ro.disconnect();
      window.removeEventListener("resize", onResize);
      cancelAnimationFrame(raf);
    };
  }, [media, showPanel]);

  return (
    <section className={`${styles.hero} ${fillViewport ? styles.fillViewport : ""}`}>
      <div className={styles.heroInner}>
        {aboveHeader && (
          <div className={styles.aboveHeader}>{aboveHeader}</div>
        )}
        <div className={styles.heroTop}>
          <h1>{resolvedTitleLines}</h1>
        <p>{resolvedSubtitle}</p>
        </div>
        {belowHeader}
        {showPanel && (
          <div
            ref={panelRef}
            className={`${styles.panel} ${
              belowHeader ? styles.panelAfterFilter : ""
            } ${panelAuto ? styles.panelAuto : ""} ${
              mediaAspect && media !== undefined && !panelAuto
                ? styles.panelMediaFit
                : ""
            }`}
            style={
              mediaAspect && media !== undefined && !panelAuto
                ? ({ "--hero-media-aspect": mediaAspect } as CSSProperties)
                : undefined
            }
          >
            {media === undefined ? (
              <canvas ref={canvasRef} aria-hidden="true" />
            ) : (
              media
            )}
          </div>
        )}
      </div>
    </section>
  );
}
