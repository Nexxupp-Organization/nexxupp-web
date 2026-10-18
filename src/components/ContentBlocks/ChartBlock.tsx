"use client";

import { useMemo } from "react";
import {
  Bar,
  BarChart,
  CartesianGrid,
  Cell,
  LabelList,
  Legend,
  Line,
  LineChart,
  ResponsiveContainer,
  Scatter,
  ScatterChart,
  Tooltip,
  XAxis,
  YAxis,
} from "recharts";
import type { ChartBlockData } from "@/features/news/types";
import styles from "./ContentBlocks.module.css";

/** Fallback palette when a series has no explicit color. */
const PALETTE = [
  "#cc7855",
  "#7aa2f7",
  "#9ece6a",
  "#bb9af7",
  "#e0af68",
  "#7dcfff",
  "#f7768e",
  "#c0caf5",
];

const TICK = { fill: "#a1a1a1", fontSize: 12 };
const AXIS = "#333";
const GRID = "#1f1f1f";

/** Short axis value: 4000 -> "4k", 800 -> "800". */
function compact(n: number): string {
  if (Math.abs(n) >= 1000) {
    const v = n / 1000;
    return `${Number.isInteger(v) ? v : v.toFixed(1)}k`;
  }
  return String(n);
}

function unitFor(yLabel: string | null | undefined): string {
  if (yLabel && /gb/i.test(yLabel)) return " GB";
  return "";
}

interface TooltipRow {
  name?: string;
  value?: number | string;
  color?: string;
  payload?: {
    label?: string | null;
    x_label?: string | null;
    x?: number | null;
    y?: number;
  };
}

function ChartTooltip({
  active,
  payload,
  label,
  unit = "",
}: {
  active?: boolean;
  payload?: TooltipRow[];
  label?: string | number;
  unit?: string;
}) {
  if (!active || !payload || payload.length === 0) return null;
  return (
    <div className={styles.tooltip}>
      {label !== undefined && <p className={styles.tooltipTitle}>{String(label)}</p>}
      {payload.map((row, i) => {
        const pointLabel =
          row.payload?.label?.trim() || row.payload?.x_label?.trim() || null;
        return (
          <p key={i} className={styles.tooltipRow}>
            <span
              className={styles.tooltipDot}
              style={{ background: row.color ?? "#fff" }}
              aria-hidden="true"
            />
            {row.name}
            {pointLabel ? ` · ${pointLabel}` : ""}:{" "}
            <strong>
              {row.value}
              {unit}
            </strong>
          </p>
        );
      })}
    </div>
  );
}

function ScatterBlock({ data }: { data: ChartBlockData }) {
  const series = useMemo(
    () =>
      data.series.map((s, i) => ({
        ...s,
        color: s.color || PALETTE[i % PALETTE.length],
        points: s.points.filter((p) => p.x !== null && Number.isFinite(p.y)),
      })),
    [data.series]
  );
  return (
    <ResponsiveContainer width="100%" height={340}>
      <ScatterChart margin={{ top: 16, right: 24, bottom: 8, left: 0 }}>
        <CartesianGrid stroke={GRID} strokeDasharray="3 3" />
        <XAxis
          type="number"
          dataKey="x"
          scale={data.x_log ? "log" : "linear"}
          domain={["auto", "auto"]}
          tick={TICK}
          tickLine={false}
          stroke={AXIS}
          name={data.x_label ?? "x"}
        />
        <YAxis
          type="number"
          dataKey="y"
          scale={data.y_log ? "log" : "linear"}
          domain={["auto", "auto"]}
          tick={TICK}
          tickLine={false}
          stroke={AXIS}
          width={52}
          name={data.y_label ?? "y"}
        />
        <Tooltip content={<ChartTooltip unit={unitFor(data.y_label)} />} cursor={{ stroke: "#525252" }} />
        <Legend wrapperStyle={{ color: "#fff", fontSize: 12 }} />
        {series.map((s) => (
          <Scatter key={s.name} name={s.name} data={s.points} fill={s.color} />
        ))}
      </ScatterChart>
    </ResponsiveContainer>
  );
}

interface CategoryRow {
  category: string;
  [series: string]: string | number | null;
}

