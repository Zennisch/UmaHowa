import { useState, useRef, type ReactNode } from "react";
import {
  autoUpdate,
  flip,
  FloatingPortal,
  offset,
  safePolygon,
  shift,
  useDismiss,
  useFloating,
  useHover,
  useInteractions,
} from "@floating-ui/react";
import { useConditionMode } from "../../hooks/useConditionMode";
import { useSkillHover } from "../../hooks/useTeamTrials";
import { rarityColors } from "../../lib/format";
import { SkillThumbnail } from "./SkillThumbnail";

interface SkillHoverTriggerProps {
  skillId: number;
  children: ReactNode;
}

export function SkillHoverTrigger({ skillId, children }: SkillHoverTriggerProps) {
  const [open, setOpen] = useState(false);
  const { mode, setMode } = useConditionMode();
  const triggerRef = useRef<HTMLDivElement | null>(null);

  const { refs, floatingStyles, context } = useFloating({
    open,
    onOpenChange: setOpen,
    placement: "right-start",
    middleware: [offset(10), flip({ padding: 12 }), shift({ padding: 12 })],
    whileElementsMounted: autoUpdate,
  });

  const hover = useHover(context, {
    delay: { open: 140, close: 100 },
    handleClose: safePolygon({ buffer: 4 }),
  });
  const dismiss = useDismiss(context);
  const { getReferenceProps, getFloatingProps } = useInteractions([hover, dismiss]);

  const { data: skill, isLoading } = useSkillHover(skillId, open);

  return (
    <>
      <div
        ref={(node) => {
          triggerRef.current = node;
          refs.setReference(node);
        }}
        {...getReferenceProps()}
        className="w-full"
      >
        {children}
      </div>

      {open && (
        <FloatingPortal>
          <div
            ref={refs.setFloating}
            style={floatingStyles}
            {...getFloatingProps()}
            className="z-50 w-[372px] max-h-[82vh] overflow-y-auto bg-white rounded-2xl border border-[var(--border-soft)] shadow-xl p-4 text-[var(--text-primary)]"
          >
            {isLoading || !skill ? (
              <div className="py-6 text-center text-xs font-bold text-[var(--text-muted)]">
                Loading skill details...
              </div>
            ) : (
              <div className="flex flex-col gap-3">
                {/* Header */}
                {(() => {
                  const pal = rarityColors(skill.rarity);
                  return (
                    <div className="flex items-start gap-2.5">
                      <SkillThumbnail iconId={skill.icon_id} rarity={skill.rarity} size={40} />
                      <div className="min-w-0 flex-1">
                        <div className="font-num font-extrabold text-[15px] leading-snug text-[var(--text-primary)]">
                          {skill.name}
                        </div>
                        <div className="flex flex-wrap items-center gap-1 mt-1">
                          <span
                            className="px-1.5 py-0.5 rounded text-[10px] font-extrabold"
                            style={{ backgroundColor: pal.bg, color: pal.text }}
                          >
                            {skill.inherited ? "INHERITED" : pal.label}
                          </span>
                          <span className="px-1.5 py-0.5 rounded text-[10px] font-bold bg-[var(--bg-subtle)] text-[var(--text-secondary)]">
                            {skill.activation === "guaranteed" ? "GUARANTEED" : "WIT CHECK"}
                          </span>
                          {skill.cost !== null && skill.cost > 0 && (
                            <span className="px-1.5 py-0.5 rounded text-[10px] font-bold font-num bg-[var(--bg-subtle)] text-[var(--text-secondary)]">
                              {skill.cost} SP
                            </span>
                          )}
                          {skill.unreleased_en && (
                            <span className="px-1.5 py-0.5 rounded text-[10px] font-extrabold bg-[#FEF3C7] text-[#B45309]">
                              JP · UNRELEASED EN
                            </span>
                          )}
                        </div>
                        {skill.evolved_from_name && (
                          <div className="text-[11px] font-bold text-[#EC4899] mt-1">
                            Evolved from: {skill.evolved_from_name}
                          </div>
                        )}
                      </div>
                    </div>
                  );
                })()}

                {/* Single Description */}
                {skill.desc && (
                  <p className="text-xs text-[var(--text-secondary)] leading-relaxed m-0">
                    {skill.desc}
                  </p>
                )}

                {/* Adaptive Triggers */}
                {skill.triggers.length <= 1 ? (
                  skill.triggers[0] && (
                    <>
                      {/* EFFECTS Block */}
                      <div className="flex flex-col gap-1.5">
                        <div className="flex items-center justify-between text-[10px] font-extrabold tracking-wider text-[var(--text-muted)] uppercase">
                          <span>Effects</span>
                          <span>
                            {skill.triggers[0].duration_sec !== null
                              ? `Base Duration: ${skill.triggers[0].duration_sec.toFixed(1)}s`
                              : "Passive"}
                          </span>
                        </div>
                        {skill.triggers[0].effects.map((eff, idx) => (
                          <EffectPill key={idx} eff={eff} />
                        ))}
                      </div>

                      {/* CONDITIONS Block */}
                      <div className="flex flex-col gap-1.5">
                        <div className="flex items-center justify-between">
                          <span className="text-[10px] font-extrabold tracking-wider text-[var(--text-muted)] uppercase">
                            Conditions (12-Runner TT)
                          </span>
                          <ModeSwitch mode={mode} onChange={setMode} />
                        </div>

                        {mode === "natural" ? (
                          <NaturalConditionView
                            pre={skill.triggers[0].precondition_natural}
                            cond={skill.triggers[0].condition_natural}
                          />
                        ) : (
                          <RawConditionView
                            pre={skill.triggers[0].precondition_raw}
                            cond={skill.triggers[0].condition_raw}
                          />
                        )}
                      </div>
                    </>
                  )
                ) : (
                  <div className="flex flex-col gap-2">
                    <div className="flex items-center justify-between">
                      <span className="text-[10px] font-extrabold tracking-wider text-[var(--text-muted)] uppercase">
                        Triggers ({skill.triggers.length})
                      </span>
                      <ModeSwitch mode={mode} onChange={setMode} />
                    </div>

                    {skill.triggers.map((tr) => (
                      <div
                        key={tr.index}
                        className="rounded-xl bg-[var(--bg-subtle)] border border-[var(--border-soft)] p-2.5 flex flex-col gap-2"
                      >
                        <div className="flex items-center justify-between text-[10px] font-extrabold text-[var(--text-secondary)]">
                          <span>TRIGGER {tr.index}</span>
                          <span>
                            {tr.duration_sec !== null
                              ? `Base Duration: ${tr.duration_sec.toFixed(1)}s`
                              : "Passive"}
                          </span>
                        </div>
                        {mode === "natural" ? (
                          <NaturalConditionView
                            pre={tr.precondition_natural}
                            cond={tr.condition_natural}
                          />
                        ) : (
                          <RawConditionView
                            pre={tr.precondition_raw}
                            cond={tr.condition_raw}
                            inTriggerBox
                          />
                        )}
                        <div className="flex flex-col gap-1">
                          {tr.effects.map((eff, idx) => (
                            <EffectPill key={idx} eff={eff} />
                          ))}
                        </div>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            )}
          </div>
        </FloatingPortal>
      )}
    </>
  );
}

function ModeSwitch({
  mode,
  onChange,
}: {
  mode: "natural" | "raw";
  onChange: (m: "natural" | "raw") => void;
}) {
  return (
    <div className="inline-flex rounded-md bg-[var(--bg-subtle)] p-0.5 border border-[var(--border-soft)] text-[10px] font-bold">
      <button
        type="button"
        onClick={() => onChange("natural")}
        className={`px-2 py-0.5 rounded cursor-pointer ${
          mode === "natural"
            ? "bg-white text-[var(--text-primary)] shadow-2xs"
            : "text-[var(--text-muted)]"
        }`}
      >
        Natural
      </button>
      <button
        type="button"
        onClick={() => onChange("raw")}
        className={`px-2 py-0.5 rounded cursor-pointer ${
          mode === "raw"
            ? "bg-white text-[var(--text-primary)] shadow-2xs"
            : "text-[var(--text-muted)]"
        }`}
      >
        Raw
      </button>
    </div>
  );
}

function EffectPill({
  eff,
}: {
  eff: {
    label: string;
    formatted_value: string;
    kind: string;
    target_label: string | null;
    value_scale_label: string | null;
    is_debuff: boolean;
  };
}) {
  const bg = eff.is_debuff
    ? "bg-[#FFF1F2] border-[#FECDD3] text-[#E11D48]"
    : eff.kind === "heal"
      ? "bg-[#EFF6FF] border-[#BFDBFE] text-[#2563EB]"
      : "bg-[#EBF7EE] border-[#BBF7D0] text-[#15803D]";

  return (
    <div className={`rounded-lg border px-2.5 py-1.5 flex items-center justify-between gap-2 text-xs ${bg}`}>
      <div className="flex items-center gap-1.5 flex-wrap min-w-0">
        <span className="font-bold">{eff.label}</span>
        {eff.kind === "heal" && (
          <span className="px-1.5 py-0.5 rounded bg-white/80 text-[10px] font-extrabold">
            Instant
          </span>
        )}
        {eff.target_label && (
          <span className="px-1.5 py-0.5 rounded bg-white/80 text-[10px] font-extrabold">
            {eff.target_label}
          </span>
        )}
        {eff.value_scale_label && (
          <span className="px-1.5 py-0.5 rounded bg-[#FEF3C7] text-[#B45309] text-[10px] font-extrabold">
            {eff.value_scale_label}
          </span>
        )}
      </div>
      <span className="font-num font-extrabold shrink-0">{eff.formatted_value}</span>
    </div>
  );
}

function NaturalConditionView({ pre, cond }: { pre: string[][]; cond: string[][] }) {
  return (
    <div className="flex flex-col gap-1.5">
      {pre.length > 0 && (
        <div className="flex flex-col gap-1">
          <span className="text-[10px] font-bold text-[var(--text-muted)]">PRECONDITION</span>
          <div className="flex flex-wrap gap-1">
            {pre.flat().map((c, i) => (
              <span
                key={i}
                className="px-2 py-0.5 rounded-md bg-white border border-[var(--border-soft)] text-[11px] font-semibold text-[var(--text-primary)]"
              >
                {c}
              </span>
            ))}
          </div>
        </div>
      )}
      {cond.map((branch, bIdx) => (
        <div key={bIdx} className="flex flex-col gap-1">
          {cond.length > 1 && (
            <span className="text-[10px] font-extrabold text-[#2563EB]">
              {bIdx === 0 ? "EITHER" : "OR"}
            </span>
          )}
          <div className="flex flex-wrap gap-1">
            {branch.map((c, i) => (
              <span
                key={i}
                className="px-2 py-0.5 rounded-md bg-white border border-[var(--border-soft)] text-[11px] font-semibold text-[var(--text-primary)]"
              >
                {c}
              </span>
            ))}
          </div>
        </div>
      ))}
    </div>
  );
}

function formatRawClauseWithTtHint(clause: string): string {
  const m = clause.match(/^order_rate\s*(==|!=|>=|<=|>|<)\s*(\d+)$/);
  if (!m) return clause;
  const [, op, numStr] = m;
  const rate = Number(numStr);
  const rankMin = Math.max(1, Math.min(12, Math.ceil((rate * 12) / 100)));
  const rankMax = Math.max(1, Math.min(12, Math.floor((rate * 12) / 100)));
  const hint =
    op === ">=" || op === ">"
      ? `TT: Rank ${op} ${rankMin}`
      : op === "<=" || op === "<"
        ? `TT: Rank ${op} ${rankMax}`
        : `TT: Rank ${op} ${rankMin}`;
  return `${clause} (${hint})`;
}

function splitRawDslLines(raw: string): string[] {
  const trimmed = raw.trim();
  if (!trimmed) return ["always"];
  const branches = trimmed.split("@").map((b) => b.trim()).filter(Boolean);
  const lines: string[] = [];
  branches.forEach((branch, bIdx) => {
    if (bIdx > 0) lines.push("@");
    const clauses = branch.split("&").map((c) => c.trim()).filter(Boolean);
    clauses.forEach((clause, cIdx) => {
      const formatted = formatRawClauseWithTtHint(clause);
      lines.push(cIdx === 0 ? formatted : `&${formatted}`);
    });
  });
  return lines;
}

function RawConditionView({
  pre,
  cond,
  inTriggerBox = false,
}: {
  pre: string | null;
  cond: string;
  inTriggerBox?: boolean;
}) {
  const preLines = pre ? splitRawDslLines(pre) : [];
  const condLines = splitRawDslLines(cond);
  const boxBg = inTriggerBox ? "bg-white" : "bg-[#EEF3F0]";

  return (
    <div className="flex flex-col gap-1.5">
      {preLines.length > 0 && (
        <div className="flex flex-col gap-1">
          <span className="text-[10px] font-bold text-[var(--text-muted)]">PRECONDITION</span>
          <div
            className={`rounded-lg ${boxBg} border border-[var(--border-soft)] text-[#1E293B] px-2.5 py-2 text-[11px] font-mono-dsl leading-relaxed flex flex-col gap-0.5`}
          >
            {preLines.map((line, i) => (
              <div key={i} className={line === "@" ? "text-[#2563EB] font-bold" : ""}>
                {line}
              </div>
            ))}
          </div>
        </div>
      )}
      <div
        className={`rounded-lg ${boxBg} border border-[var(--border-soft)] text-[#1E293B] px-2.5 py-2 text-[11px] font-mono-dsl leading-relaxed flex flex-col gap-0.5`}
      >
        {condLines.map((line, i) => (
          <div key={i} className={line === "@" ? "text-[#2563EB] font-bold" : ""}>
            {line}
          </div>
        ))}
      </div>
    </div>
  );
}
