import type { UmaStatusFlag } from "../../bindings";

interface SpreadMeter12Props {
  p10: number;
  mean: number;
  p90: number;
  statusFlag: UmaStatusFlag;
}

export function SpreadMeter12({ p10, mean, p90, statusFlag }: SpreadMeter12Props) {
  const minScale = 35_000;
  const step = 5_000; // 12 segments cover 35k -> 95k in-game scale

  const toIdx = (score: number) =>
    Math.max(0, Math.min(11, Math.floor((score - minScale) / step)));

  const lo = toIdx(p10);
  const hi = Math.max(lo, toIdx(p90));
  const mid = toIdx(mean);

  const [fillColor, meanColor] = (() => {
    switch (statusFlag) {
      case "underperforming":
        return ["#FDA4AF", "#E11D48"];
      case "volatile":
        return ["#FCD34D", "#D97706"];
      case "low_sample":
        return ["#CBD5E1", "#64748B"];
      default:
        return ["#86EFAC", "#16A34A"];
    }
  })();

  return (
    <div className="grid grid-cols-12 gap-1 w-full" aria-label="P10-P90 Spread Meter">
      {Array.from({ length: 12 }, (_, idx) => {
        const inRange = idx >= lo && idx <= hi;
        const isMean = idx === mid;
        return (
          <div
            key={idx}
            className="h-1.5 rounded-full transition-colors"
            style={{
              backgroundColor: isMean ? meanColor : inRange ? fillColor : "#E5ECE8",
            }}
          />
        );
      })}
    </div>
  );
}
