"use client";

import { useEffect, useRef } from "react";
import styles from "./Hero.module.css";

// Soft, slow silvery ribbons that drift across the dark panel.
// Ported 1:1 from the reference (raw canvas — per-frame path drawing
// provably can't be expressed with Framer Motion).
const LINES = 28;

function draw(
  ctx: CanvasRenderingContext2D,
  w: number,
  h: number,
  t: number
) {
  ctx.clearRect(0, 0, w, h);
  ctx.lineWidth = 1;
  for (let i = 0; i < LINES; i++) {
    const p = i / LINES;
    const alpha = 0.03 + 0.09 * Math.sin(p * Math.PI);
    ctx.strokeStyle = `rgba(210,215,225,${alpha})`;
    ctx.beginPath();
    for (let x = 0; x <= w; x += 12) {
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
}

export default function Hero() {
  const canvasRef = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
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
    return () => {
      window.removeEventListener("resize", onResize);
      cancelAnimationFrame(raf);
    };
  }, []);

  return (
    <section className={styles.hero}>
      <div className={styles.heroInner}>
        <div className={styles.heroTop}>
          <h1>
            <a href="#research">Researching</a> and{" "}
            <a href="#products">building</a> AI
            <br />
            for a more dependable future
          </h1>
        <p>
          AI will transform the world. We are building toward a future where
          that transformation benefits everyone.
        </p>
        </div>
        <div className={styles.panel}>
          <canvas ref={canvasRef} aria-hidden="true" />
        </div>
      </div>
    </section>
  );
}
