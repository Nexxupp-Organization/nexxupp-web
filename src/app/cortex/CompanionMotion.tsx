"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import {
  animate,
  motion,
  useMotionValue,
  useReducedMotion,
} from "framer-motion";
import styles from "./CompanionMotion.module.css";

// Canvas geometry (same coordinate space as the reference animation).
const W = 960;
const H = 460; // design height
// Compact display height — design content (H tall) renders slightly shorter.
const DISPLAY_H = 400;
const LA = 156; // fact-extraction lane
const LB = 346; // Cortex lane
const BX = 400;
const BW = 130;
const BH = 116;
const GX = 465;
const BY = LB - BH / 2;
const N = 630;
const COLS = 49;
const ROWS = 13;
const CS = 7;

const ACT_DURATIONS = [8800, 8200, 9400] as const;

const TABS = [
  {
    title: "Retain",
    blurb: "The whole project is kept, not a handful of facts.",
  },
  {
    title: "Recall",
    blurb: "Ask why, and the reason comes back.",
  },
  {
    title: "Improve",
    blurb: "Mistakes become lessons. You approve each change.",
  },
];

const ARIA_LABEL =
  "Animation comparing fact extraction with Cortex. The same project history goes into both. Fact extraction keeps a few facts and cannot answer why. Cortex keeps everything, answers with the reason, and turns failures into lessons that you approve.";

type ColorKey = "ink" | "mute" | "gold" | "line" | "panel";

interface ParticleB {
  sx: number;
  sy: number;
  r: number;
  w: number;
  tx: number;
  ty: number;
  cat: number;
}

interface ParticleA {
  sx: number;
  sy: number;
  r: number;
  w: number;
  pass: boolean;
  tx: number;
  ty: number;
  dir: number;
}

interface Pt {
  tx: number;
  ty: number;
  a: number;
  b: number;
  c: number;
}

interface Group {
  lane: number;
  pts: Pt[];
  mv: [number, number];
  c: "ink" | "mute" | "gold";
  al?: (t: number) => number;
}

interface Act {
  dur: number;
  cap: string;
  pulses: [number, number][];
  cnt: ((t: number) => [number, number]) | null;
  stream?: boolean;
  groups: Group[];
  extra?: (t: number) => void;
}

