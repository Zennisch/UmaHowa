import { useState } from "react";
import type { UmaDeepDiveDto } from "../../bindings";
import { SkillHoverTrigger } from "../../components/skill/SkillHoverTooltip";
import { useSnapshotDiff } from "../../hooks/useTeamTrials";
import { formatDateRange, formatPts, formatSignedPts } from "../../lib/format";

interface SnapshotHistoryColumnProps {
  data: UmaDeepDiveDto;
  onSelectSnapshot: (trainedCharaId: number) => void;
}

const STAT_LABELS = ["SPD", "STA", "POW", "GUTS", "WIT"] as const;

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
                    Avg #{snap.avg_finish.toFixed(1)} · Unique {snap.unique_proc_rate.toFixed(1)}%
                  </span>
                </div>
              </div>
            );
          })}
        </div>
      </section>

      {/* Lower: Automated Snapshot Diff (Figma 13:799 contract) */}
      <section className="flex-1 min-h-0 bg-white border border-[var(--border-soft)] rounded-2xl p-4 shadow-2xs flex flex-col">
        <div className="flex items-center justify-between gap-2 mb-2 shrink-0">
          <h3 className="font-num font-extrabold text-[14px] text-[var(--text-primary)] truncate">
            {diff
              ? diff.d_avg_score >= 0
                ? `#${diff.base_id} Leads #${diff.target_id} by ${formatSignedPts(diff.d_avg_score)} pts`
                : `Why #${diff.target_id} Beat #${diff.base_id} by +${formatPts(Math.abs(diff.d_avg_score))} pts`
              : "Automated Snapshot Diff"}
          </h3>
        </div>

        {!diff ? (
          <div className="flex-1 flex items-center justify-center text-xs font-semibold text-[var(--text-muted)] text-center px-4">
            Only 1 snapshot recorded for this Uma on {profile.distance_label}. Train and run a new
            version to unlock automated diffing.
          </div>
        ) : (
          <div className="flex-1 min-h-0 overflow-y-auto flex flex-col gap-2 pr-1">
            {/* DeltaChips (old -> new (delta)) matching Figma 13:801 */}
            <div className="flex flex-wrap gap-1.5">
              {STAT_LABELS.map((lbl, idx) => {
                const oldVal = diff.target_stats[idx] ?? 0;
                const newVal = diff.base_stats[idx] ?? 0;
                const delta = newVal - oldVal;
                if (Math.abs(delta) < 20) return null;
                return (
                  <span
                    key={lbl}
                    className={`px-2 py-0.5 rounded-md text-[10.5px] font-bold font-num border ${
                      delta > 0
                        ? "bg-[#EBF7EE] text-[#15803D] border-[#BBF7D0]"
                        : "bg-[#FFF1F2] text-[#E11D48] border-[#FECDD3]"
                    }`}
                  >
                    {lbl}: {oldVal} → {newVal} ({delta > 0 ? `+${delta}` : delta})
                  </span>
                );
              })}

              <span className="px-2 py-0.5 rounded-md text-[10.5px] font-bold font-num bg-[var(--bg-subtle)] text-[var(--text-secondary)] border border-[var(--border-soft)]">
                Skills: {diff.target_skill_count} → {diff.base_skill_count} (
                {diff.d_skill_count > 0 ? `+${diff.d_skill_count}` : diff.d_skill_count})
              </span>

              {diff.base_style_comp !== diff.target_style_comp && (
                <span className="px-2 py-0.5 rounded-md text-[10.5px] font-bold bg-[#EFF6FF] text-[#2563EB] border border-[#BFDBFE]">
                  {diff.target_style_comp} → {diff.base_style_comp}
                </span>
              )}
            </div>

            {/* DiffFactorRows (Figma 13:808-13:831) */}
            <div className="flex flex-col gap-1.5">
              {/* 1. Unique Proc / Score Factor */}
              {(Math.abs(diff.d_unique_score) >= 300 ||
                Math.abs(diff.base_unique_rate - diff.target_unique_rate) >= 3.0) && (
                <div className="rounded-xl bg-[var(--bg-subtle)] border border-[var(--border-soft)] px-2.5 py-2 flex items-center gap-2.5">
                  <span
                    className={`px-2 py-1 rounded-md border text-[10.5px] font-extrabold font-num shrink-0 min-w-[70px] text-center ${
                      diff.d_unique_score >= 0
                        ? "bg-[#DBEAFE] text-[#2563EB] border-[#BFDBFE]"
                        : "bg-[#FFF1F2] text-[#E11D48] border-[#FECDD3]"
                    }`}
                  >
                    {formatSignedPts(diff.d_unique_score)} pts
                  </span>
                  <div className="min-w-0 flex-1">
                    <div className="text-xs font-bold text-[var(--text-primary)] truncate">
                      Unique proc {diff.target_unique_rate.toFixed(1)}% →{" "}
                      {diff.base_unique_rate.toFixed(1)}%
                    </div>
                    <div className="text-[11px] font-semibold text-[var(--text-muted)] truncate">
                      #{diff.target_id} ({diff.target_style_comp}, {diff.target_races}r) vs #
                      {diff.base_id} ({diff.base_style_comp}, {diff.base_races}r)
                    </div>
                  </div>
                </div>
              )}

              {/* 2. Dropped Reliable Skills (>=60% in target) */}
              {diff.dropped_reliable_skills.slice(0, 6).map((sk) => (
                <SkillHoverTrigger key={`drop-${sk.skill_id}`} skillId={sk.skill_id}>
                  <div className="rounded-xl bg-[var(--bg-subtle)] hover:bg-white border border-[var(--border-soft)] px-2.5 py-2 flex items-center gap-2.5 transition-colors cursor-default">
                    <span className="px-2 py-1 rounded-md bg-[#FFF1F2] text-[#E11D48] border border-[#FECDD3] text-[10.5px] font-extrabold font-num shrink-0 min-w-[70px] text-center">
                      Missing
                    </span>
                    <div className="min-w-0 flex-1">
                      <div className="text-xs font-bold text-[var(--text-primary)] truncate">
                        Missing {sk.name} (was {sk.proc_rate.toFixed(1)}% proc)
                      </div>
                      <div className="text-[11px] font-semibold text-[var(--text-muted)] truncate">
                        Triggered in {sk.procced_count} / {sk.total_races} races on #{diff.target_id}
                      </div>
                    </div>
                  </div>
                </SkillHoverTrigger>
              ))}

              {/* 3. Added Low-Proc Skills (<15% in base) */}
              {diff.added_low_proc_skills.slice(0, 4).map((sk) => (
                <SkillHoverTrigger key={`add-${sk.skill_id}`} skillId={sk.skill_id}>
                  <div className="rounded-xl bg-[var(--bg-subtle)] hover:bg-white border border-[var(--border-soft)] px-2.5 py-2 flex items-center gap-2.5 transition-colors cursor-default">
                    <span className="px-2 py-1 rounded-md bg-[#FFFBEB] text-[#B45309] border border-[#FDE68A] text-[10.5px] font-extrabold shrink-0 min-w-[70px] text-center">
                      Wasted SP
                    </span>
                    <div className="min-w-0 flex-1">
                      <div className="text-xs font-bold text-[var(--text-primary)] truncate">
                        Added {sk.name} ({sk.proc_rate.toFixed(1)}% in {sk.total_races} races)
                      </div>
                      <div className="text-[11px] font-semibold text-[var(--text-muted)] truncate">
                        Low-proc skill in #{diff.base_id}
                        {sk.cost ? ` · Base cost ${sk.cost} SP` : ""}
                      </div>
                    </div>
                  </div>
                </SkillHoverTrigger>
              ))}

              {diff.dropped_reliable_skills.length === 0 &&
                diff.added_low_proc_skills.length === 0 &&
                Math.abs(diff.d_unique_score) < 300 && (
                  <div className="text-xs font-semibold text-[var(--text-muted)] py-3 text-center">
                    No major skill or unique proc divergence detected between #{diff.base_id} and #
                    {diff.target_id}.
                  </div>
                )}
            </div>
          </div>
        )}
      </section>
    </div>
  );
}
