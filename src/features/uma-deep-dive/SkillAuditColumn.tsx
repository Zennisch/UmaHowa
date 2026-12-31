import type { PlaybookStyleFilter, UmaDeepDiveDto } from "../../bindings";
import { SkillHoverTrigger } from "../../components/skill/SkillHoverTooltip";
import { SkillThumbnail } from "../../components/skill/SkillThumbnail";

interface SkillAuditColumnProps {
  data: UmaDeepDiveDto;
  playbookFilter: PlaybookStyleFilter;
  onChangePlaybookFilter: (f: PlaybookStyleFilter) => void;
}

export function SkillAuditColumn({
  data,
  playbookFilter,
  onChangePlaybookFilter,
}: SkillAuditColumnProps) {
  const { profile, skill_audit, archetype_playbook } = data;

  return (
    <div className="flex flex-col gap-3 min-h-0">
      {/* Upper: Current Build Skill Audit */}
      <section className="flex-1 min-h-0 bg-white border border-[var(--border-soft)] rounded-2xl p-4 shadow-2xs flex flex-col">
        <div className="flex items-center justify-between mb-2.5 shrink-0">
          <h3 className="font-num font-extrabold text-[14px] text-[var(--text-primary)]">
            Current Build Skill Audit ({skill_audit.length})
          </h3>
          <span className="text-[11px] font-semibold text-[var(--text-muted)]">
            Hover any skill for DSL
          </span>
        </div>

        <div className="flex-1 min-h-0 overflow-y-auto flex flex-col gap-1.5 pr-1">
          {skill_audit.map((sk) => {
            const badgeStyle =
              sk.tier === "Dead" || sk.tier === "Unreliable"
                ? "bg-[#FFF1F2] text-[#E11D48] border-[#FECDD3]"
                : sk.tier === "Situational"
                  ? "bg-[#FFFBEB] text-[#B45309] border-[#FDE68A]"
                  : "bg-[#EBF7EE] text-[#15803D] border-[#BBF7D0]";

            return (
              <SkillHoverTrigger key={sk.skill_id} skillId={sk.skill_id}>
                <div className="rounded-xl border border-[var(--border-soft)] hover:border-[#9EB5A7] bg-[var(--bg-subtle)]/50 hover:bg-white px-2.5 py-2 flex items-center justify-between gap-2 transition-colors cursor-default">
                  <div className="flex items-center gap-2.5 min-w-0">
                    <SkillThumbnail iconId={sk.icon_id} rarity={sk.rarity} size={32} />
                    <div className="min-w-0">
                      <div className="font-bold text-[13px] text-[var(--text-primary)] truncate">
                        {sk.name}
                      </div>
                      <div className="text-[11px] font-semibold text-[var(--text-muted)]">
                        {sk.procced_count} / {sk.total_races} races ·{" "}
                        {sk.avg_trigger_phase === "Never"
                          ? "0 Procs"
                          : `Most active in ${sk.avg_trigger_phase}`}
                      </div>
                    </div>
                  </div>

                  {/* Single % number per row on the right badge */}
                  <span
                    className={`px-2 py-1 rounded-lg border text-[11px] font-extrabold font-num shrink-0 ${badgeStyle}`}
                  >
                    {sk.proc_rate.toFixed(1)}% · {sk.tier}
                  </span>
                </div>
              </SkillHoverTrigger>
            );
          })}
        </div>
      </section>

      {/* Lower: Archetype Skill Playbook */}
      <section className="flex-1 min-h-0 bg-white border border-[var(--border-soft)] rounded-2xl p-4 shadow-2xs flex flex-col">
        <div className="flex items-center justify-between gap-2 mb-2.5 shrink-0">
          <h3 className="font-num font-extrabold text-[14px] text-[var(--text-primary)] truncate">
            Archetype Playbook ({profile.distance_label} · {profile.running_style_label})
          </h3>
          <div className="inline-flex rounded-lg bg-[var(--bg-subtle)] p-0.5 border border-[var(--border-soft)] text-[10px] font-bold shrink-0">
            {(
              [
                { id: "all", label: "All" },
                { id: "solo_only", label: "Solo" },
                { id: "multi_style_only", label: "Multi" },
              ] as const
            ).map((opt) => (
              <button
                key={opt.id}
                type="button"
                onClick={() => onChangePlaybookFilter(opt.id)}
                className={`px-2 py-0.5 rounded cursor-pointer ${
                  playbookFilter === opt.id
                    ? "bg-white text-[var(--text-primary)] shadow-2xs"
                    : "text-[var(--text-muted)]"
                }`}
              >
                {opt.label}
              </button>
            ))}
          </div>
        </div>

        <div className="flex-1 min-h-0 overflow-y-auto flex flex-col gap-1.5 pr-1">
          {archetype_playbook.map((row) => (
            <SkillHoverTrigger key={row.skill_id} skillId={row.skill_id}>
              <div className="rounded-xl border border-[var(--border-soft)] hover:border-[#9EB5A7] bg-[var(--bg-subtle)]/40 hover:bg-white px-2.5 py-2 flex items-center justify-between gap-2 transition-colors cursor-default">
                <div className="flex items-center gap-2.5 min-w-0">
                  <SkillThumbnail iconId={row.icon_id} rarity={row.rarity} size={30} />
                  <div className="min-w-0">
                    <div className="flex items-center gap-1.5">
                      <span className="font-bold text-[12.5px] text-[var(--text-primary)] truncate">
                        {row.name}
                      </span>
                      {row.currently_equipped && (
                        <span className="px-1.5 py-0.2 rounded bg-[#DBEAFE] text-[#2563EB] text-[9.5px] font-extrabold shrink-0">
                          Equipped
                        </span>
                      )}
                    </div>
                    <div className="text-[11px] font-semibold text-[var(--text-muted)]">
                      {row.procced_count} / {row.total_races} races · {row.distinct_umas_count} Uma
                      {row.distinct_umas_count > 1 ? "s" : ""}
                    </div>
                  </div>
                </div>

                <span className="px-2 py-1 rounded-lg bg-[var(--bg-subtle)] border border-[var(--border-soft)] text-[11px] font-extrabold font-num text-[var(--text-primary)] shrink-0">
                  {row.proc_rate.toFixed(1)}%
                </span>
              </div>
            </SkillHoverTrigger>
          ))}
        </div>
      </section>
    </div>
  );
}