export default function CompanionMotion() {
  const [active, setActive] = useState(0);
  const [paused, setPaused] = useState(false);
  const reduce = useReducedMotion();
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const stageRef = useRef<HTMLDivElement>(null);
  const engineRef = useRef<{
    show: (n: number) => void;
    setPaused: (value: boolean) => void;
  } | null>(null);

  const progress = useMotionValue(0);
  const progressControls = useRef<ReturnType<typeof animate> | null>(null);
  const pausedRef = useRef(false);

  const handleAct = useCallback(
    (n: number) => {
      progress.set(0);
      setActive(n);
    },
    [progress]
  );

  useEffect(() => {
    progress.set(0);
    if (reduce) {
      progress.set(1);
      return;
    }
    const controls = animate(progress, 1, {
      duration: ACT_DURATIONS[active] / 1000,
      ease: "linear",
    });
    progressControls.current = controls;
    if (pausedRef.current) controls.pause();
    return () => controls.stop();
  }, [active, reduce, progress]);

  useEffect(() => {
    pausedRef.current = paused;
    const controls = progressControls.current;
    if (!controls) return;
    if (paused) controls.pause();
    else controls.play();
  }, [paused]);

  useEffect(() => {
    engineRef.current?.setPaused(paused);
  }, [paused]);

  // Raw canvas is deliberate: a per-frame particle simulation cannot be
  // expressed with Framer Motion at this scale (same rationale as Hero.tsx).
  // The tab progress bar above stays a Framer Motion value.
  useEffect(() => {
    const canvas = canvasRef.current;
    const stage = stageRef.current;
    if (!canvas || !stage) return;
    const ctx = canvas.getContext("2d", { alpha: false });
    if (!ctx) return;

    const col: Record<ColorKey, string> = {
      ink: "#f4f4f4",
      mute: "#85858a",
      gold: "#f4f4f4",
      line: "#262629",
      panel: "#0a0a0a",
    };
    const FONT =
      getComputedStyle(document.body).fontFamily ||
      "Inter, system-ui, sans-serif";
    const reduceMotion = window.matchMedia(
      "(prefers-reduced-motion: reduce)"
    ).matches;
    const nf = new Intl.NumberFormat("en-US");
    const maxDpr = 1.25;

    let st = 1;
    let lastFont = "";
    let seed = 11;
    let PA: ParticleA[] = [];
    let PB: ParticleB[] = [];
    let acts: Act[] = [];
    const bk: number[][] = [];
    for (let q = 0; q < 12; q++) bk.push([]);

    const cl = (x: number) => (x < 0 ? 0 : x > 1 ? 1 : x);
    const ease = (x: number) => {
      x = cl(x);
      return x < 0.5 ? 4 * x * x * x : 1 - Math.pow(-2 * x + 2, 3) / 2;
    };
    const eo = (x: number) => {
      x = cl(x);
      return 1 - Math.pow(1 - x, 3);
    };
    const rnd = () => {
      seed = (seed * 16807) % 2147483647;
      return (seed - 1) / 2147483646;
    };
    const rr = (x: number, y: number, w: number, h: number, r: number) => {
      ctx.moveTo(x + r, y);
      ctx.arcTo(x + w, y, x + w, y + h, r);
      ctx.arcTo(x + w, y + h, x, y + h, r);
      ctx.arcTo(x, y + h, x, y, r);
      ctx.arcTo(x, y, x + w, y, r);
      ctx.closePath();
    };
    const txt = (
      s: string,
      x: number,
      y: number,
      size: number,
      wt: number,
      color: string,
      al: number,
      align?: CanvasTextAlign
    ) => {
      if (al <= 0.01) return;
      const f = `${wt} ${size}px ${FONT}`;
      if (f !== lastFont) {
        ctx.font = f;
        lastFont = f;
      }
      ctx.globalAlpha = al > 1 ? 1 : al;
      ctx.fillStyle = color;
      ctx.textAlign = align || "left";
      ctx.fillText(s, x, y);
    };

    const off = document.createElement("canvas");
    const oc = off.getContext("2d", { willReadFrequently: true });
    if (!oc) return;

    const sample = (
      text: string,
      size: number,
      weight: number,
      x: number,
      y: number,
      step: number
    ): Pt[] => {
      const f = `${weight} ${size}px ${FONT}`;
      oc.font = f;
      const w = Math.ceil(oc.measureText(text).width) + 8;
      const h = Math.ceil(size * 1.5);
      off.width = w;
      off.height = h;
      oc.font = f;
      oc.fillStyle = "#fff";
      oc.fillText(text, 4, size * 1.1);
      const d = oc.getImageData(0, 0, w, h).data;
      const pts: Pt[] = [];
      for (let j = 0; j < h; j += step)
        for (let i = 0; i < w; i += step)
          if (d[(j * w + i) * 4 + 3] > 110)
            pts.push({
              tx: x + i - 4,
              ty: y + j - size * 1.1,
              a: rnd(),
              b: rnd(),
              c: rnd(),
            });
      return pts;
    };

    const G = (
      lane: number,
      text: string,
      size: number,
      wt: number,
      x: number,
      y: number,
      step: number,
      o: Omit<Group, "lane" | "pts">
    ): Group => ({
      ...o,
      lane,
      pts: sample(text, size, wt, x, y, step),
    });

    const mkParticles = () => {
      seed = 11;
      PA = [];
      PB = [];
      const cells: [number, number][] = [];
      for (let ri = 0; ri < ROWS; ri++)
        for (let ci = 0; ci < COLS; ci++)
          cells.push([560 + ci * CS, LB - 45 + ri * CS]);
      for (let i = cells.length - 1; i > 0; i--) {
        const j = Math.floor(rnd() * (i + 1));
        const t = cells[i];
        cells[i] = cells[j];
        cells[j] = t;
      }
      for (let k = 0; k < N; k++) {
        const r = 0.3 + rnd() * 3.2;
        const w = rnd();
        PB.push({
          sx: 44 + rnd() * 160,
          sy: LB - 52 + rnd() * 104,
          r,
          w,
          tx: cells[k][0],
          ty: cells[k][1],
          cat: k % 3,
        });
        const pass = k % 35 === 0;
        const yy = LA - 52 + rnd() * 104;
        const pi = k / 35;
        PA.push({
          sx: 44 + rnd() * 160,
          sy: yy,
          r,
          w,
          pass,
          tx: 560 + (pi % 6) * 16,
          ty: LA - 16 + Math.floor(pi / 6) * 16,
          dir: rnd() > 0.5 ? 1 : -1,
        });
      }
    };

    const flush = (b: number, color: string, al: number, size: number) => {
      const a = bk[b];
      if (!a.length) return;
      ctx.globalAlpha = al;
      ctx.fillStyle = color;
      ctx.beginPath();
      const h = size / 2;
      for (let i = 0; i < a.length; i += 2)
        ctx.rect(a[i] - h, a[i + 1] - h, size, size);
      ctx.fill();
      a.length = 0;
    };

    const inBox = (x: number, y: number) =>
      x > BX && x < BX + BW && y > BY && y < BY + BH;

    const drawStream = (t: number) => {
      const fi = cl(t / 0.5);
      const sz = st > 1 ? 2.2 : 1.7;
      for (let i = 0; i < N; i += st) {
        const p = PB[i];
        if (t < p.r) {
          bk[1].push(p.sx, p.sy);
          continue;
        }
        const u = ease((t - p.r) / 2.2);
        const x = p.sx + (p.tx - p.sx) * u;
        const y =
          p.sy + (p.ty - p.sy) * u + Math.sin(u * Math.PI) * (p.w - 0.5) * 20;
        if (inBox(x, y)) continue;
        if (x > BX + BW) bk[2 + p.cat].push(x, y);
        else bk[0].push(x, y);
      }
      flush(0, col.ink, 0.55, sz);
      flush(1, col.ink, 0.5 * fi, sz);
      flush(2, col.ink, 0.9, sz);
      flush(3, col.mute, 0.9, sz);
      flush(4, col.gold, 0.9, sz);

      for (let i = 0; i < N; i += st) {
        const p = PA[i];
        let yg = p.pass ? LA : p.sy * 0.5 + LA * 0.5;
        if (!p.pass && Math.abs(yg - LA) < 12) yg = LA + 12 * p.dir;
        if (t < p.r) {
          bk[1].push(p.sx, p.sy);
          continue;
        }
        const u = ease((t - p.r) / 1.3);
        if (u < 1) {
          bk[0].push(p.sx + (GX - p.sx) * u, p.sy + (yg - p.sy) * u);
        } else if (p.pass) {
          const u2 = ease((t - p.r - 1.3) / 1);
          bk[5].push(GX + (p.tx - GX) * u2, LA + (p.ty - LA) * u2);
        } else {
          const tt = t - p.r - 1.3;
          const f = 1 - cl(tt / 0.9);
          if (f <= 0.02) continue;
          bk[6 + Math.min(3, Math.floor(f * 4))].push(
            GX - eo(tt / 0.5) * 8,
            yg + tt * tt * 46 * p.dir
          );
        }
      }
      flush(0, col.ink, 0.55, sz);
      flush(1, col.ink, 0.5 * fi, sz);
      flush(5, col.gold, 0.95, 2.6);
      for (let i = 0; i < 4; i++)
        flush(6 + i, col.ink, ((i + 1) / 4) * 0.55, sz);
    };

    const drawWeeks = (t: number, cy: number, gm: number) => {
      txt("12 weeks of project history", 44, cy + 84, 10, 500, col.mute, gm * 0.8);
      for (let i = 0; i < 12; i++) {
        const x = 44 + i * (160 / 11);
        const on = t >= 0.3 + 3.2 * (i / 11);
        ctx.globalAlpha = gm * (on ? 0.9 : 0.3);
        ctx.fillStyle = on ? col.ink : col.mute;
        ctx.fillRect(x - 0.75, cy + 62, 1.5, 6);
      }
    };

    const build = () => {
      mkParticles();
      seed = 29;
      acts = [
        {
          dur: ACT_DURATIONS[0],
          cap: "The same project history goes into both.",
          pulses: [],
          cnt: (t) => [
            Math.round(18 * cl((t - 1.4) / 4.2)),
            Math.round(4812 * cl((t - 0.8) / 4.4)),
          ],
          stream: true,
          groups: [],
          extra: (t) => {
            const e = eo((t - 5.4) / 0.8);
            if (e <= 0) return;
            txt("Everything else is discarded.", 560, LA + 72, 11, 500, col.mute, e);
            const legend: [string, string, number][] = [
              ["Conversations", col.ink, 560],
              ["Files", col.mute, 672],
              ["Decisions", col.gold, 730],
            ];
            for (const [label, color, x] of legend) {
              ctx.globalAlpha = e;
              ctx.fillStyle = color;
              ctx.beginPath();
              ctx.arc(x, LB + 76, 3, 0, 7);
              ctx.fill();
              txt(label, x + 9, LB + 80, 11, 500, col.mute, e);
            }
          },
        },
        {
          dur: ACT_DURATIONS[1],
          cap: "Both are asked: why did we drop the cache layer?",
          pulses: [
            [0, 1.3],
            [1, 1.3],
          ],
          cnt: null,
          groups: [
            G(0, "Team uses Redis.", 14, 600, 560, LA + 6, 3, {
              mv: [1.7, 2.7],
              c: "mute",
            }),
            G(1, "Latency regressed in week 3.", 14, 600, 560, LB - 10, 3, {
              mv: [1.7, 3],
              c: "ink",
            }),
            G(1, "Reverted on Oct 9.", 14, 600, 560, LB + 20, 3, {
              mv: [2.1, 3.3],
              c: "ink",
            }),
          ],
          extra: (t) => {
            txt(
              "The reason was not kept.",
              560,
              LA + 38,
              11,
              500,
              col.mute,
              eo((t - 3.4) / 0.7)
            );
            txt(
              "From 14 messages and 2 decisions.",
              560,
              LB + 52,
              11,
              500,
              col.mute,
              eo((t - 4) / 0.7)
            );
          },
        },
        {
          dur: ACT_DURATIONS[2],
          cap: "A failure is found. What happens next?",
          pulses: [
            [1, 1.6],
            [1, 5.2],
          ],
          cnt: null,
          groups: [
            G(0, "Makes the same mistake again.", 13, 600, 560, LA + 6, 3, {
              mv: [1.4, 2.6],
              c: "mute",
            }),
            G(1, "Load-test cache changes first", 13, 600, 560, LB + 20, 2, {
              mv: [2, 3.2],
              c: "ink",
              al: (t) => 0.35 + 0.65 * eo((t - 5.2) / 0.7),
            }),
          ],
          extra: (t) => {
            for (let q = 0; q < 3; q++) {
              const qa = eo((t - (2.8 + q * 0.4)) / 0.3);
              if (qa > 0) {
                const qx = 566 + q * 22;
                const qy = LA + 30;
                ctx.globalAlpha = qa * 0.9;
                ctx.strokeStyle = col.mute;
                ctx.lineWidth = 1.4;
                ctx.lineCap = "round";
                ctx.beginPath();
                ctx.moveTo(qx - 4, qy - 4);
                ctx.lineTo(qx + 4, qy + 4);
                ctx.moveTo(qx + 4, qy - 4);
                ctx.lineTo(qx - 4, qy + 4);
                ctx.stroke();
              }
            }
            txt(
              "Nothing is learned from the failure.",
              560,
              LA + 58,
              11,
              500,
              col.mute,
              eo((t - 4.2) / 0.7)
            );

            const ap = eo((t - 5.2) / 0.7);
            const ra = eo((t - 2) / 0.8);
            const fx = 540;
            const fy = LB - 42;
            const fw = 320;
            const fh = 88;
            ctx.lineWidth = 1;
            ctx.strokeStyle = col.gold;
            if (ra * (1 - ap) > 0.02) {
              ctx.globalAlpha = 0.55 * ra * (1 - ap);
              ctx.setLineDash([4, 5]);
              ctx.beginPath();
              rr(fx, fy, fw, fh, 12);
              ctx.stroke();
              ctx.setLineDash([]);
            }
            if (ap > 0.02) {
              ctx.globalAlpha = 0.9 * ap;
              ctx.beginPath();
              rr(fx, fy, fw, fh, 12);
              ctx.stroke();
            }
            txt(
              "Proposed lesson",
              560,
              LB - 18,
              11,
              500,
              col.mute,
              0.9 * ra * (1 - ap)
            );
            txt(
              "Based on 3 similar failures",
              560,
              LB + 38,
              10,
              500,
              col.mute,
              0.85 * eo((t - 3.4) / 0.7)
            );
            if (ap > 0) {
              ctx.globalAlpha = ap;
              ctx.fillStyle = col.gold;
              ctx.beginPath();
              ctx.arc(564, LB - 22, 3.5, 0, 7);
              ctx.fill();
              txt("Live", 574, LB - 18, 11, 600, col.gold, ap);
            }

            const lp = eo((t - 3.8) / 0.4);
            if (lp > 0) {
              ctx.globalAlpha = 0.5;
              ctx.strokeStyle = col.line;
              ctx.lineWidth = 1;
              ctx.beginPath();
              ctx.moveTo(860, LB + 2);
              ctx.lineTo(860 + 29 * lp, LB + 2);
              ctx.stroke();
            }

            const cp = eo((t - 4) / 0.4);
            if (cp > 0) {
              const rx = 905;
              const ry = LB + 2;
              ctx.globalAlpha = cp;
              ctx.strokeStyle = col.line;
              ctx.lineWidth = 1.2;
              ctx.beginPath();
              ctx.arc(rx, ry, 16, 0, 7);
              ctx.stroke();
              ctx.strokeStyle = col.gold;
              ctx.lineWidth = 2;
              ctx.lineCap = "round";
              ctx.beginPath();
              ctx.arc(
                rx,
                ry,
                16,
                -Math.PI / 2,
                -Math.PI / 2 + 2 * Math.PI * ease((t - 4.2) / 0.8)
              );
              ctx.stroke();
              const ck = eo((t - 5.6) / 0.4);
              if (ck > 0) {
                ctx.globalAlpha = ck;
                ctx.beginPath();
                ctx.moveTo(rx - 6, ry);
                ctx.lineTo(rx - 1, ry + 5);
                ctx.lineTo(rx + 7, ry - 5);
                ctx.stroke();
              }
              txt("You approve", rx, LB + 40, 11, 500, col.mute, cp, "center");
            }
          },
        },
      ];
    };

    const drawGroups = (A: Act, t: number) => {
      const sz = st > 1 ? 2.2 : 1.7;
      for (let gi = 0; gi < A.groups.length; gi++) {
        const g = A.groups[gi];
        if (t < g.mv[0]) continue;
        const tgt = g.al ? g.al(t) : 1;
        const cy = g.lane ? LB : LA;
        const dur = g.mv[1] - g.mv[0];
        const P = g.pts;
        for (let i = 0; i < P.length; i += st) {
          const p = P[i];
          const u = ease((t - g.mv[0] - p.b * dur * 0.6) / (dur * 0.4));
          if (u <= 0) continue;
          const sx = g.lane ? BX + BW - 40 + p.c * 30 : GX + 2;
          const sy = cy + (p.a - 0.5) * (g.lane ? 70 : 10);
          const x = sx + (p.tx - sx) * u;
          const y = sy + (p.ty - sy) * u + Math.sin(u * Math.PI) * (p.c - 0.5) * 24;
          if (g.lane && inBox(x, y)) continue;
          const lv = u >= 1 ? 3 : Math.min(3, Math.floor(u * 3.99));
          bk[lv].push(x, y);
        }
        for (let k = 0; k < 4; k++) flush(k, col[g.c], ((k + 1) / 4) * tgt, sz);
      }
    };

    const frame = (t: number, A: Act) => {
      const s = canvas.width / W;
      // Design space is H tall; render it into the shorter DISPLAY_H box.
      ctx.setTransform(s, 0, 0, s * (DISPLAY_H / H), 0, 0);
      ctx.globalAlpha = 1;
      ctx.fillStyle = col.panel;
      ctx.fillRect(0, 0, W, H);
      ctx.lineCap = "butt";

      const gm = reduceMotion
        ? 1
        : Math.min(cl(t / 0.5), cl((A.dur / 1000 - t) / 0.5));
      txt(A.cap, 44, 38, 11, 500, col.ink, gm);
      txt("Fact extraction", 44, LA - 74, 10, 500, col.mute, gm);
      txt("Cortex", 44, LB - 74, 10, 600, col.ink, gm);
      const c = A.cnt ? A.cnt(t) : [18, 4812];
      txt(`${c[0]} facts`, 916, LA - 74, 10, 500, col.mute, gm, "right");
      txt(
        `${nf.format(c[1])} items`,
        916,
        LB - 74,
        10,
        600,
        col.gold,
        gm,
        "right"
      );
      drawWeeks(A.stream ? t : 99, LA, gm);
      drawWeeks(A.stream ? t : 99, LB, gm);

      ctx.globalAlpha = gm * 0.7;
      ctx.strokeStyle = col.line;
      ctx.lineWidth = 1;
      ctx.beginPath();
      ctx.moveTo(44, 251);
      ctx.lineTo(916, 251);
      ctx.stroke();

      let r0 = 0;
      let r1 = 0;
      for (let k = 0; k < A.pulses.length; k++) {
        const p = A.pulses[k];
        const dt = t - p[1];
        if (dt > 0) {
          const v = Math.exp(-dt * 2.6);
          if (p[0]) r1 = Math.max(r1, v);
          else r0 = Math.max(r0, v);
        }
      }
      ctx.globalAlpha = gm;
      ctx.lineWidth = 1.4;
      ctx.strokeStyle = col.mute;
      ctx.beginPath();
      ctx.moveTo(GX, LA - 56);
      ctx.lineTo(GX, LA - 6);
      ctx.moveTo(GX, LA + 6);
      ctx.lineTo(GX, LA + 56);
      ctx.stroke();
      if (r0 > 0.02) {
        ctx.globalAlpha = gm * r0;
        ctx.strokeStyle = col.gold;
        ctx.stroke();
      }

      if (A.stream) drawStream(t);
      drawGroups(A, t);

      ctx.globalAlpha = gm;
      ctx.fillStyle = "#000";
      ctx.beginPath();
      rr(BX, BY, BW, BH, 16);
      ctx.fill();
      ctx.lineWidth = 1 + r1;
      ctx.strokeStyle = col.gold;
      ctx.globalAlpha = gm * (0.5 + 0.5 * r1);
      ctx.beginPath();
      rr(BX, BY, BW, BH, 16);
      ctx.stroke();

      ctx.globalAlpha = gm * 0.28;
      ctx.lineWidth = 1;
      ctx.setLineDash([2, 6]);
      ctx.lineDashOffset = -t * 4;
      ctx.beginPath();
      rr(BX + 10, BY + 10, BW - 20, BH - 20, 9);
      ctx.stroke();
      ctx.setLineDash([]);

      txt("Cortex", GX, LB + 5, 11, 600, "#f4f4f4", gm, "center");
      if (A.extra) {
        ctx.globalAlpha = gm;
        A.extra(t);
      }
      txt(
        "Illustrative example",
        916,
        H - 14,
        9.5,
        500,
        col.mute,
        gm * 0.7,
        "right"
      );
      ctx.globalAlpha = 1;
    };

    let cur = 0;
    let t0 = performance.now();
    let raf = 0;
    let last = 0;
    let samples = 0;
    let sampleTotal = 0;
    let pausedNow = false;
    let visible = true;
    let pausedAt = 0;
    let hiddenAt = 0;
    let disposed = false;
    let running = false;

    const show = (n: number) => {
      cur = n;
      t0 = performance.now();
      handleAct(n);
      if (reduceMotion && acts.length) {
        frame(acts[n].dur / 1000 - 0.6, acts[n]);
      }
    };

    const loop = (now: number) => {
      if (!running) return;
      raf = requestAnimationFrame(loop);
      const dt = now - last;
      last = now;
      // Adapt particle density when frames run long, so slower devices stay
      // smooth instead of dropping frames.
      if (dt > 0 && dt < 200) {
        samples++;
        sampleTotal += dt;
        if (samples >= 20) {
          const avg = sampleTotal / samples;
          if (st === 1 && avg > 20) st = 2;
          else if (st === 2 && avg > 28) st = 3;
          samples = 0;
          sampleTotal = 0;
        }
      }
      let t = (now - t0) / 1000;
      if (t * 1000 >= acts[cur].dur) {
        show((cur + 1) % acts.length);
        t = 0;
      }
      frame(t, acts[cur]);
    };

    const startLoop = () => {
      if (running || disposed || reduceMotion) return;
      running = true;
      last = performance.now();
      raf = requestAnimationFrame(loop);
    };

    const stopLoop = () => {
      running = false;
      cancelAnimationFrame(raf);
      raf = 0;
    };

    const setPaused = (value: boolean) => {
      if (value === pausedNow) return;
      if (value) {
        pausedNow = true;
        pausedAt = performance.now();
        stopLoop();
      } else {
        t0 += performance.now() - pausedAt;
        pausedNow = false;
        if (visible) startLoop();
      }
    };

    const resize = () => {
      const d = Math.min(window.devicePixelRatio || 1, maxDpr);
      canvas.width = Math.round(canvas.clientWidth * d);
      canvas.height = Math.round((canvas.clientWidth * DISPLAY_H) / W * d);
      lastFont = "";
    };

    const onResize = () => {
      resize();
      if (reduceMotion && acts.length) {
        frame(acts[cur].dur / 1000 - 0.6, acts[cur]);
      }
    };

    const io = new IntersectionObserver((entries) => {
      const v = entries[0].isIntersecting;
      if (v && !visible) {
        t0 += performance.now() - hiddenAt;
        visible = true;
        if (!pausedNow) startLoop();
      } else if (!v && visible) {
        hiddenAt = performance.now();
        visible = false;
        stopLoop();
      }
    });
    io.observe(stage);

    const ro = new ResizeObserver(() => {
      resize();
      if (reduceMotion && acts.length) {
        frame(acts[cur].dur / 1000 - 0.6, acts[cur]);
      }
    });
    ro.observe(canvas);

    window.addEventListener("resize", onResize);
    resize();

    const start = () => {
      if (disposed) return;
      build();
      show(0);
      startLoop();
    };
    if (document.fonts) document.fonts.ready.then(start).catch(start);
    else start();

    engineRef.current = { show, setPaused };

    return () => {
      disposed = true;
      stopLoop();
      io.disconnect();
      ro.disconnect();
      window.removeEventListener("resize", onResize);
      engineRef.current = null;
    };
  }, [handleAct]);

  const onTabKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    const delta =
      event.key === "ArrowRight" ? 1 : event.key === "ArrowLeft" ? -1 : 0;
    if (!delta) return;
    event.preventDefault();
    const next = (active + delta + TABS.length) % TABS.length;
    engineRef.current?.show(next);
    const buttons =
      event.currentTarget.querySelectorAll<HTMLButtonElement>('[role="tab"]');
    buttons[next]?.focus();
  };

  return (
    <section className={styles.section} aria-label="How Companion works">
      <div className={styles.inner}>
        <div
          className={styles.stage}
          ref={stageRef}
          onMouseEnter={() => setPaused(true)}
          onMouseLeave={() => setPaused(false)}
        >
          <canvas
            ref={canvasRef}
            className={styles.canvas}
            role="img"
            aria-label={ARIA_LABEL}
          />
        </div>

        <div
          className={styles.tabs}
          role="tablist"
          aria-label="Companion stages"
          onKeyDown={onTabKeyDown}
        >
          {TABS.map((tab, index) => (
            <button
              key={tab.title}
              type="button"
              role="tab"
              aria-selected={index === active}
              className={`${styles.tab} ${
                index === active ? styles.tabActive : ""
              }`}
              onClick={() => engineRef.current?.show(index)}
            >
              {index === active && (
                <motion.span
                  className={styles.progress}
                  style={{ scaleX: progress }}
                  aria-hidden="true"
                />
              )}
              <span className={styles.tabTitle}>{tab.title}</span>
              <span className={styles.tabBlurb}>{tab.blurb}</span>
            </button>
          ))}
        </div>
      </div>
    </section>
  );
}
