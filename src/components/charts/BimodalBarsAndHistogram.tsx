import { useState } from "react";
import type { ScoreChartDto } from "../../bindings";
import { formatPts } from "../../lib/format";

interface BimodalBarsAndHistogramProps {
  chart: ScoreChartDto;
}

export function BimodalBarsAndHistogram({ chart }: BimodalBarsAndHistogramProps) {
  const [viewMode, setViewMode] = useState<"auto" | "runs" | "histogram">("auto");
  const [hoverText, setHoverText] = useState<string | null>(null);

  const effectiveMode =
    viewMode === "auto" ? (chart.total_runs > 45 ? "histogram" : "runs") : viewMode;

  const width = 440;
  const height = 94;
  const padB = 18;
  const plotH = height - padB - 6;

  return (
    <div>
      <div className="flex items-center justify-between mb-1.5">
        <div className="flex items-center gap-3 text-[11px] font-semibold text-[var(--text-secondary)]">
          <span className="inline-flex items-center gap-1">
            <span className="w-2 h-2 rounded-full bg-[var(--stat-wit)]" />
            Unique Procced
          </span>
          <span className="inline-flex items-center gap-1">
            <span className="w-2 h-2 rounded-full bg-[var(--stat-sta)]" />
            Unique Missed
          </span>
        </div>
        <div className="inline-flex rounded-md bg-[var(--bg-subtle)] p-0.5 border border-[var(--border-soft)] text-[10px] font-bold">
          <button
            type="button"
            onClick={() => setViewMode("runs")}
            className={`px-2 py-0.5 rounded ${
              effectiveMode === "runs"
                ? "bg-white text-[var(--text-primary)] shadow-xs"
                : "text-[var(--text-muted)] hover:text-[var(--text-primary)]"
            }`}
          >
            Runs
          </button>
          <button
            type="button"
            onClick={() => setViewMode("histogram")}
            className={`px-2 py-0.5 rounded ${
              effectiveMode === "histogram"
                ? "bg-white text-[var(--text-primary)] shadow-xs"
                : "text-[var(--text-muted)] hover:text-[var(--text-primary)]"
            }`}
          >
            14-Bin Dist
          </button>
        </div>
      </div>

      <div className="relative">
        {effectiveMode === "runs" ? (
          <svg viewBox={`0 0 ${width} ${height}`} className="w-full h-[94px]">
            {(() => {
              const runs = chart.recent_runs;
              if (runs.length === 0) return null;
              const maxScore = Math.max(...runs.map((r) => r.adj_score), 80_000);
              const minScore = Math.min(...runs.map((r) => r.adj_score), 25_000) * 0.85;
              const span = Math.max(maxScore - minScore, 1);
              const gap = 3;
              const barW = Math.max(6, Math.min(14, Math.floor((width - (runs.length - 1) * gap) / runs.length)));
              const totalW = runs.length * barW + (runs.length - 1) * gap;
              const startX = Math.max(0, (width - totalW) / 2);

              return runs.map((r, i) => {
                const h = Math.max(8, ((r.adj_score - minScore) / span) * plotH);
                const x = startX + i * (barW + gap);
                const y = plotH + 4 - h;
                return (
                  <rect
                    key={r.match_id}
                    x={x}
                    y={y}
                    width={barW}
                    height={h}
                    rx={3}
                    fill={r.unique_procced ? "#16A34A" : "#E11D48"}
                    className="cursor-pointer hover:opacity-80"
                    onMouseEnter={() =>
                      setHoverText(
                        `#${r.finish_order} · ${formatPts(r.adj_score)} pts · ${
                          r.unique_procced ? "Unique OK" : "Unique Missed"
                        }`,
                      )
                    }
                    onMouseLeave={() => setHoverText(null)}
                  />
                );
              });
            })()}
          </svg>
        ) : (
          <svg viewBox={`0 0 ${width} ${height}`} className="w-full h-[94px]">
            {(() => {
              const bins = chart.histogram;
              const maxCount = Math.max(...bins.map((b) => b.procced_count + b.missed_count), 1);
              const colW = width / bins.length;
              return bins.map((b, i) => {
                const total = b.procced_count + b.missed_count;
                const missedH = (b.missed_count / maxCount) * plotH;
                const procH = (b.procced_count / maxCount) * plotH;
                const x = i * colW + 3;
                const bw = colW - 6;
                const yMissed = plotH + 4 - missedH;
                const yProc = yMissed - procH;

                return (
                  <g
                    key={b.label}
                    className="cursor-pointer"
                    onMouseEnter={() =>
                      setHoverText(
                        `${b.label}: ${total} runs (${b.procced_count} Unique OK, ${b.missed_count} Missed)`,
                      )
                    }
                    onMouseLeave={() => setHoverText(null)}
                  >
                    {b.missed_count > 0 && (
                      <rect x={x} y={yMissed} width={bw} height={missedH} rx={2} fill="#E11D48" />
                    )}
                    {b.procced_count > 0 && (
                      <rect x={x} y={yProc} width={bw} height={procH} rx={2} fill="#16A34A" />
                    )}
                    {(i === 0 || i === 5 || i === 9 || i === 13) && (
                      <text
                        x={x + bw / 2}
                        y={height - 3}
                        textAnchor="middle"
                        fontSize="9"
                        fill="#7C8F85"
                        fontWeight="600"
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

        {hoverText && (
          <div className="absolute -top-6 right-0 bg-[#16221C] text-white text-[11px] font-medium px-2 py-0.5 rounded shadow-sm pointer-events-none whitespace-nowrap">
            {hoverText}
          </div>
        )}
      </div>
    </div>
  );
}
