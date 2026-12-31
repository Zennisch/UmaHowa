import type { UmaDeepDiveDto } from "../../bindings";
import { BimodalBarsAndHistogram } from "../../components/charts/BimodalBarsAndHistogram";
import { StackedScoreBar } from "../../components/charts/StackedScoreBar";
import { AssetImage } from "../../components/layout/AssetImage";
import { aptitudeGrade, formatCompactPts, formatPts, formatSignedPts } from "../../lib/format";

interface ProfileAndTrendColumnProps {
  data: UmaDeepDiveDto;
}

function titleCaseDistance(distanceType: number): string {
  switch (distanceType) {
    case 1:
      return "Sprint";
    case 2:
      return "Mile";
    case 3:
      return "Medium";
    case 4:
      return "Long";
    case 5:
      return "Mile"; // Team Trials Dirt is always Mile distance
    default:
      return "Distance";
  }
}

function titleCaseStyle(style: number): string {
  switch (style) {
    case 1:
      return "Front";
    case 2:
      return "Pace";
    case 3:
      return "Late";
    case 4:
      return "End";
    default:
      return "Style";
  }
}

export function ProfileAndTrendColumn({ data }: ProfileAndTrendColumnProps) {
  const { profile, consistency, score_chart, observations, teammate_breakdown } = data;

  const stats = [
    { label: "SPD", val: profile.speed, color: "var(--stat-spd)", bg: "var(--stat-spd-bg)", border: "#BFDBFE" },
    { label: "STA", val: profile.stamina, color: "var(--stat-sta)", bg: "var(--stat-sta-bg)", border: "#FECDD3" },
    { label: "POW", val: profile.power, color: "var(--stat-pow)", bg: "var(--stat-pow-bg)", border: "#FDE68A" },
    { label: "GUTS", val: profile.guts, color: "var(--stat-guts)", bg: "var(--stat-guts-bg)", border: "#FBCFE8" },
    { label: "WIT", val: profile.wiz, color: "var(--stat-wit)", bg: "var(--stat-wit-bg)", border: "#BBF7D0" },
  ];

  // Aptitudes array: [0]=turf, [1]=dirt, [2]=short, [3]=mile, [4]=med, [5]=long, [6]=front, [7]=pace, [8]=late, [9]=end
  const isDirt = profile.distance_type === 5;
  const surfaceLabel = isDirt ? "Dirt" : "Turf";
  const surfaceGrade = aptitudeGrade(isDirt ? profile.aptitudes[1] : profile.aptitudes[0]);
  const distName = titleCaseDistance(profile.distance_type);
  const distGrade = aptitudeGrade(isDirt ? profile.aptitudes[3] : profile.aptitudes[1 + profile.distance_type]);
  const styleName = titleCaseStyle(profile.running_style);
  const styleGrade = aptitudeGrade(profile.aptitudes[5 + profile.running_style]);

  const maxBreakdown = Math.max(...teammate_breakdown.map((t) => t.total), 1);

  return (
    <div className="flex flex-col gap-3 min-h-0 overflow-y-auto pr-0.5">
      {/* 1. Profile Card (Figma 13:522 + 21:588 1-row compact stat pills) */}
      <section className="bg-white border border-[var(--border-soft)] rounded-2xl p-4 shadow-2xs shrink-0">
        <div className="flex items-center justify-between gap-2.5">
          <div className="flex items-center gap-3 min-w-0">
            <AssetImage
              kind="chara"
              id={profile.card_id}
              size={54}
              colorMain={profile.color_main}
              alt={profile.name}
              className="rounded-xl shrink-0"
            />
            <div className="min-w-0">
              <h2 className="font-num font-extrabold text-[18px] leading-tight text-[var(--text-primary)] truncate">
                {profile.name}
              </h2>
              <div className="text-xs font-bold text-[var(--text-secondary)] mt-0.5 whitespace-nowrap truncate">
                {profile.running_style_label}
                {profile.is_ace ? " · ACE" : ""} · {surfaceLabel} {surfaceGrade} · {distName}{" "}
                {distGrade} · {styleName} {styleGrade}
              </div>
            </div>
          </div>

          <span
            className={`px-2.5 py-1 rounded-full text-[11px] font-bold font-num shrink-0 ${
              profile.delta_vs_distance_avg >= 0
                ? "bg-[#EBF7EE] text-[#15803D]"
                : "bg-[#FFF1F2] text-[#E11D48]"
            }`}
          >
            {formatSignedPts(profile.delta_vs_distance_avg)} vs{" "}
            {isDirt ? "Dirt" : distName} Avg
          </span>
        </div>

        {/* 5 Compact 1-Row Stat Pills matching Figma 21:588 */}
        <div className="grid grid-cols-5 gap-1.5 mt-3">
          {stats.map((st) => (
            <div
              key={st.label}
              className="h-7 rounded-lg px-1.5 flex items-center justify-between gap-1 border"
              style={{
                backgroundColor: st.bg,
                borderColor: st.border,
              }}
            >
              <span
                className="px-1 py-0.5 rounded text-[9px] font-extrabold leading-none text-white shrink-0"
                style={{ backgroundColor: st.color }}
              >
                {st.label}
              </span>
              <span className="font-num font-extrabold text-[12.5px] text-[var(--text-primary)] leading-none">
                {formatPts(st.val)}
              </span>
            </div>
          ))}
        </div>
      </section>

      {/* 2. Score Trend & Consistency (Figma 13:556-13:607) */}
      <section className="bg-white border border-[var(--border-soft)] rounded-2xl p-4 shadow-2xs shrink-0">
        <div className="flex items-center justify-between mb-2.5">
          <h3 className="font-num font-extrabold text-[14px] text-[var(--text-primary)]">
            Score Trend &amp; Consistency ({profile.races_count} Races)
          </h3>
          <span
            className={`px-2.5 py-0.5 rounded-full text-[11px] font-bold ${
              consistency.swing_pct >= 25
                ? "bg-[#FFF1F2] text-[#E11D48]"
                : "bg-[#EBF7EE] text-[#15803D]"
            }`}
          >
            {consistency.swing_pct >= 25 ? "High Swing · " : ""}±{consistency.swing_pct.toFixed(1)}% Swing
          </span>
        </div>

        <div className="grid grid-cols-3 gap-2 mb-3">
          <div className="bg-[var(--bg-subtle)] rounded-xl px-3 py-2">
            <div className="text-[10px] font-bold text-[var(--text-muted)] uppercase">Floor (P10)</div>
            <div className="font-num font-extrabold text-[18px] text-[#E11D48] leading-tight mt-0.5">
              {formatPts(consistency.p10_score)}
            </div>
            <div className="text-[10px] font-semibold text-[var(--text-secondary)]">
              Bottom 10% floor
            </div>
          </div>

          <div className="bg-[var(--bg-subtle)] rounded-xl px-3 py-2">
            <div className="text-[10px] font-bold text-[var(--text-muted)] uppercase">Avg Adjusted</div>
            <div className="font-num font-extrabold text-[18px] text-[var(--text-primary)] leading-tight mt-0.5">
              {formatPts(consistency.mean_score)}
            </div>
            <div className="text-[10px] font-semibold text-[var(--text-secondary)]">
              Avg finish: #{consistency.avg_finish.toFixed(1)}
            </div>
          </div>

          <div className="bg-[var(--bg-subtle)] rounded-xl px-3 py-2">
            <div className="text-[10px] font-bold text-[var(--text-muted)] uppercase">Ceiling (P90)</div>
            <div className="font-num font-extrabold text-[18px] text-[#16A34A] leading-tight mt-0.5">
              {formatPts(consistency.p90_score)}
            </div>
            <div className="text-[10px] font-semibold text-[var(--text-secondary)]">
              {consistency.unique_procced_count > 0
                ? `Unique avg ${formatCompactPts(consistency.unique_procced_avg)}`
                : "Top 10% ceiling"}
            </div>
          </div>
        </div>

        <BimodalBarsAndHistogram chart={score_chart} consistency={consistency} />

        {/* Data Observations */}
        {observations.length > 0 && (
          <div className="mt-3 bg-[var(--bg-subtle)] border border-[var(--border-soft)] rounded-xl p-2.5 flex flex-col gap-1.5">
            {observations.map((obs, idx) => (
              <div key={idx} className="flex items-start gap-2 text-[11px]">
                <span
                  className={`px-1.5 py-0.5 rounded font-extrabold text-[10px] shrink-0 ${
                    obs.severity === "danger"
                      ? "bg-[#FFF1F2] text-[#E11D48] border border-[#FECDD3]"
                      : "bg-[#FFFBEB] text-[#B45309] border border-[#FDE68A]"
                  }`}
                >
                  {obs.badge}
                </span>
                <span className="font-semibold text-[var(--text-primary)] leading-snug">
                  {obs.text}
                </span>
              </div>
            ))}
          </div>
        )}
      </section>

      {/* 3. Score Breakdown vs Teammates */}
      <section className="bg-white border border-[var(--border-soft)] rounded-2xl p-4 shadow-2xs shrink-0">
        <div className="flex items-center justify-between mb-2">
          <h3 className="font-num font-extrabold text-[14px] text-[var(--text-primary)]">
            Score Breakdown vs Teammates
          </h3>
          <span className="text-[10px] font-bold text-[var(--text-muted)]">Fair 1v1 (No Ace Bias)</span>
        </div>

        <div className="flex items-center gap-3 text-[10px] font-bold text-[var(--text-secondary)] mb-2.5">
          <span className="inline-flex items-center gap-1">
            <span className="w-2 h-2 rounded-full bg-[var(--stat-guts)]" />
            Placement
          </span>
          <span className="inline-flex items-center gap-1">
            <span className="w-2 h-2 rounded-full bg-[var(--stat-spd)]" />
            Unique
          </span>
          <span className="inline-flex items-center gap-1">
            <span className="w-2 h-2 rounded-full bg-[var(--stat-pow)]" />
            Normal Skills
          </span>
          <span className="inline-flex items-center gap-1">
            <span className="w-2 h-2 rounded-full bg-[var(--stat-wit)]" />
            Positioning
          </span>
        </div>

        <div className="flex flex-col gap-2">
          {teammate_breakdown.map((row) => (
            <StackedScoreBar key={row.trained_chara_id} row={row} maxTotal={maxBreakdown} />
          ))}
        </div>
      </section>
    </div>
  );
}
