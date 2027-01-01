import { useState } from "react";
import type { PlaybookStyleFilter } from "../../bindings";
import { useUmaDeepDive } from "../../hooks/useTeamTrials";
import { DrillDownBar } from "./DrillDownBar";
import { ProfileAndTrendColumn } from "./ProfileAndTrendColumn";
import { SkillAuditColumn } from "./SkillAuditColumn";
import { SnapshotHistoryColumn } from "./SnapshotHistoryColumn";

interface UmaDeepDiveScreenProps {
  trainedCharaId: number;
  distanceType: number;
  onSelectUma: (trainedCharaId: number) => void;
  onBack: () => void;
  onOpenSettings: () => void;
}

export function UmaDeepDiveScreen({
  trainedCharaId,
  distanceType,
  onSelectUma,
  onBack,
  onOpenSettings,
}: UmaDeepDiveScreenProps) {
  const [playbookFilter, setPlaybookFilter] = useState<PlaybookStyleFilter>("all");
  const { data, isLoading, error } = useUmaDeepDive(
    trainedCharaId,
    distanceType,
    playbookFilter,
  );

  return (
    <div className="h-screen w-full bg-[var(--bg-canvas)] p-5 flex flex-col gap-3.5 overflow-hidden">
      {isLoading ? (
        <div className="flex-1 flex items-center justify-center text-sm font-bold text-[var(--text-secondary)]">
          Loading Uma Deep-Dive...
        </div>
      ) : error || !data ? (
        <div className="flex-1 flex flex-col items-center justify-center gap-3 text-sm font-bold text-[#E11D48]">
          <span>Failed to load Deep-Dive: {error?.message ?? "No data"}</span>
          <button
            type="button"
            onClick={onBack}
            className="h-8 px-4 rounded-full bg-white border border-[var(--border-soft)] text-[var(--text-primary)] text-xs font-bold"
          >
            Back to Squad
          </button>
        </div>
      ) : (
        <>
          <DrillDownBar
            distanceType={data.profile.distance_type}
            distanceLabel={data.profile.distance_label}
            teammates={data.teammate_breakdown}
            selectedTrainedCharaId={data.profile.trained_chara_id}
            racesCount={data.profile.races_count}
            onBack={onBack}
            onSelectTeammate={onSelectUma}
            onOpenSettings={onOpenSettings}
          />

          <div className="flex-1 min-h-0 grid grid-cols-[minmax(380px,484fr)_minmax(420px,536fr)_minmax(380px,508fr)] gap-3.5">
            <ProfileAndTrendColumn data={data} />
            <SkillAuditColumn
              data={data}
              playbookFilter={playbookFilter}
              onChangePlaybookFilter={setPlaybookFilter}
            />
            <SnapshotHistoryColumn data={data} onSelectSnapshot={onSelectUma} />
          </div>
        </>
      )}
    </div>
  );
}
