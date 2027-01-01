import { ArrowLeft, Settings } from "lucide-react";
import type { TeammateScoreBreakdownDto } from "../../bindings";
import { distanceBadgeColor, formatCompactPts } from "../../lib/format";

interface DrillDownBarProps {
  distanceType: number;
  distanceLabel: string;
  teammates: TeammateScoreBreakdownDto[];
  selectedTrainedCharaId: number;
  racesCount: number;
  onBack: () => void;
  onSelectTeammate: (trainedCharaId: number) => void;
  onOpenSettings: () => void;
}

export function DrillDownBar({
  distanceType,
  distanceLabel,
  teammates,
  selectedTrainedCharaId,
  racesCount,
  onBack,
  onSelectTeammate,
  onOpenSettings,
}: DrillDownBarProps) {
  return (
    <header className="h-[52px] bg-white border border-[var(--border-soft)] rounded-2xl px-4 flex items-center justify-between shadow-2xs shrink-0">
      <div className="flex items-center gap-2.5">
        <button
          type="button"
          onClick={onBack}
          className="h-8 px-3 rounded-full bg-[var(--bg-subtle)] hover:bg-[#E7EFEA] border border-[var(--border-soft)] text-xs font-bold text-[var(--text-primary)] inline-flex items-center gap-1.5 transition-colors cursor-pointer"
        >
          <ArrowLeft className="w-3.5 h-3.5" />
          Back to Squad
        </button>

        {/* Same height (h-8) as sibling pills, rounded-lg per Figma */}
        <span
          className="h-8 px-3 rounded-lg inline-flex items-center text-[11px] font-extrabold text-white tracking-wider shrink-0"
          style={{ backgroundColor: distanceBadgeColor(distanceType) }}
        >
          {distanceLabel}
        </span>

        <div className="flex items-center gap-1.5">
          {teammates.map((tm) => {
            const active = tm.trained_chara_id === selectedTrainedCharaId;
            return (
              <button
                key={tm.trained_chara_id}
                type="button"
                onClick={() => onSelectTeammate(tm.trained_chara_id)}
                className={`h-8 px-3 rounded-full text-xs font-bold border inline-flex items-center gap-1.5 transition-all cursor-pointer ${
                  active
                    ? "bg-[#EBF7EE] text-[#15803D] border-[#86EFAC] shadow-2xs"
                    : "bg-white text-[var(--text-secondary)] border-[var(--border-soft)] hover:bg-[var(--bg-subtle)]"
                }`}
              >
                {active && <span className="w-2 h-2 rounded-full bg-[#22A85A] shrink-0" />}
                <span>{tm.name}</span>
                <span className="font-num text-[11px] opacity-80">
                  · {formatCompactPts(tm.total)}
                </span>
              </button>
            );
          })}
        </div>
      </div>

      <div className="flex items-center gap-2">
        <div className="h-8 px-3 rounded-full bg-[var(--bg-subtle)] border border-[var(--border-soft)] inline-flex items-center text-xs font-bold text-[var(--text-secondary)] font-num">
          Viewing: Snapshot #{selectedTrainedCharaId.toLocaleString("en-US")} ({racesCount} races)
        </div>
        <button
          type="button"
          onClick={onOpenSettings}
          title="Open Settings & Howa Manager"
          className="h-8 w-8 rounded-full bg-[var(--bg-subtle)] hover:bg-[#E7EFEA] border border-[var(--border-soft)] flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] cursor-pointer transition-colors"
        >
          <Settings className="w-3.5 h-3.5" />
        </button>
      </div>
    </header>
  );
}
