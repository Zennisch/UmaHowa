import { useState } from "react";
import { FolderSearch } from "lucide-react";
import type { SampleWindow } from "../../bindings";
import { TopCompanionBar } from "../../components/layout/TopCompanionBar";
import { useAppDataStatus, useRescanCaptures, useSquadOverview } from "../../hooks/useTeamTrials";
import { distanceBadgeColor, formatPts } from "../../lib/format";
import { CharaSquadCard } from "./CharaSquadCard";
import { TeamFormBanner } from "./TeamFormBanner";

interface SquadOverviewScreenProps {
  onOpenUma: (trainedCharaId: number, distanceType: number) => void;
  onOpenSettings: () => void;
}

export function SquadOverviewScreen({
  onOpenUma,
  onOpenSettings,
}: SquadOverviewScreenProps) {
  const [window, setWindow] = useState<SampleWindow>({ kind: "current_lineup" });
  const [focusIssues, setFocusIssues] = useState(false);

  const { data: overview, isLoading, error } = useSquadOverview(window);
  const { data: appStatus } = useAppDataStatus();
  const rescan = useRescanCaptures();

  const totalIssues =
    overview?.distances.reduce((acc, d) => acc + d.issue_count, 0) ?? 0;

  return (
    <div className="h-screen w-full bg-[var(--bg-canvas)] p-5 flex flex-col gap-3.5 overflow-hidden">
      <TopCompanionBar
        window={window}
        onChangeWindow={setWindow}
        focusIssues={focusIssues}
        onToggleFocusIssues={() => setFocusIssues((v) => !v)}
        issueCount={totalIssues}
        totalMatches={appStatus?.total_matches ?? 0}
        currentLineupCount={
          window.kind === "current_lineup" ? overview?.banner.total_matches ?? 0 : 0
        }
        onRescan={() => rescan.mutate()}
        isRescanning={rescan.isPending}
        onOpenSettings={onOpenSettings}
      />

      {isLoading ? (
        <div className="flex-1 flex items-center justify-center text-sm font-bold text-[var(--text-secondary)]">
          Loading Team Trials telemetry...
        </div>
      ) : error ? (
        <div className="flex-1 flex items-center justify-center text-sm font-bold text-[#E11D48]">
          Failed to load data: {error.message}
        </div>
      ) : !overview || !overview.has_data ? (
        <div className="flex-1 bg-white border border-[var(--border-soft)] rounded-2xl flex flex-col items-center justify-center gap-3 p-8 text-center">
          <div className="w-12 h-12 rounded-2xl bg-[#EBF7EE] border border-[#BBF7D0] flex items-center justify-center text-[#16A34A]">
            <FolderSearch className="w-6 h-6" />
          </div>
          <h2 className="font-num font-extrabold text-xl text-[var(--text-primary)]">
            No Team Trials Matches Captured Yet
          </h2>
          <p className="text-sm text-[var(--text-secondary)] max-w-md">
            Drop or capture <code className="font-mono-dsl font-semibold">TT-*.json</code> files into{" "}
            <span className="font-mono-dsl text-xs bg-[var(--bg-subtle)] px-2 py-0.5 rounded border border-[var(--border-soft)]">
              {appStatus?.captures_dir ?? "%LOCALAPPDATA%\\UmaHowa\\captures\\Team trials"}
            </span>{" "}
            and UmaHowa will ingest them automatically.
          </p>
          <button
            type="button"
            onClick={() => rescan.mutate()}
            disabled={rescan.isPending}
            className="mt-2 h-9 px-5 rounded-full bg-[#22A85A] text-white text-xs font-bold shadow-xs hover:bg-[#1C914D] transition-colors cursor-pointer"
          >
            {rescan.isPending ? "Scanning..." : "Rescan Captures Folder"}
          </button>
        </div>
      ) : (
        <>
          <TeamFormBanner overview={overview} />

          {/* Section Header */}
          <div className="flex items-center justify-between px-1 shrink-0">
            <h2 className="font-num font-extrabold text-[17px] text-[var(--text-primary)]">
              Squad Formation
            </h2>
            <span className="text-xs font-semibold text-[var(--text-muted)]">
              12-segment bar shows P10–P90 score spread (wide = high RNG boom/bust) · Click any Uma for full Deep-Dive →
            </span>
          </div>

          {/* 5 Vertical Distance Columns */}
          <div className="flex-1 min-h-0 grid grid-cols-5 gap-3.5">
            {overview.distances.map((col) => {
              const isDirt = col.distance_type === 5;
              const laneBg = isDirt ? "var(--lane-dirt)" : "var(--lane-turf)";
              const headerTag =
                col.issue_count > 0
                  ? `${col.issue_count} Issue${col.issue_count > 1 ? "s" : ""}`
                  : col.style_comp_tag || "Balanced";

              return (
                <div
                  key={col.distance_type}
                  className="rounded-2xl border border-[var(--border-soft)] p-3 flex flex-col justify-between min-h-0"
                  style={{ backgroundColor: laneBg }}
                >
                  {/* Column Header */}
                  <div className="mb-2.5 shrink-0">
                    <div className="flex items-center justify-between">
                      <span
                        className="px-2.5 py-0.5 rounded-full text-[11px] font-extrabold text-white tracking-wider"
                        style={{ backgroundColor: distanceBadgeColor(col.distance_type) }}
                      >
                        {col.distance_label}
                      </span>
                      <span
                        className={`text-[11px] font-bold ${
                          col.issue_count > 0 ? "text-[#E11D48]" : "text-[#15803D]"
                        }`}
                      >
                        {headerTag}
                      </span>
                    </div>
                    <div className="flex items-baseline gap-1.5 mt-2">
                      <span className="font-num font-extrabold text-[22px] leading-none text-[var(--text-primary)]">
                        {formatPts(col.avg_round_score)}
                      </span>
                      <span className="text-[11px] font-semibold text-[var(--text-muted)]">
                        avg adj pts
                      </span>
                    </div>
                  </div>

                  {/* 3 Stacked Uma Cards */}
                  <div className="flex-1 flex flex-col justify-between gap-2.5 min-h-0">
                    {col.umas.map((uma) => (
                      <CharaSquadCard
                        key={uma.trained_chara_id}
                        uma={uma}
                        distanceType={col.distance_type}
                        focusIssues={focusIssues}
                        onSelect={onOpenUma}
                      />
                    ))}
                  </div>
                </div>
              );
            })}
          </div>
        </>
      )}
    </div>
  );
}
