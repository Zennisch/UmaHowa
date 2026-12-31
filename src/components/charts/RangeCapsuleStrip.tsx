import { useState } from "react";
import type { RangeCapsuleBucket, TeamRunPoint, TeamSeries } from "../../bindings";
import { formatCompactPts, formatPts } from "../../lib/format";

interface RangeCapsuleStripProps {
  series: TeamSeries;
}

export function RangeCapsuleStrip({ series }: RangeCapsuleStripProps) {
  const [hoverInfo, setHoverInfo] = useState<string | null>(null);

  const width = 620;
  const height = 50;
  const padY = 4;
  const innerH = height - padY * 2;

  if (series.mode === "individual") {
    const items: TeamRunPoint[] = series.items;
    if (items.length === 0) {
      return <div className="h-[50px] flex items-center text-xs text-[var(--text-muted)]">No matches</div>;
    }

    const scores = items.map((r) => r.adj_total_score);
    const minVal = Math.min(...scores) * 0.92;
    const maxVal = Math.max(...scores) * 1.03;
    const span = Math.max(maxVal - minVal, 1);

    const maxBars = 45;
    const barGap = 3;
    const barW = Math.max(6, Math.min(12, Math.floor((width - (items.length - 1) * barGap) / maxBars)));
    const totalW = items.length * barW + (items.length - 1) * barGap;
    const startX = width - totalW;

    return (
      <div className="relative">
        <svg viewBox={`0 0 ${width} ${height}`} className="w-full h-[50px] overflow-visible">
          {items.map((pt, idx) => {
            const norm = (pt.adj_total_score - minVal) / span;
            const h = Math.max(6, norm * innerH);
            const x = startX + idx * (barW + barGap);
            const y = height - padY - h;
            const color = pt.used_parfait
              ? "var(--run-parfait)"
              : pt.tier === "high_roll"
                ? "var(--run-highroll)"
                : pt.tier === "bust"
                  ? "var(--run-bust)"
                  : "var(--run-normal)";

            return (
              <rect
                key={pt.match_id}
                x={x}
                y={y}
                width={barW}
                height={h}
                rx={3}
                fill={color}
                className="transition-opacity hover:opacity-80 cursor-pointer"
                onMouseEnter={() =>
                  setHoverInfo(
                    `Match #${pt.match_id}: ${formatPts(pt.adj_total_score)} pts${pt.used_parfait ? " (Parfait)" : ""}`,
                  )
                }
                onMouseLeave={() => setHoverInfo(null)}
              />
            );
          })}
        </svg>
        {hoverInfo && (
          <div className="absolute -top-6 right-0 bg-[#16221C] text-white text-[11px] font-medium px-2 py-0.5 rounded shadow-sm pointer-events-none">
            {hoverInfo}
          </div>
        )}
      </div>
    );
  }

  // Buckets mode (40 P10-P90 Range Capsules)
  const buckets: RangeCapsuleBucket[] = series.items;
  if (buckets.length === 0) return null;

  const minVal = Math.min(...buckets.map((b) => b.p10)) * 0.94;
  const maxVal = Math.max(...buckets.map((b) => b.p90)) * 1.03;
  const span = Math.max(maxVal - minVal, 1);

  const step = width / Math.max(buckets.length, 1);
  const yOf = (v: number) => height - padY - ((v - minVal) / span) * innerH;

  return (
    <div className="relative">
      <svg viewBox={`0 0 ${width} ${height}`} className="w-full h-[50px] overflow-visible">
        {buckets.map((b, idx) => {
          const cx = idx * step + step / 2;
          const yTop = yOf(b.p90);
          const yBot = yOf(b.p10);
          const yMean = yOf(b.mean);
          return (
            <g
              key={b.index}
              className="cursor-pointer"
              onMouseEnter={() =>
                setHoverInfo(
                  `Bucket ${b.index + 1} (${b.run_count} runs): P10 ${formatCompactPts(b.p10)} · Avg ${formatCompactPts(b.mean)} · P90 ${formatCompactPts(b.p90)}`,
                )
              }
              onMouseLeave={() => setHoverInfo(null)}
            >
              <line
                x1={cx}
                y1={yTop}
                x2={cx}
                y2={Math.max(yBot, yTop + 4)}
                stroke="#86EFAC"
                strokeWidth={6}
                strokeLinecap="round"
              />
              <circle cx={cx} cy={yMean} r={3} fill="#15803D" />
              {b.parfait_count > 0 && (
                <circle cx={cx} cy={Math.max(2, yTop - 3)} r={2.2} fill="var(--run-parfait)" />
              )}
            </g>
          );
        })}
      </svg>
      {hoverInfo && (
        <div className="absolute -top-6 right-0 bg-[#16221C] text-white text-[11px] font-medium px-2 py-0.5 rounded shadow-sm pointer-events-none whitespace-nowrap">
          {hoverInfo}
        </div>
      )}
    </div>
  );
}
