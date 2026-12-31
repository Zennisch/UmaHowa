import type { TeammateScoreBreakdownDto } from "../../bindings";
import { formatPts } from "../../lib/format";

interface StackedScoreBarProps {
  row: TeammateScoreBreakdownDto;
  maxTotal: number;
}

export function StackedScoreBar({ row, maxTotal }: StackedScoreBarProps) {
  const safeMax = Math.max(maxTotal, 1);
  const pct = (val: number) => `${Math.max(0, (val / safeMax) * 100)}%`;

  return (
    <div
      className={`rounded-lg px-2.5 py-2 transition-colors ${
        row.is_selected
          ? "bg-[#F0FDF4] border border-[#BBF7D0]"
          : "bg-[var(--bg-subtle)] border border-transparent"
      }`}
    >
      <div className="flex items-center justify-between text-xs mb-1">
        <div className="flex items-center gap-1.5 min-w-0">
          <span className="font-bold text-[var(--text-primary)] truncate">{row.name}</span>
          <span className="text-[10px] font-bold px-1.5 py-0.5 rounded bg-white text-[var(--text-secondary)] border border-[var(--border-soft)]">
            {row.running_style_label}
            {row.is_ace ? " · ACE" : ""}
          </span>
        </div>
        <span className="font-num font-bold text-[var(--text-primary)] shrink-0">
          {formatPts(row.total)}
        </span>
      </div>

      <div className="h-2.5 w-full rounded-full bg-[#E5ECE8] overflow-hidden flex gap-0.5">
        <div
          style={{ width: pct(row.placement), backgroundColor: "var(--stat-guts)" }}
          title={`Placement: ${formatPts(row.placement)}`}
        />
        <div
          style={{ width: pct(row.unique_score), backgroundColor: "var(--stat-spd)" }}
          title={`Unique: ${formatPts(row.unique_score)}`}
        />
        <div
          style={{ width: pct(row.skills), backgroundColor: "var(--stat-pow)" }}
          title={`Normal Skills: ${formatPts(row.skills)}`}
        />
        <div
          style={{ width: pct(row.positioning), backgroundColor: "var(--stat-wit)" }}
          title={`Positioning: ${formatPts(row.positioning)}`}
        />
      </div>

      <div className="flex items-center justify-between text-[10px] text-[var(--text-muted)] mt-1 font-num">
        <span>
          Pl {formatPts(row.placement)} · Uq {formatPts(row.unique_score)} · Sk{" "}
          {formatPts(row.skills)} · Pos {formatPts(row.positioning)}
        </span>
        <span className="font-bold text-[var(--text-secondary)]">Podium {row.podium_rate}%</span>
      </div>
    </div>
  );
}
