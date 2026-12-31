import { useState } from "react";
import type { RangeCapsuleBucket, TeamRunPoint, TeamSeries } from "../../bindings";
import { formatCompactPts, formatPts } from "../../lib/format";

interface RangeCapsuleStripProps {
  series: TeamSeries;
  teamAvg?: number;
  teamP10?: number;
  teamP90?: number;
}

export function RangeCapsuleStrip({
  series,
  teamAvg = 0,
  teamP10 = 0,
  teamP90 = 0,
}: RangeCapsuleStripProps) {
  const [hoverInfo, setHoverInfo] = useState<string | null>(null);

  const width = 620;
  const height = 54;
  const padY = 5;
  const innerH = height - padY * 2;

  if (series.mode === "individual") {
    const items: TeamRunPoint[] = series.items;
    if (items.length === 0) {
      return (
        <div className="h-[54px] flex items-center text-xs text-[var(--text-muted)]">
          No matches
        </div>
      );
    }

    const scores = items.map((r) => r.adj_total_score);
    const rawMin = Math.min(...scores);
    const rawMax = Math.max(...scores);
    const pad = Math.max((rawMax - rawMin) * 0.15, rawMax * 0.04, 1);
    const minVal = Math.max(0, rawMin - pad);
    const maxVal = rawMax + pad * 0.5;
    const span = Math.max(maxVal - minVal, 1);

    const maxBars = 45;
    const barGap = 3;
    const barW = Math.max(
      6,
      Math.min(12, Math.floor((width - (items.length - 1) * barGap) / maxBars)),
    );
    const totalW = items.length * barW + (items.length - 1) * barGap;
    const startX = width - totalW;

    return (
      <div className="relative">
        <svg viewBox={`0 0 ${width} ${height}`} className="w-full h-[54px] overflow-visible">
          {items.map((pt, idx) => {
            const norm = (pt.adj_total_score - minVal) / span;
            const h = Math.max(8, norm * innerH);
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
          <div className="absolute -top-6 right-0 bg-[#16221C] text-white text-[11px] font-medium px-2 py-0.5 rounded shadow-sm pointer-events-none whitespace-nowrap">
            {hoverInfo}
          </div>
        )}
      </div>
    );
  }

  // Buckets mode: 40 P10-P90 range bars + Mean trend line + Team Avg baseline
  const buckets: RangeCapsuleBucket[] = series.items;
  if (buckets.length === 0) return null;

  const leftPad = 42;
  const plotW = width - leftPad;

  const rawMin = Math.min(...buckets.map((b) => b.p10));
  const rawMax = Math.max(...buckets.map((b) => b.p90));
  const pad = Math.max((rawMax - rawMin) * 0.14, 5_000);
  const minVal = Math.max(0, rawMin - pad);
  const maxVal = rawMax + pad;
  const span = Math.max(maxVal - minVal, 1);

  const step = plotW / Math.max(buckets.length, 1);
  const yOf = (v: number) =>
    Math.max(padY, Math.min(height - padY, height - padY - ((v - minVal) / span) * innerH));

  const meanPoints = buckets
    .map((b, idx) => `${(leftPad + idx * step + step / 2).toFixed(1)},${yOf(b.mean).toFixed(1)}`)
    .join(" ");

  const yAvg = teamAvg > 0 ? yOf(teamAvg) : null;

  return (
    <div className="relative">
      <svg viewBox={`0 0 ${width} ${height}`} className="w-full h-[54px] overflow-visible">
        {/* Subtle Y-axis bounds & Team Avg dashed reference */}
        <text x={0} y={padY + 4} fontSize="8.5" fill="#7C8F85" fontWeight="700">
          {formatCompactPts(rawMax)}
        </text>
        <text x={0} y={height - padY} fontSize="8.5" fill="#7C8F85" fontWeight="700">
          {formatCompactPts(rawMin)}
        </text>

        {yAvg !== null && (
          <line
            x1={leftPad}
            y1={yAvg}
            x2={width}
            y2={yAvg}
            stroke="#9EB5A7"
            strokeWidth={1}
            strokeDasharray="3 3"
          />
        )}

        {/* Translucent P10-P90 vertical bars */}
        {buckets.map((b, idx) => {
          const cx = leftPad + idx * step + step / 2;
          const yTop = yOf(b.p90);
          const yBot = yOf(b.p10);
          const barH = Math.max(4, yBot - yTop);
          return (
            <rect
              key={`cap-${b.index}`}
              x={cx - 3.5}
              y={yTop}
              width={7}
              height={barH}
              rx={3}
              fill="#BBF7D0"
              opacity={0.85}
            />
          );
        })}

        {/* Continuous Mean trend line */}
        <polyline
          fill="none"
          stroke="#15803D"
          strokeWidth={1.6}
          strokeLinejoin="round"
          strokeLinecap="round"
          points={meanPoints}
        />

        {/* Interactive mean dots */}
        {buckets.map((b, idx) => {
          const cx = leftPad + idx * step + step / 2;
          const cy = yOf(b.mean);
          const dotColor =
            teamP90 > 0 && b.mean >= teamP90
              ? "var(--run-highroll)"
              : teamP10 > 0 && b.mean <= teamP10
                ? "var(--run-bust)"
                : "#16A34A";

          return (
            <g
              key={b.index}
              className="cursor-pointer"
              onMouseEnter={() =>
                setHoverInfo(
                  `Bucket ${b.index + 1} (${b.run_count} runs): P10 ${formatCompactPts(b.p10)} · Avg ${formatCompactPts(b.mean)} · P90 ${formatCompactPts(b.p90)}${b.parfait_count > 0 ? ` · ${b.parfait_count} Parfait` : ""}`,
                )
              }
              onMouseLeave={() => setHoverInfo(null)}
            >
              <rect x={leftPad + idx * step} y={0} width={step} height={height} fill="transparent" />
              {b.parfait_count > 0 && (
                <circle cx={cx} cy={cy} r={4.5} fill="none" stroke="var(--run-parfait)" strokeWidth={1.3} />
              )}
              <circle cx={cx} cy={cy} r={2.6} fill={dotColor} />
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