function CategoryBlock({ data }: { data: ChartBlockData }) {
  const { rows } = useMemo(() => {
    const rows: CategoryRow[] = [];
    const index = new Map<string, number>();
    data.series.forEach((s) => {
      s.points.forEach((p, i) => {
        const cat =
          p.x_label?.trim() ||
          p.label?.trim() ||
          (p.x !== null && p.x !== undefined ? String(p.x) : `P${i + 1}`);
        let rowIdx = index.get(cat);
        if (rowIdx === undefined) {
          rowIdx = rows.length;
          index.set(cat, rowIdx);
          rows.push({ category: cat });
        }
        rows[rowIdx]![s.name] = p.y;
      });
    });
    return { rows };
  }, [data.series]);

  const colors = useMemo(
    () => data.series.map((s, i) => s.color || PALETTE[i % PALETTE.length]),
    [data.series]
  );
  // Single-series bars get one color per category; multi-series keep one per series.
  const singleSeries = data.series.length === 1;
  const unit = unitFor(data.y_label);
  const grid = <CartesianGrid stroke={GRID} strokeDasharray="3 3" vertical={false} />;
  const xAxis = (
    <XAxis
      dataKey="category"
      tick={{ ...TICK, fontSize: 12, fill: "#e5e5e5", fontWeight: 600 }}
      stroke={AXIS}
      tickLine={false}
      axisLine={{ stroke: AXIS }}
      interval={0}
      dy={6}
    />
  );
  // Bars must start at zero — domain ["auto", ...] would exaggerate gaps.
  const yAxis = (
    <YAxis
      scale={data.y_log ? "log" : "linear"}
      domain={data.y_log ? ["auto", "auto"] : [0, "auto"]}
      tick={{ ...TICK, fontSize: 11 }}
      tickFormatter={(v: number) => compact(v)}
      stroke={AXIS}
      tickLine={false}
      axisLine={false}
      width={52}
    />
  );
  const tooltip = (
    <Tooltip
      content={<ChartTooltip unit={unit} />}
      cursor={{ fill: "rgba(255,255,255,0.05)" }}
    />
  );
  const legend = <Legend wrapperStyle={{ color: "#fff", fontSize: 12 }} />;

  return (
    <ResponsiveContainer width="100%" height={340}>
      {data.chart_type === "bar" ? (
        <BarChart data={rows} margin={{ top: 28, right: 24, bottom: 8, left: 0 }} barCategoryGap="28%">
          {grid}
          {xAxis}
          {yAxis}
          {tooltip}
          {legend}
          {data.series.map((s, i) => (
            <Bar
              key={s.name}
              dataKey={s.name}
              fill={colors[i]}
              radius={[7, 7, 0, 0]}
              maxBarSize={76}
            >
              {singleSeries &&
                rows.map((r, j) => (
                  <Cell key={`${r.category}-${j}`} fill={PALETTE[j % PALETTE.length]} />
                ))}
              <LabelList
                dataKey={s.name}
                position="top"
                formatter={(v: unknown) =>
                  typeof v === "number" ? `${compact(v)}${unit}` : ""
                }
                style={{ fill: "#e5e5e5", fontSize: 12, fontWeight: 700 }}
              />
            </Bar>
          ))}
        </BarChart>
      ) : (
        <LineChart data={rows} margin={{ top: 16, right: 24, bottom: 8, left: 0 }}>
          {grid}
          {xAxis}
          {yAxis}
          {tooltip}
          {legend}
          {data.series.map((s, i) => (
            <Line
              key={s.name}
              type="monotone"
              dataKey={s.name}
              stroke={colors[i]}
              strokeWidth={2.5}
              dot={{ r: 4, strokeWidth: 0 }}
              activeDot={{ r: 6 }}
              connectNulls
            />
          ))}
        </LineChart>
      )}
    </ResponsiveContainer>
  );
}

/** Interactive chart block (scatter/bar/line, optional log axes). */
export default function ChartBlock({ data }: { data: ChartBlockData }) {
  const subtitle = [data.y_label, data.x_label].filter(Boolean).join(" vs ");
  return (
    <figure className={styles.chart}>
      <figcaption className={styles.chartTitle}>{data.title}</figcaption>
      {subtitle && <p className={styles.chartSubtitle}>{subtitle}</p>}
      {data.chart_type === "scatter" ? (
        <ScatterBlock data={data} />
      ) : (
        <CategoryBlock data={data} />
      )}
    </figure>
  );
}
