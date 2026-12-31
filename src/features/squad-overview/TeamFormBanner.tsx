import type { SquadOverviewDto } from "../../bindings";
import { formatCompactPts, formatPts, formatSignedPts } from "../../lib/format";
import { RangeCapsuleStrip } from "../../components/charts/RangeCapsuleStrip";

interface TeamFormBannerProps {
  overview: SquadOverviewDto;
}

export function TeamFormBanner({ overview }: TeamFormBannerProps) {
  const { banner, window } = overview;

  const windowTitle =
    window.kind === "current_lineup"
      ? `CURRENT LINEUP EPOCH (${banner.total_matches} RACES)`
      : window.kind === "last_n"
        ? `LAST ${window.count} RACES (${banner.total_matches} SHOWN)`
        : `ALL-TIME HISTORY (${banner.total_matches} RACES)`;

  const swingPct =
    banner.avg_adjusted_score > 0
      ? (((banner.p90_score - banner.p10_score) / (2 * banner.avg_adjusted_score)) * 100).toFixed(1)
      : "0.0";

  return (
    <section className="h-[114px] bg-white border border-[var(--border-soft)] rounded-2xl px-6 py-4 flex items-center justify-between gap-6 shadow-2xs shrink-0">
      {/* Left Summary */}
      <div className="min-w-0">
        <div className="text-[11px] font-bold tracking-wider text-[var(--text-muted)] uppercase">
          {windowTitle} · NORMALIZED FOR OPPONENT, ACE &amp; PARFAIT
        </div>
        <div className="flex items-baseline gap-3 mt-1">
          <span className="font-num font-extrabold text-[32px] leading-none text-[var(--text-primary)]">
            {formatPts(banner.avg_adjusted_score)}
          </span>
          <span className="text-sm font-bold text-[var(--text-secondary)]">avg adj pts</span>
          {banner.delta_vs_prev_window !== null && (
            <span
              className={`px-2.5 py-0.5 rounded-full text-xs font-bold ${
                banner.delta_vs_prev_window >= 0
                  ? "bg-[#EBF7EE] text-[#15803D]"
                  : "bg-[#FFF1F2] text-[#E11D48]"
              }`}
            >
              {formatSignedPts(banner.delta_vs_prev_window)} vs prior half ·{" "}
              {banner.delta_vs_prev_window >= 0 ? "Trending Up" : "Trending Down"}
            </span>
          )}
        </div>
        <div className="text-xs font-semibold text-[var(--text-secondary)] mt-1.5">
          P10–P90 Band:{" "}
          <span className="font-num font-bold text-[var(--text-primary)]">
            {formatCompactPts(banner.p10_score)} – {formatCompactPts(banner.p90_score)}
          </span>{" "}
          (±{swingPct}% team swing)
          {banner.parfait_matches > 0 && (
            <span className="ml-2 text-[#9333EA]">
              · {banner.parfait_matches} Parfait run{banner.parfait_matches > 1 ? "s" : ""} separated
            </span>
          )}
        </div>
      </div>

      {/* Right Strip & Legend */}
      <div className="w-[620px] shrink-0 flex flex-col justify-between h-full">
        <div className="flex items-center justify-end gap-4 text-[11px] font-semibold text-[var(--text-secondary)]">
          {banner.series.mode === "individual" ? (
            <>
              <span className="inline-flex items-center gap-1.5">
                <span className="w-2 h-2 rounded-full bg-[var(--run-highroll)]" />
                High Roll (&gt;P90)
              </span>
              <span className="inline-flex items-center gap-1.5">
                <span className="w-2 h-2 rounded-full bg-[var(--run-normal)]" />
                In P10–P90 Band
              </span>
              <span className="inline-flex items-center gap-1.5">
                <span className="w-2 h-2 rounded-full bg-[var(--run-bust)]" />
                Bust (&lt;P10)
              </span>
              <span className="inline-flex items-center gap-1.5">
                <span className="w-2 h-2 rounded-full bg-[var(--run-parfait)]" />
                Parfait Boosted
              </span>
            </>
          ) : (
            <>
              <span className="inline-flex items-center gap-1.5">
                <span className="w-2.5 h-1.5 rounded-full bg-[#BBF7D0]" />
                P10–P90 Range
              </span>
              <span className="inline-flex items-center gap-1.5">
                <span className="w-3 h-0.5 bg-[#15803D]" />
                Mean Trend
              </span>
              <span className="inline-flex items-center gap-1.5">
                <span className="w-2 h-2 rounded-full border border-[var(--run-parfait)]" />
                Has Parfait
              </span>
            </>
          )}
        </div>

        <RangeCapsuleStrip
          series={banner.series}
          teamAvg={banner.avg_adjusted_score}
          teamP10={banner.p10_score}
          teamP90={banner.p90_score}
        />
      </div>
    </section>
  );
}
