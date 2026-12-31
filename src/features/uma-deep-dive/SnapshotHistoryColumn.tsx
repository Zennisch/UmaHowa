import { useState } from "react";
import type { UmaDeepDiveDto } from "../../bindings";
import { SkillHoverTrigger } from "../../components/skill/SkillHoverTooltip";
import { useSnapshotDiff } from "../../hooks/useTeamTrials";
import { formatDateRange, formatPts, formatSignedPts } from "../../lib/format";

interface SnapshotHistoryColumnProps {
  data: UmaDeepDiveDto;
  onSelectSnapshot: (trainedCharaId: number) => void;
}

export function SnapshotHistoryColumn({ data, onSelectSnapshot }: SnapshotHistoryColumnProps) {
  const { snapshots, default_diff, profile } = data;
  const [compareId, setCompareId] = useState<number | null>(
    default_diff?.target_id ?? null,
  );

  const effectiveCompareId =
    compareId && compareId !== profile.trained_chara_id
      ? compareId
      : snapshots.find((s) => s.trained_chara_id !== profile.trained_chara_id)?.trained_chara_id ?? null;

  const { data: customDiff } = useSnapshotDiff(
    profile.trained_chara_id,
    effectiveCompareId,
    profile.distance_type,
  );

  const diff = customDiff ?? default_diff;
  const bestScore = Math.max(...snapshots.map((s) => s.avg_adjusted_score), 0);

  return (
    <div className="flex flex-col gap-3 min-h-0">
      {/* Upper: Snapshot History */}
      <section className="flex-1 min-h-0 bg-white border border-[var(--border-soft)] rounded-2xl p-4 shadow-2xs flex flex-col">
        <div className="flex items-center justify-between mb-2.5 shrink-0">
          <h3 className="font-num font-extrabold text-[14px] text-[var(--text-primary)]">
            Snapshot History ({snapshots.length})
          </h3>
          <span className="text-[11px] font-semibold text-[var(--text-muted)]">
            Click to view or compare
          </span>
        </div>

        <div className="flex-1 min-h-0 overflow-y-auto flex flex-col gap-2 pr-1">
          {snapshots.map((snap) => {
            const isBest = snap.avg_adjusted_score === bestScore && snapshots.length > 1;
            const isCompareTarget = snap.trained_chara_id === effectiveCompareId;

            return (
              <div
                key={snap.trained_chara_id}
                onClick={() => onSelectSnapshot(snap.trained_chara_id)}
                className={`rounded-xl border p-2.5 transition-all cursor-pointer ${
                  snap.is_current
                    ? "bg-[#F0FDF4] border-[#86EFAC]"
                    : isCompareTarget
                      ? "bg-[#EFF6FF] border-[#93C5FD]"
                      : "bg-[var(--bg-subtle)]/50 border-[var(--border-soft)] hover:bg-white"
                }`}
              >
                <div className="flex items-center justify-between gap-2">
                  <div className="flex items-center gap-1.5 min-w-0">
                    <span className="font-num font-extrabold text-xs text-[var(--text-primary)]">
                      #{snap.trained_chara_id}
                    </span>
                    {snap.is_current && (
                      <span className="px-1.5 py-0.5 rounded bg-[#22A85A] text-white text-[9.5px] font-extrabold">
                        VIEWING
                      </span>
                    )}
                    {isBest && (
                      <span className="px-1.5 py-0.5 rounded bg-[#FEF3C7] text-[#B45309] text-[9.5px] font-extrabold">
                        BEST
                      </span>
                    )}
                    <span className="text-[11px] font-semibold text-[var(--text-muted)] truncate">
                      {formatDateRange(snap.first_seen_at, snap.last_seen_at)} · {snap.races_count}r
                    </span>
                  </div>

                  <div className="flex items-center gap-2 shrink-0">
                    {!snap.is_current && (
                      <button
                        type="button"
                        onClick={(e) => {
                          e.stopPropagation();
                          setCompareId(snap.trained_chara_id);
                        }}
                        className="px-2 py-0.5 rounded bg-white border border-[var(--border-soft)] text-[10px] font-bold text-[var(--text-secondary)] hover:text-[var(--text-primary)] cursor-pointer"
                      >
                        {isCompareTarget ? "Comparing" : "Compare"}
                      </button>
                    )}
                    <span className="font-num font-extrabold text-sm text-[var(--text-primary)]">
                      {formatPts(snap.avg_adjusted_score)}
                    </span>
                  </div>
                </div>

                <div className="flex items-center justify-between text-[11px] text-[var(--text-secondary)] mt-1.5 font-num">
                  <span>
                    {snap.speed}/{snap.stamina}/{snap.power}/{snap.guts}/{snap.wiz}
                  </span>
                  <span>
                    Avg #{snap.avg_finish.toFixed(1)} · Unique {snap.unique_proc_rate.toFixed(0)}%
                  </span>
                </div>
              </div>
            );
          })}
        </div>
      </section>

      {/* Lower: Automated Snapshot Diff */}
      <section className="flex-1 min-h-0 bg-white border border-[var(--border-soft)] rounded-2xl p-4 shadow-2xs flex flex-col">
        <div className="flex items-center justify-between mb-2.5 shrink-0">
          <h3 className="font-num font-extrabold text-[14px] text-[var(--text-primary)]">
            Automated Snapshot Diff
          </h3>
          {diff && (
            <span className="text-[11px] font-bold font-num text-[var(--text-secondary)]">
              #{diff.base_id} vs #{diff.target_id}
            </span>
          )}
        </div>

        {!diff ? (
          <div className="flex-1 flex items-center justify-center text-xs font-semibold text-[var(--text-muted)] text-center px-4">
            Only 1 snapshot recorded for this Uma on {profile.distance_label}. Train and run a new
            version to unlock automated diffing.
          </div>
        ) : (
          <div className="flex-1 min-h-0 overflow-y-auto flex flex-col gap-2.5 pr-1">
            {/* Summary Delta Banner */}
            <div className="rounded-xl bg-[var(--bg-subtle)] border border-[var(--border-soft)] p-2.5 flex items-center justify-between">
              <span className="text-xs font-bold text-[var(--text-secondary)]">
                Score Delta ({diff.base_style_comp} vs {diff.target_style_comp})
              </span>
              <span
                className={`font-num font-extrabold text-sm ${
                  diff.d_avg_score >= 0 ? "text-[#16A34A]" : "text-[#E11D48]"
                }`}
              >
                {formatSignedPts(diff.d_avg_score)} pts
              </span>
            </div>

            {/* 5 Stat Deltas */}
            <div className="flex flex-wrap gap-1.5">
              {(
                [
                  ["SPD", diff.stat_deltas.d_spd],
                  ["STA", diff.stat_deltas.d_sta],
                  ["POW", diff.stat_deltas.d_pow],
                  ["GUTS", diff.stat_deltas.d_guts],
                  ["WIT", diff.stat_deltas.d_wiz],
                  ["Skills", diff.d_skill_count],
                ] as const
              ).map(([label, val]) => (
                <span
                  key={label}
                  className={`px-2 py-0.5 rounded-md text-[11px] font-bold font-num border ${
                    val > 0
                      ? "bg-[#EBF7EE] text-[#15803D] border-[#BBF7D0]"
                      : val < 0
                        ? "bg-[#FFF1F2] text-[#E11D48] border-[#FECDD3]"
                        : "bg-[var(--bg-subtle)] text-[var(--text-muted)] border-[var(--border-soft)]"
                  }`}
                >
                  {label}: {val > 0 ? `+${val}` : val}
                </span>
              ))}
            </div>

            {/* Dropped Reliable Skills */}
            {diff.dropped_reliable_skills.length > 0 && (
              <div className="flex flex-col gap-1">
                <div className="text-[10px] font-extrabold uppercase tracking-wider text-[#E11D48]">
                  Dropped Reliable Skills (&ge;60% in #{diff.target_id})
                </div>
                {diff.dropped_reliable_skills.map((sk) => (
                  <SkillHoverTrigger key={sk.skill_id} skillId={sk.skill_id}>
                    <div className="rounded-lg bg-[#FFF1F2]/70 border border-[#FECDD3] px-2.5 py-1.5 flex items-center justify-between text-xs">
                      <span className="font-bold text-[var(--text-primary)] truncate">
                        {sk.name}
                      </span>
                      <span className="font-num font-bold text-[#E11D48] shrink-0">
                        {sk.proc_rate.toFixed(0)}%
                      </span>
                    </div>
                  </SkillHoverTrigger>
                ))}
              </div>
            )}

            {/* Added Low-Proc Skills */}
            {diff.added_low_proc_skills.length > 0 && (
              <div className="flex flex-col gap-1">
                <div className="text-[10px] font-extrabold uppercase tracking-wider text-[#B45309]">
                  Added Low-Proc Skills (&lt;15% in #{diff.base_id})
                </div>
                {diff.added_low_proc_skills.map((sk) => (
                  <SkillHoverTrigger key={sk.skill_id} skillId={sk.skill_id}>
                    <div className="rounded-lg bg-[#FFFBEB]/70 border border-[#FDE68A] px-2.5 py-1.5 flex items-center justify-between text-xs">
                      <span className="font-bold text-[var(--text-primary)] truncate">
                        {sk.name}
                      </span>
                      <span className="font-num font-bold text-[#B45309] shrink-0">
                        {sk.proc_rate.toFixed(0)}%
                      </span>
                    </div>
                  </SkillHoverTrigger>
                ))}
              </div>
            )}
          </div>
        )}
      </section>
    </div>
  );
}
