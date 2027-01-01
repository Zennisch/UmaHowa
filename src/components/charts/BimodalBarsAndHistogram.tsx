import { useState } from "react";
import type { ConsistencySummaryDto, ScoreChartDto } from "../../bindings";
import { formatCompactPts, formatPts } from "../../lib/format";

interface BimodalBarsAndHistogramProps {
  chart: ScoreChartDto;
  consistency: ConsistencySummaryDto;
}

export function BimodalBarsAndHistogram({
  chart,
  consistency,
}: BimodalBarsAndHistogramProps) {
  const [viewMode, setViewMode] = useState<"auto" | "runs" | "histogram">("auto");
  const [hoverInfo, setHoverInfo] = useState<{
    main: string;
    rushedPenalty?: number;
  } | null>(null);

  const effectiveMode =
    viewMode === "auto" ? (chart.total_runs > 45 ? "histogram" : "runs") : viewMode;

  const rushedInRecent = chart.recent_runs.filter((r) => r.flat_penalty_score < 0).length;

  const width = 432;
  const height = 84;
  const padB = effectiveMode === "histogram" ? 16 : 10;
  const plotH = height - padB - 4;

  return (
    <div className="rounded-xl bg-[var(--bg-subtle)] border border-[var(--border-soft)] p-2.5">
      {/* Top row: non-overlapping hover readout on left + mode toggle on right */}
      <div className="flex items-center justify-between gap-2 mb-1.5 min-h-[22px]">
        <div className="text-[11px] font-semibold text-[var(--text-secondary)] truncate">
          {hoverInfo ? (
            <span className="font-bold text-[var(--text-primary)]">
              {hoverInfo.main}
              {hoverInfo.rushedPenalty != null && hoverInfo.rushedPenalty < 0 && (
                <span className="text-amber-600">
                  {" "}
                  · Rushed ({formatPts(hoverInfo.rushedPenalty)})
                </span>
              )}
            </span>
          ) : effectiveMode === "runs" ? (
            <span>Last {chart.recent_runs.length} runs (chronological)</span>
          ) : (
            <span>12-bin score distribution ({chart.total_runs} runs)</span>
          )}
        </div>
        <div className="inline-flex rounded-md bg-white p-0.5 border border-[var(--border-soft)] text-[10px] font-bold shrink-0">
          <button
            type="button"
            onClick={() => setViewMode("runs")}
            className={`px-2 py-0.5 rounded cursor-pointer ${
              effectiveMode === "runs"
                ? "bg-[var(--bg-subtle)] text-[var(--text-primary)] shadow-2xs"
                : "text-[var(--text-muted)] hover:text-[var(--text-primary)]"
            }`}
          >
            Runs
          </button>
          <button
            type="button"
            onClick={() => setViewMode("histogram")}
            className={`px-2 py-0.5 rounded cursor-pointer ${
              effectiveMode === "histogram"
                ? "bg-[var(--bg-subtle)] text-[var(--text-primary)] shadow-2xs"
                : "text-[var(--text-muted)] hover:text-[var(--text-primary)]"
            }`}
          >
            12-Bin Dist
          </button>
        </div>
      </div>

      {/* Plot area */}
      {effectiveMode === "runs" ? (
        <svg viewBox={`0 0 ${width} ${height}`} className="w-full h-[84px]">
          {(() => {
            const runs = chart.recent_runs;
            if (runs.length === 0) return null;
            const rawMin = Math.min(...runs.map((r) => r.adj_score));
            const rawMax = Math.max(...runs.map((r) => r.adj_score));
            const pad = Math.max((rawMax - rawMin) * 0.18, 2_000);
            const minScore = Math.max(0, rawMin - pad);
            const maxScore = rawMax + pad * 0.3;
            const span = Math.max(maxScore - minScore, 1);

            const gap = runs.length > 30 ? 2.5 : 4;
            const barW = Math.max(
              5,
              Math.min(18, (width - (runs.length - 1) * gap) / runs.length),
            );
            const totalW = runs.length * barW + (runs.length - 1) * gap;
            const startX = Math.max(0, (width - totalW) / 2);

            return runs.map((r, i) => {
              const h = Math.max(10, ((r.adj_score - minScore) / span) * plotH);
              const x = startX + i * (barW + gap);
              const y = plotH + 2 - h;
              const isRushed = r.flat_penalty_score < 0;
              return (
                <g
                  key={r.match_id}
                  className="cursor-pointer group"
                  onMouseEnter={() =>
                    setHoverInfo({
                      main: `#${r.finish_order} · ${formatPts(r.adj_score)} pts · ${
                        r.unique_procced ? "Unique OK" : "Unique Missed"
                      }`,
                      rushedPenalty: isRushed ? r.flat_penalty_score : undefined,
                    })
                  }
                  onMouseLeave={() => setHoverInfo(null)}
                >
                  <rect x={x} y={0} width={barW} height={height} fill="transparent" />
                  <rect
                    x={x}
                    y={y}
                    width={barW}
                    height={h}
                    rx={3}
                    fill={r.unique_procced ? "#16A34A" : "#E11D48"}
                    className="group-hover:opacity-80"
                  />
                  {isRushed && (
                    <circle
                      cx={x + barW / 2}
                      cy={plotH + 7}
                      r={2}
                      fill="#F59E0B"
                    />
                  )}
                </g>
              );
            });
          })()}
        </svg>
      ) : (
        <svg viewBox={`0 0 ${width} ${height}`} className="w-full h-[84px]">
          {(() => {
            const bins = chart.histogram;
            const maxCount = Math.max(
              ...bins.map((b) => b.procced_count + b.missed_count),
              1,
            );
            const colW = width / Math.max(bins.length, 1);
            return bins.map((b, i) => {
              const total = b.procced_count + b.missed_count;
              const missedH = (b.missed_count / maxCount) * plotH;
              const procH = (b.procced_count / maxCount) * plotH;
              const x = i * colW + 3;
              const bw = Math.max(6, colW - 6);
              const yMissed = plotH + 2 - missedH;
              const yProc = yMissed - procH;

              const rangeLabel = b.max_exclusive
                ? `${formatCompactPts(b.min_inclusive)}–${formatCompactPts(b.max_exclusive)}`
                : `${formatCompactPts(b.min_inclusive)}+`;

              return (
                <g
                  key={`${b.label}-${i}`}
                  className="cursor-pointer"
                  onMouseEnter={() =>
                    setHoverInfo({
                      main: `${rangeLabel}: ${total} runs (${b.procced_count} Unique OK, ${b.missed_count} Missed)`,
                    })
                  }
                  onMouseLeave={() => setHoverInfo(null)}
                >
                  <rect x={i * colW} y={0} width={colW} height={plotH + 4} fill="transparent" />
                  {b.missed_count > 0 && (
                    <rect x={x} y={yMissed} width={bw} height={Math.max(2, missedH)} rx={2} fill="#E11D48" />
                  )}
                  {b.procced_count > 0 && (
                    <rect x={x} y={yProc} width={bw} height={Math.max(2, procH)} rx={2} fill="#16A34A" />
                  )}
                  {(i === 0 || i === 4 || i === 8 || i === bins.length - 1) && (
                    <text
                      x={x + bw / 2}
                      y={height - 2}
                      textAnchor="middle"
                      fontSize="9"
                      fill="#7C8F85"
                      fontWeight="700"
                    >
                      {b.label}
                    </text>
                  )}
                </g>
              );
            });
          })()}
        </svg>
      )}

      {/* Bottom Figma-contract Caption */}
      <div className="flex items-center justify-between gap-2 pt-1.5 mt-1 border-t border-[var(--border-soft)]/70 text-[11px] font-semibold text-[var(--text-secondary)]">
        <span className="inline-flex items-center gap-1.5 truncate">
          <span className="w-2 h-2 rounded-full bg-[var(--stat-wit)] shrink-0" />
          Unique Procced:{" "}
          <strong className="font-num text-[var(--text-primary)]">
            {formatCompactPts(consistency.unique_procced_avg)}
          </strong>{" "}
          avg ({consistency.unique_procced_count})
        </span>
        <div className="inline-flex items-center gap-3 shrink-0">
          {effectiveMode === "runs" && rushedInRecent > 0 && (
            <span className="inline-flex items-center gap-1 text-amber-600">
              <span className="w-1.5 h-1.5 rounded-full bg-amber-500 shrink-0" />
              Rushed ({rushedInRecent})
            </span>
          )}
          <span className="inline-flex items-center gap-1.5 truncate">
            <span className="w-2 h-2 rounded-full bg-[var(--stat-sta)] shrink-0" />
            Unique Missed:{" "}
            <strong className="font-num text-[var(--text-primary)]">
              {consistency.unique_missed_count > 0
                ? formatCompactPts(consistency.unique_missed_avg)
                : "—"}
            </strong>{" "}
            ({consistency.unique_missed_count})
          </span>
        </div>
      </div>
    </div>
  );
}
