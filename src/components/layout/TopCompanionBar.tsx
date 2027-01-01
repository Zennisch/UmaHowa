import { RefreshCw, Settings } from "lucide-react";
import type { SampleWindow } from "../../bindings";
import { useHowaStatus } from "../../features/settings/useSettingsQueries";

interface TopCompanionBarProps {
  window: SampleWindow;
  onChangeWindow: (w: SampleWindow) => void;
  focusIssues: boolean;
  onToggleFocusIssues: () => void;
  issueCount: number;
  totalMatches: number;
  currentLineupCount: number;
  onRescan: () => void;
  isRescanning: boolean;
  onOpenSettings: () => void;
}

export function TopCompanionBar({
  window,
  onChangeWindow,
  focusIssues,
  onToggleFocusIssues,
  issueCount,
  totalMatches,
  currentLineupCount,
  onRescan,
  isRescanning,
  onOpenSettings,
}: TopCompanionBarProps) {
  const { data: howaStatus } = useHowaStatus();

  const howaPill = (() => {
    if (!howaStatus) {
      return {
        label: "Howa · Checking",
        dot: "#94A3B8",
        cls: "bg-[var(--bg-subtle)] border-[var(--border-soft)] text-[var(--text-secondary)]",
      };
    }
    if (howaStatus.install_state === "installed") {
      if (howaStatus.runtime_state === "degraded") {
        return {
          label: `Howa v${howaStatus.installed_version ?? "0.1.0"} · Degraded`,
          dot: "#D97706",
          cls: "bg-[#FFFBEB] border-[#FDE68A] text-[#92400E]",
        };
      }
      return {
        label: `Howa v${howaStatus.installed_version ?? "0.1.0"}`,
        dot: "#158045",
        cls: "bg-[#EBF7EE] border-[#BBF7D0] text-[#115E36]",
      };
    }
    if (howaStatus.install_state === "third_party_blocked") {
      return {
        label: "Howa · Blocked",
        dot: "#BE123C",
        cls: "bg-[#FFF1F2] border-[#FECDD3] text-[#BE123C]",
      };
    }
    return {
      label: "Setup Howa",
      dot: "#94A3B8",
      cls: "bg-white border-[var(--border-soft)] text-[var(--text-secondary)]",
    };
  })();
  const isSelected = (kind: SampleWindow["kind"], count?: number) => {
    if (window.kind !== kind) return false;
    if (kind === "last_n") return window.kind === "last_n" && window.count === count;
    return true;
  };

  return (
    <header className="h-[52px] bg-white border border-[var(--border-soft)] rounded-2xl px-4 flex items-center justify-between shadow-2xs shrink-0">
      {/* Left: Brand & Module Pills */}
      <div className="flex items-center gap-2.5">
        <div className="flex items-center gap-2 pr-2">
          <div className="w-7 h-7 rounded-lg bg-[#EBF7EE] border border-[#BBF7D0] flex items-center justify-center">
            <span className="font-num font-black text-[#16A34A] text-sm">U</span>
          </div>
          <span className="font-num font-extrabold text-[17px] tracking-tight text-[var(--text-primary)]">
            UmaHowa
          </span>
        </div>

        <button
          type="button"
          className="h-8 px-3.5 rounded-full bg-[#22A85A] text-white text-xs font-bold shadow-xs"
        >
          Team Trials
        </button>
        <button
          type="button"
          disabled
          title="Coming in Phase 4 (TP/RP Stamina Tracker)"
          className="h-8 px-3.5 rounded-full bg-[var(--bg-subtle)] text-[var(--text-muted)] border border-[var(--border-soft)] text-xs font-semibold opacity-75 cursor-not-allowed"
        >
          TP / RP · Phase 4
        </button>
        <button
          type="button"
          disabled
          title="Coming in Phase 4 (Uma Roster & Spark Analyzer)"
          className="h-8 px-3.5 rounded-full bg-[var(--bg-subtle)] text-[var(--text-muted)] border border-[var(--border-soft)] text-xs font-semibold opacity-75 cursor-not-allowed"
        >
          Uma Roster · Phase 4
        </button>
      </div>

      {/* Right: Sample Window, Focus Issues, Rescan, Howa Pill */}
      <div className="flex items-center gap-2.5">
        <div className="flex items-center bg-[var(--bg-subtle)] border border-[var(--border-soft)] rounded-xl p-1 gap-0.5">
          <button
            type="button"
            onClick={() => onChangeWindow({ kind: "current_lineup" })}
            className={`h-6 px-2.5 rounded-lg text-xs font-bold transition-colors ${
              isSelected("current_lineup")
                ? "bg-white text-[var(--text-primary)] shadow-2xs"
                : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            }`}
          >
            Current Lineup{currentLineupCount > 0 ? ` (${currentLineupCount})` : ""}
          </button>
          <button
            type="button"
            onClick={() => onChangeWindow({ kind: "last_n", count: 50 })}
            className={`h-6 px-2.5 rounded-lg text-xs font-bold transition-colors ${
              isSelected("last_n", 50)
                ? "bg-white text-[var(--text-primary)] shadow-2xs"
                : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            }`}
          >
            Last 50
          </button>
          <button
            type="button"
            onClick={() => onChangeWindow({ kind: "last_n", count: 100 })}
            className={`h-6 px-2.5 rounded-lg text-xs font-bold transition-colors ${
              isSelected("last_n", 100)
                ? "bg-white text-[var(--text-primary)] shadow-2xs"
                : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            }`}
          >
            Last 100
          </button>
          <button
            type="button"
            onClick={() => onChangeWindow({ kind: "all_time" })}
            className={`h-6 px-2.5 rounded-lg text-xs font-bold transition-colors ${
              isSelected("all_time")
                ? "bg-white text-[var(--text-primary)] shadow-2xs"
                : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            }`}
          >
            All{totalMatches > 0 ? ` (${totalMatches})` : ""}
          </button>
        </div>

        <button
          type="button"
          onClick={onToggleFocusIssues}
          className={`h-8 px-3 rounded-full text-xs font-bold border inline-flex items-center gap-1.5 transition-colors ${
            focusIssues
              ? "bg-[#FFF1F2] text-[#E11D48] border-[#FECDD3]"
              : "bg-white text-[var(--text-secondary)] border-[var(--border-soft)] hover:bg-[var(--bg-subtle)]"
          }`}
        >
          <span
            className="w-2 h-2 rounded-full"
            style={{ backgroundColor: issueCount > 0 ? "#E11D48" : "#22A85A" }}
          />
          Focus Issues ({issueCount})
        </button>

        <button
          type="button"
          onClick={onRescan}
          disabled={isRescanning}
          title="Rescan captures folder"
          className="h-8 w-8 rounded-full bg-[var(--bg-subtle)] border border-[var(--border-soft)] flex items-center justify-center text-[var(--text-secondary)] hover:text-[var(--text-primary)] hover:bg-white transition-colors"
        >
          <RefreshCw className={`w-3.5 h-3.5 ${isRescanning ? "animate-spin" : ""}`} />
        </button>

        <button
          type="button"
          onClick={onOpenSettings}
          title="Open Settings & Howa Manager"
          className={`h-8 px-3 rounded-full border text-xs font-bold inline-flex items-center gap-1.5 cursor-pointer hover:brightness-97 transition-all ${howaPill.cls}`}
        >
          <span
            className="w-2 h-2 rounded-full shrink-0"
            style={{ backgroundColor: howaPill.dot }}
          />
          <span>{howaPill.label}</span>
          <Settings className="w-3.5 h-3.5 opacity-75 ml-0.5" />
        </button>
      </div>
    </header>
  );
}
