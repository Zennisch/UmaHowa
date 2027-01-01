import { useEffect, useState } from "react";
import { Cpu, Settings, SlidersHorizontal, X } from "lucide-react";
import { HowaIntegrationTab } from "./HowaIntegrationTab";
import { PreferencesTab } from "./PreferencesTab";
import { useAppSettings, useHowaStatus } from "./useSettingsQueries";

export type SettingsTabId = "howa" | "preferences";

interface SettingsModalProps {
  open: boolean;
  initialTab?: SettingsTabId;
  onClose: () => void;
}

export function SettingsModal({
  open,
  initialTab = "howa",
  onClose,
}: SettingsModalProps) {
  const [activeTab, setActiveTab] = useState<SettingsTabId>(initialTab);
  const [isLockedBusy, setIsLockedBusy] = useState(false);
  const { data: settings } = useAppSettings();
  const { data: howaStatus } = useHowaStatus();

  const tryClose = () => {
    if (!isLockedBusy) onClose();
  };

  useEffect(() => {
    if (open) {
      setActiveTab(initialTab);
      setIsLockedBusy(false);
    }
  }, [open, initialTab]);

  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape" && !isLockedBusy) onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, isLockedBusy, onClose]);

  if (!open) return null;

  const howaDotColor =
    howaStatus?.install_state === "installed"
      ? howaStatus.runtime_state === "degraded"
        ? "#D97706"
        : "#158045"
      : howaStatus?.install_state === "third_party_blocked"
        ? "#BE123C"
        : "#94A3B8";

  const catalogLabel = settings?.catalog_last_synced_at ? "Synced" : "Baseline";

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center bg-[#16221C]/35 backdrop-blur-[2px] p-4"
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) tryClose();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label="UmaHowa Settings"
        className="w-[760px] max-w-[95vw] rounded-[20px] bg-white border border-[var(--border-soft)] shadow-[0_20px_48px_rgba(22,34,28,0.16)] overflow-hidden flex"
      >
        {/* Left Navigation Rail (204px) */}
        <aside className="w-[204px] shrink-0 bg-[var(--bg-subtle)] border-r border-[var(--border-soft)] p-4 flex flex-col justify-between">
          <div className="flex flex-col gap-4">
            <div className="flex items-center gap-2.5 px-1">
              <div className="w-[30px] h-[30px] rounded-[9px] bg-[#EBF7EE] border border-[#C4E8D0] flex items-center justify-center shrink-0">
                <Settings className="w-4 h-4 text-[#158045]" />
              </div>
              <div className="flex flex-col leading-tight">
                <span className="font-num font-extrabold text-[15px] text-[var(--text-primary)]">
                  Settings
                </span>
                <span className="text-xs font-semibold text-[#53665C]">UmaHowa v2.0</span>
              </div>
            </div>

            <nav className="flex flex-col gap-1">
              <button
                type="button"
                onClick={() => setActiveTab("howa")}
                className={`h-[38px] px-3 rounded-[10px] flex items-center justify-between text-[13px] cursor-pointer transition-colors ${
                  activeTab === "howa"
                    ? "bg-[#EBF7EE] border border-[#C4E8D0] text-[#115E36] font-bold"
                    : "text-[#4A5D53] hover:bg-white/70 font-semibold border border-transparent"
                }`}
              >
                <span className="inline-flex items-center gap-2">
                  <Cpu className="w-3.5 h-3.5" />
                  Howa Integration
                </span>
                <span
                  className="w-[7px] h-[7px] rounded-full shrink-0"
                  style={{ backgroundColor: howaDotColor }}
                />
              </button>

              <button
                type="button"
                onClick={() => setActiveTab("preferences")}
                className={`h-[38px] px-3 rounded-[10px] flex items-center gap-2 text-[13px] cursor-pointer transition-colors ${
                  activeTab === "preferences"
                    ? "bg-[#EBF7EE] border border-[#C4E8D0] text-[#115E36] font-bold"
                    : "text-[#4A5D53] hover:bg-white/70 font-semibold border border-transparent"
                }`}
              >
                <SlidersHorizontal className="w-3.5 h-3.5" />
                Preferences
              </button>
            </nav>
          </div>

          {/* Rail Footer Diagnostics */}
          <div className="pt-3 border-t border-[var(--border-soft)] flex flex-col gap-1.5 text-xs">
            <div className="flex items-center justify-between">
              <span className="font-semibold text-[#53665C]">Catalog</span>
              <span className="font-bold text-[#115E36]">{catalogLabel}</span>
            </div>
            <div className="flex items-center justify-between">
              <span className="font-semibold text-[#53665C]">Matches DB</span>
              <span className="font-num font-extrabold text-[var(--text-primary)]">
                {(settings?.matches_count ?? 0).toLocaleString("en-US")} runs
              </span>
            </div>
          </div>
        </aside>

        {/* Right Content Area (556px) */}
        <section className="w-[556px] flex-1 p-[22px] bg-white flex flex-col gap-3.5">
          <div className="flex items-start justify-between gap-4">
            <div className="flex flex-col gap-0.5">
              <h2 className="font-num font-extrabold text-lg text-[var(--text-primary)] leading-snug">
                {activeTab === "howa" ? "Howa Integration" : "Preferences"}
              </h2>
              <p className="text-xs text-[#4A5D53]">
                {activeTab === "howa"
                  ? "Read-only Team Trials capture DLL, safety checks & runtime telemetry"
                  : "Skill tooltip display, background tray behavior & catalog sync"}
              </p>
            </div>
            <button
              type="button"
              aria-label="Close settings"
              disabled={isLockedBusy}
              onClick={tryClose}
              className="w-[30px] h-[30px] rounded-full bg-[var(--bg-subtle)] hover:bg-[#E7EFEA] disabled:opacity-40 disabled:cursor-not-allowed border border-[var(--border-soft)] flex items-center justify-center text-[#4A5D53] cursor-pointer shrink-0 transition-colors"
            >
              <X className="w-4 h-4" />
            </button>
          </div>

          {activeTab === "howa" ? (
            <HowaIntegrationTab onBusyChange={setIsLockedBusy} />
          ) : (
            <PreferencesTab />
          )}
        </section>
      </div>
    </div>
  );
}
