import type { UmaDeepDiveDto } from "../../bindings";
import { BimodalBarsAndHistogram } from "../../components/charts/BimodalBarsAndHistogram";
import { StackedScoreBar } from "../../components/charts/StackedScoreBar";
import { AssetImage } from "../../components/layout/AssetImage";
import { aptitudeGrade, formatPts, formatSignedPts } from "../../lib/format";

interface ProfileAndTrendColumnProps {
  data: UmaDeepDiveDto;
}

export function ProfileAndTrendColumn({ data }: ProfileAndTrendColumnProps) {
  const { profile, consistency, score_chart, observations, teammate_breakdown } = data;

  const stats = [
    { label: "SPD", val: profile.speed, color: "var(--stat-spd)", bg: "var(--stat-spd-bg)" },
    { label: "STA", val: profile.stamina, color: "var(--stat-sta)", bg: "var(--stat-sta-bg)" },
    { label: "POW", val: profile.power, color: "var(--stat-pow)", bg: "var(--stat-pow-bg)" },
    { label: "GUTS", val: profile.guts, color: "var(--stat-guts)", bg: "var(--stat-guts-bg)" },
    { label: "WIT", val: profile.wiz, color: "var(--stat-wit)", bg: "var(--stat-wit-bg)" },
  ];

  // Aptitudes array: [0]=turf, [1]=dirt, [2]=short, [3]=mile, [4]=med, [5]=long, [6]=front, [7]=pace, [8]=late, [9]=end
  const surfaceGrade =
    profile.distance_type === 5 ? aptitudeGrade(profile.aptitudes[1]) : aptitudeGrade(profile.aptitudes[0]);
  const distGrade = aptitudeGrade(profile.aptitudes[1 + profile.distance_type]);
  const styleGrade = aptitudeGrade(profile.aptitudes[5 + profile.running_style]);

  const maxBreakdown = Math.max(...teammate_breakdown.map((t) => t.total), 1);

  return (
    <div className="flex flex-col gap-3 min-h-0 overflow-y-auto pr-0.5">
      {/* 1. Profile Card */}
      <section className="bg-white border border-[var(--border-soft)] rounded-2xl p-4 shadow-2xs shrink-0">
        <div className="flex items-start justify-between gap-3">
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
              <div className="text-xs font-bold text-[var(--text-secondary)] mt-0.5">
                {profile.running_style_label}
                {profile.is_ace ? " · ACE" : ""} ·{" "}
                {profile.distance_type === 5 ? `Dirt ${surfaceGrade}` : `Turf ${surfaceGrade}`} ·{" "}
                {profile.distance_label} {distGrade} · Style {styleGrade}
              </div>
            </div>
          </div>

          <span
            className={`px-2.5 py-1 rounded-full text-xs font-bold font-num shrink-0 ${
              profile.delta_vs_distance_avg >= 0
                ? "bg-[#EBF7EE] text-[#15803D]"
                : "bg-[#FFF1F2] text-[#E11D48]"
            }`}
          >
            {formatSignedPts(profile.delta_vs_distance_avg)} vs {profile.distance_label} Avg
          </span>
        </div>

        {/* 5 Stat Pills */}
        <div className="grid grid-cols-5 gap-2 mt-3">
          {stats.map((st) => (
            <div
              key={st.label}
              className="rounded-xl px-2 py-1.5 flex flex-col items-center border"
              style={{
                backgroundColor: st.bg,
                borderColor: `${st.color}30`,
              }}
            >
              <span className="text-[10px] font-extrabold tracking-wider" style={{ color: st.color }}>
                {st.label}
              </span>
              <span className="font-num font-extrabold text-[15px] text-[var(--text-primary)] leading-tight">
                {st.val}
              </span>
            </div>
          ))}
        </div>
      </section>

      {/* 2. Score Trend & Consistency */}
      <section className="bg-white border border-[var(--border-soft)] rounded-2xl p-4 shadow-2xs shrink-0">
        <div className="flex items-center justify-between mb-2.5">
          <h3 className="font-num font-extrabold text-[14px] text-[var(--text-primary)]">
            Score Trend &amp; Consistency ({profile.races_count} Races)
          </h3>
          <span
            className={`px-2 py-0.5 rounded-full text-[11px] font-bold ${
              consistency.swing_pct >= 25
                ? "bg-[#FFF1F2] text-[#E11D48]"
                : "bg-[#EBF7EE] text-[#15803D]"
            }`}
          >
            ±{consistency.swing_pct.toFixed(1)}% Swing
          </span>
        </div>

        <div className="grid grid-cols-3 gap-2 mb-3">
          <div className="bg-[var(--bg-subtle)] rounded-xl px-3 py-2">
            <div className="text-[10px] font-bold text-[var(--text-muted)] uppercase">Floor (P10)</div>
            <div className="font-num font-extrabold text-[18px] text-[#E11D48] leading-tight mt-0.5">
              {formatPts(consistency.p10_score)}
            </div>
            <div className="text-[10px] font-semibold text-[var(--text-secondary)]">
              Unique missed: {consistency.unique_missed_count}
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
              Unique procced: {consistency.unique_procced_count}
            </div>
          </div>
        </div>

        <BimodalBarsAndHistogram chart={score_chart} />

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
          <span className="text-[10px] font-bold text-[var(--text-muted)]">Fair 1v1 (No Ace ×1.1)</span>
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
