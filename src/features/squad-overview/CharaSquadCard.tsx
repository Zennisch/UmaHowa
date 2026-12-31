import type { UmaSquadCardDto } from "../../bindings";
import { AssetImage } from "../../components/layout/AssetImage";
import { SpreadMeter12 } from "../../components/charts/SpreadMeter12";
import { formatCompactPts, formatPts } from "../../lib/format";

interface CharaSquadCardProps {
  uma: UmaSquadCardDto;
  distanceType: number;
  focusIssues: boolean;
  onSelect: (trainedCharaId: number, distanceType: number) => void;
}

export function CharaSquadCard({
  uma,
  distanceType,
  focusIssues,
  onSelect,
}: CharaSquadCardProps) {
  const isIssue =
    uma.status_flag === "underperforming" || uma.status_flag === "volatile";
  const dimmed = focusIssues && !isIssue;

  const cardBorder =
    uma.status_flag === "underperforming"
      ? "border-[#E11D48] ring-1 ring-[#E11D48]/20"
      : uma.status_flag === "volatile"
        ? "border-[#D97706] ring-1 ring-[#D97706]/20"
        : "border-[var(--border-soft)] hover:border-[#9EB5A7]";

  const scoreColor =
    uma.status_flag === "underperforming"
      ? "text-[#E11D48]"
      : uma.status_flag === "volatile"
        ? "text-[#D97706]"
        : "text-[var(--text-primary)]";

  const stabilityText =
    uma.races_count < 10
      ? `Low sample (${uma.races_count})`
      : uma.status_flag === "underperforming"
        ? `Avg #${uma.avg_finish.toFixed(1)} (±${uma.swing_pct.toFixed(0)}%)`
        : uma.status_flag === "volatile"
          ? `Volatile (±${uma.swing_pct.toFixed(0)}%)`
          : `Stable (±${uma.swing_pct.toFixed(0)}%)`;

  const stabilityColor =
    uma.status_flag === "underperforming"
      ? "text-[#E11D48]"
      : uma.status_flag === "volatile"
        ? "text-[#D97706]"
        : uma.status_flag === "low_sample"
          ? "text-[var(--text-muted)]"
          : "text-[#16A34A]";

  const pillStyles =
    uma.status_flag === "underperforming"
      ? "bg-[#FFF1F2] text-[#E11D48]"
      : uma.status_flag === "volatile"
        ? "bg-[#FFFBEB] text-[#B45309]"
        : uma.status_flag === "low_sample"
          ? "bg-[var(--bg-subtle)] text-[var(--text-secondary)]"
          : "bg-[#EBF7EE] text-[#15803D]";

  const dotColor =
    uma.status_flag === "underperforming"
      ? "#E11D48"
      : uma.status_flag === "volatile"
        ? "#D97706"
        : uma.status_flag === "low_sample"
          ? "#64748B"
          : "#22A85A";

  return (
    <button
      type="button"
      onClick={() => onSelect(uma.trained_chara_id, distanceType)}
      className={`w-full text-left bg-white rounded-xl p-3 border transition-all cursor-pointer flex flex-col justify-between gap-2.5 shadow-2xs hover:shadow-sm ${cardBorder} ${
        dimmed ? "opacity-45" : "opacity-100"
      }`}
    >
      {/* Top row: Thumbnail + Name/Style + Score */}
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-2.5 min-w-0">
          <AssetImage
            kind="chara"
            id={uma.card_id}
            size={44}
            colorMain={uma.color_main}
            alt={uma.name}
            className="rounded-xl shrink-0"
          />
          <div className="min-w-0">
            <div className="font-bold text-[14px] leading-tight text-[var(--text-primary)] truncate">
              {uma.name}
            </div>
            <div className="text-[11px] font-bold text-[var(--text-muted)] tracking-wide mt-0.5">
              {uma.running_style_label}
              {uma.is_ace ? " · ACE" : ""}
            </div>
          </div>
        </div>

        <div className="text-right shrink-0">
          <div className={`font-num font-extrabold text-[17px] leading-tight ${scoreColor}`}>
            {formatPts(uma.avg_adjusted_score)}
          </div>
          <div className="text-[10px] font-semibold text-[var(--text-muted)]">avg adj</div>
        </div>
      </div>

      {/* Middle row: P10-P90 + 12-Segment Spread Meter */}
      <div>
        <div className="flex items-center justify-between text-[11px] font-semibold mb-1.5">
          <span className="text-[var(--text-muted)] font-num">
            P10–P90: {formatCompactPts(uma.p10_score)} – {formatCompactPts(uma.p90_score)}
          </span>
          <span className={`font-bold ${stabilityColor}`}>{stabilityText}</span>
        </div>
        <SpreadMeter12
          p10={uma.p10_score}
          mean={uma.avg_adjusted_score}
          p90={uma.p90_score}
          statusFlag={uma.status_flag}
        />
      </div>

      {/* Bottom row: Diagnostic Status Pill */}
      <div className={`rounded-lg px-2.5 py-1.5 text-[11px] font-bold flex items-center gap-1.5 ${pillStyles}`}>
        <span className="w-1.5 h-1.5 rounded-full shrink-0" style={{ backgroundColor: dotColor }} />
        <span className="truncate">{uma.primary_tag}</span>
      </div>
    </button>
  );
}
