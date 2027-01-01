import { useState } from "react";
import { RefreshCw } from "lucide-react";
import { useConditionMode } from "../../hooks/useConditionMode";
import {
  useAppSettings,
  useSyncCatalogNow,
  useUpdateAppSettings,
} from "./useSettingsQueries";

function formatSyncTime(iso: string): string {
  if (!iso) return "Baseline bundled";
  const parsed = new Date(iso);
  if (Number.isNaN(parsed.getTime())) return iso;
  return parsed.toLocaleString("en-US", {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
    hour12: false,
  });
}

export function PreferencesTab() {
  const { mode, setMode } = useConditionMode();
  const { data: settings } = useAppSettings();
  const updateSettings = useUpdateAppSettings();
  const syncCatalog = useSyncCatalogNow();
  const [syncMessage, setSyncMessage] = useState<{
    kind: "success" | "error";
    text: string;
  } | null>(null);

  const closeBehavior = settings?.close_behavior === "quit" ? "quit" : "tray";

  const handleCloseBehaviorChange = (next: "tray" | "quit") => {
    updateSettings.mutate({
      skill_condition_mode: null,
      close_behavior: next,
      game_dir_override: null,
    });
  };

  const handleSyncNow = async () => {
    setSyncMessage(null);
    try {
      const res = await syncCatalog.mutateAsync();
      setSyncMessage({
        kind: "success",
        text: res.updated
          ? `Catalog updated (${res.skills_count.toLocaleString()} skills, ${res.cards_count.toLocaleString()} cards).`
          : `Catalog is already up to date (${res.skills_count.toLocaleString()} skills).`,
      });
    } catch (err) {
      setSyncMessage({
        kind: "error",
        text: err instanceof Error ? err.message : String(err),
      });
    }
  };

  return (
    <div className="flex flex-col gap-3">
      {/* Row 1: Skill Condition Display */}
      <div className="p-3.5 rounded-xl bg-[var(--bg-subtle)] border border-[var(--border-soft)] flex items-center justify-between gap-4">
        <div className="flex flex-col gap-0.5">
          <span className="text-[13px] font-bold text-[var(--text-primary)]">
            Skill Condition Display
          </span>
          <span className="text-xs text-[#4A5D53]">
            Synced with Skill Hover Tooltip toggle across Deep-Dive
          </span>
        </div>

        <div className="h-8 p-[3px] rounded-[9px] bg-white border border-[var(--border-soft)] flex items-center gap-0.5 shrink-0">
          <button
            type="button"
            onClick={() => setMode("natural")}
            className={`h-full px-3 rounded-[7px] text-xs font-bold cursor-pointer transition-colors ${
              mode === "natural"
                ? "bg-[#158045] text-white"
                : "text-[#4A5D53] hover:text-[var(--text-primary)]"
            }`}
          >
            Natural
          </button>
          <button
            type="button"
            onClick={() => setMode("raw")}
            className={`h-full px-3 rounded-[7px] text-xs font-bold cursor-pointer transition-colors ${
              mode === "raw"
                ? "bg-[#158045] text-white"
                : "text-[#4A5D53] hover:text-[var(--text-primary)]"
            }`}
          >
            Raw DSL
          </button>
        </div>
      </div>

      {/* Row 2: Close Window Behavior */}
      <div className="p-3.5 rounded-xl bg-[var(--bg-subtle)] border border-[var(--border-soft)] flex items-center justify-between gap-4">
        <div className="flex flex-col gap-0.5">
          <span className="text-[13px] font-bold text-[var(--text-primary)]">
            Close Window Behavior
          </span>
          <span className="text-xs text-[#4A5D53]">
            Minimize to System Tray destroys WebView2 to keep RAM &lt; 25 MB
          </span>
        </div>

        <div className="h-8 p-[3px] rounded-[9px] bg-white border border-[var(--border-soft)] flex items-center gap-0.5 shrink-0">
          <button
            type="button"
            disabled={updateSettings.isPending}
            onClick={() => handleCloseBehaviorChange("tray")}
            className={`h-full px-2.5 rounded-[7px] text-xs font-bold cursor-pointer transition-colors ${
              closeBehavior === "tray"
                ? "bg-[#158045] text-white"
                : "text-[#4A5D53] hover:text-[var(--text-primary)]"
            }`}
          >
            System Tray
          </button>
          <button
            type="button"
            disabled={updateSettings.isPending}
            onClick={() => handleCloseBehaviorChange("quit")}
            className={`h-full px-2.5 rounded-[7px] text-xs font-bold cursor-pointer transition-colors ${
              closeBehavior === "quit"
                ? "bg-[#158045] text-white"
                : "text-[#4A5D53] hover:text-[var(--text-primary)]"
            }`}
          >
            Quit App
          </button>
        </div>
      </div>

      {/* Row 3: Game Data & Skill Catalog */}
      <div className="p-3.5 rounded-xl bg-[var(--bg-subtle)] border border-[var(--border-soft)] flex items-center justify-between gap-4">
        <div className="flex flex-col gap-0.5">
          <span className="text-[13px] font-bold text-[var(--text-primary)]">
            Game Data &amp; Skill Catalog
          </span>
          <span className="text-xs text-[#4A5D53]">
            Source: uma-howa-data (GitHub Pages) · Last sync:{" "}
            {formatSyncTime(settings?.catalog_last_synced_at ?? "")}
          </span>
        </div>

        <button
          type="button"
          disabled={syncCatalog.isPending}
          onClick={handleSyncNow}
          className="h-8 px-3 rounded-lg bg-white hover:bg-[#F5FBF7] disabled:opacity-50 border border-[var(--border-soft)] text-xs font-bold text-[var(--text-primary)] inline-flex items-center gap-1.5 shrink-0 cursor-pointer transition-colors"
        >
          <RefreshCw
            className={`w-3.5 h-3.5 text-[#158045] ${syncCatalog.isPending ? "animate-spin" : ""}`}
          />
          {syncCatalog.isPending ? "Syncing..." : "Sync Now"}
        </button>
      </div>

      {syncMessage && (
        <div
          className={`px-3.5 py-2 rounded-xl border text-xs font-semibold ${
            syncMessage.kind === "error"
              ? "bg-[#FFF1F2] border-[#FECDD3] text-[#BE123C]"
              : "bg-[#EBF7EE] border-[#C4E8D0] text-[#115E36]"
          }`}
        >
          {syncMessage.text}
        </div>
      )}
    </div>
  );
}
