import { useEffect, useState } from "react";
import { open as openFolderDialog } from "@tauri-apps/plugin-dialog";
import {
  AlertTriangle,
  CheckCircle2,
  Download,
  FileText,
  FolderOpen,
  RefreshCw,
  ShieldAlert,
  ShieldCheck,
  Trash2,
} from "lucide-react";
import { commands, type HowaReleaseInfoDto } from "../../bindings";
import {
  useCheckHowaUpdates,
  useHowaStatus,
  useInstallOrUpdateHowa,
  useRemoveHowa,
  useUpdateAppSettings,
} from "./useSettingsQueries";

interface HowaIntegrationTabProps {
  onBusyChange?: (busy: boolean) => void;
}

export function HowaIntegrationTab({ onBusyChange }: HowaIntegrationTabProps) {
  const { data: status, isLoading, error } = useHowaStatus();
  const checkUpdates = useCheckHowaUpdates();
  const installOrUpdate = useInstallOrUpdateHowa();
  const removeHowa = useRemoveHowa();
  const updateSettings = useUpdateAppSettings();

  const [consentChecked, setConsentChecked] = useState(false);
  const [releaseInfo, setReleaseInfo] = useState<HowaReleaseInfoDto | null>(null);
  const [actionFeedback, setActionFeedback] = useState<{
    kind: "success" | "error" | "info";
    message: string;
  } | null>(null);

  const isBusy =
    installOrUpdate.isPending || removeHowa.isPending || updateSettings.isPending;

  useEffect(() => {
    onBusyChange?.(installOrUpdate.isPending || removeHowa.isPending);
    return () => onBusyChange?.(false);
  }, [installOrUpdate.isPending, removeHowa.isPending, onBusyChange]);

  const handleOpenFolder = async (
    action: () => Promise<{ status: "ok"; data: null } | { status: "error"; error: string }>,
  ) => {
    try {
      const res = await action();
      if (res.status === "error") {
        setActionFeedback({ kind: "error", message: res.error });
      }
    } catch (err) {
      setActionFeedback({
        kind: "error",
        message: err instanceof Error ? err.message : String(err),
      });
    }
  };

  const handleCheckUpdates = async () => {
    setActionFeedback(null);
    try {
      const info = await checkUpdates.mutateAsync();
      setReleaseInfo(info);
      if (info.update_available) {
        setActionFeedback({
          kind: "info",
          message: `New Howa release ${info.tag_name} is available.`,
        });
      } else {
        setActionFeedback({
          kind: "success",
          message: `You are running the latest Howa release (${info.tag_name}).`,
        });
      }
    } catch (err) {
      setActionFeedback({
        kind: "error",
        message: err instanceof Error ? err.message : String(err),
      });
    }
  };

  const handleInstallOrUpdate = async (forceReinstall: boolean) => {
    setActionFeedback(null);
    try {
      const updated = await installOrUpdate.mutateAsync({
        accept_consent: Boolean(status?.consent_accepted || consentChecked),
        force_reinstall: forceReinstall,
      });
      setReleaseInfo(null);
      setActionFeedback({
        kind: "success",
        message: `Howa v${updated.installed_version ?? "0.1.0"} verified and installed cleanly.`,
      });
    } catch (err) {
      setActionFeedback({
        kind: "error",
        message: err instanceof Error ? err.message : String(err),
      });
    }
  };

  const handleRemove = async () => {
    setActionFeedback(null);
    try {
      await removeHowa.mutateAsync();
      setReleaseInfo(null);
      setActionFeedback({
        kind: "info",
        message: "Howa version.dll removed. Existing captures and database were preserved.",
      });
    } catch (err) {
      setActionFeedback({
        kind: "error",
        message: err instanceof Error ? err.message : String(err),
      });
    }
  };

  const handleBrowseFolder = async () => {
    setActionFeedback(null);
    try {
      const selected = await openFolderDialog({
        directory: true,
        multiple: false,
        title: "Select UmamusumePrettyDerby Installation Folder",
        defaultPath: status?.game_dir ?? undefined,
      });
      if (!selected || typeof selected !== "string") return;

      await updateSettings.mutateAsync({
        skill_condition_mode: null,
        close_behavior: null,
        game_dir_override: selected,
      });
      setActionFeedback({
        kind: "success",
        message: "Game installation folder updated.",
      });
    } catch (err) {
      setActionFeedback({
        kind: "error",
        message: err instanceof Error ? err.message : String(err),
      });
    }
  };

  if (isLoading) {
    return (
      <div className="py-12 text-center text-xs font-bold text-[var(--text-secondary)]">
        Inspecting Howa runtime &amp; Steam installation...
      </div>
    );
  }

  if (error || !status) {
    return (
      <div className="p-4 rounded-xl bg-[#FFF1F2] border border-[#FECDD3] text-xs font-bold text-[#BE123C]">
        Failed to inspect Howa status: {error?.message ?? "Unknown error"}
      </div>
    );
  }

  const isInstalled = status.install_state === "installed";
  const isNotInstalled = status.install_state === "not_installed";
  const isThirdParty = status.install_state === "third_party_blocked";
  const isGameMissing = status.install_state === "game_not_found";
  const needsConsent = !status.consent_accepted;
  const canInstall = !isBusy && !status.game_running && (!needsConsent || consentChecked);

  return (
    <div className="flex flex-col gap-3.5">
      {/* Running game warning */}
      {status.game_running && (
        <div className="px-3.5 py-2.5 rounded-xl bg-[#FFFBEB] border border-[#FDE68A] flex items-center gap-2 text-xs font-semibold text-[#92400E]">
          <AlertTriangle className="w-4 h-4 shrink-0 text-[#D97706]" />
          <span>
            <strong>UmamusumePrettyDerby.exe</strong> is currently running. Close the game before
            installing, updating, or removing Howa.
          </span>
        </div>
      )}

      {/* Card 1: Runtime Status */}
      {isInstalled && (
        <div className="p-3.5 rounded-[14px] bg-[#EBF7EE] border border-[#C4E8D0] flex flex-col gap-2.5">
          <div className="flex items-center justify-between gap-2">
            <div className="flex items-center gap-2">
              <span className="w-2.5 h-2.5 rounded-full bg-[#158045] shrink-0" />
              <span className="font-num font-extrabold text-sm text-[#115E36]">
                Howa v{status.installed_version ?? "0.1.0"} Installed &amp; Ready
              </span>
            </div>
            <span className="h-6 px-2.5 rounded-full bg-white border border-[#B8E2C6] inline-flex items-center gap-1 text-xs font-bold text-[#115E36]">
              <CheckCircle2 className="w-3.5 h-3.5 text-[#158045]" />
              {status.runtime_state === "active"
                ? "Live Runtime Active"
                : status.runtime_state === "degraded"
                  ? "Runtime Degraded"
                  : "Game Build Verified"}
            </span>
          </div>

          <p className="text-xs text-[#1E4631] leading-relaxed">
            SHA-256 verified against <span className="font-semibold">Zennisch/Howa</span> releases.
            Captures stream directly to UmaHowa when Team Trials finish.
            {status.runtime_captures_count != null && (
              <span className="font-semibold">
                {" "}
                ({status.runtime_captures_count} captures recorded by DLL)
              </span>
            )}
          </p>

          <div className="flex items-center gap-2 pt-0.5 flex-wrap">
            {releaseInfo?.update_available ? (
              <button
                type="button"
                disabled={isBusy || status.game_running}
                onClick={() => handleInstallOrUpdate(true)}
                className="h-[34px] px-3.5 rounded-[10px] bg-[#158045] hover:bg-[#116938] disabled:opacity-50 text-white text-xs font-bold inline-flex items-center gap-1.5 cursor-pointer transition-colors"
              >
                <Download className="w-3.5 h-3.5" />
                {installOrUpdate.isPending
                  ? "Updating..."
                  : `Update to ${releaseInfo.tag_name}`}
              </button>
            ) : (
              <button
                type="button"
                disabled={checkUpdates.isPending || isBusy}
                onClick={handleCheckUpdates}
                className="h-[34px] px-3.5 rounded-[10px] bg-[#158045] hover:bg-[#116938] disabled:opacity-50 text-white text-xs font-bold inline-flex items-center gap-1.5 cursor-pointer transition-colors"
              >
                <RefreshCw
                  className={`w-3.5 h-3.5 ${checkUpdates.isPending ? "animate-spin" : ""}`}
                />
                {checkUpdates.isPending ? "Checking..." : "Check for Updates"}
              </button>
            )}

            <button
              type="button"
              disabled={isBusy || status.game_running}
              onClick={() => handleInstallOrUpdate(true)}
              className="h-[34px] px-3 rounded-[10px] bg-white hover:bg-[#F5FBF7] disabled:opacity-50 border border-[#B8E2C6] text-[#115E36] text-xs font-bold cursor-pointer transition-colors"
            >
              {installOrUpdate.isPending ? "Installing..." : "Reinstall DLL"}
            </button>

            <button
              type="button"
              disabled={isBusy || status.game_running}
              onClick={handleRemove}
              className="h-[34px] px-3 rounded-[10px] bg-[#FFF1F2] hover:bg-[#FFE4E6] disabled:opacity-50 border border-[#FECDD3] text-[#BE123C] text-xs font-bold inline-flex items-center gap-1.5 cursor-pointer transition-colors"
            >
              <Trash2 className="w-3.5 h-3.5" />
              {removeHowa.isPending ? "Removing..." : "Remove"}
            </button>
          </div>
        </div>
      )}

      {isNotInstalled && (
        <div className="p-3.5 rounded-[14px] bg-[var(--bg-subtle)] border border-[var(--border-soft)] flex flex-col gap-2.5">
          <div className="flex items-center justify-between">
            <div className="flex items-center gap-2">
              <span className="w-2.5 h-2.5 rounded-full bg-[#94A3B8]" />
              <span className="font-num font-extrabold text-sm text-[var(--text-primary)]">
                Howa Not Installed
              </span>
            </div>
            <span className="h-6 px-2.5 rounded-full bg-white border border-[var(--border-soft)] inline-flex items-center text-[11px] font-bold text-[#4A5D53]">
              Ready for 1-Click Setup
            </span>
          </div>

          <p className="text-xs text-[#4A5D53] leading-relaxed">
            Howa is a read-only, 100% offline open-source DLL (GPLv3) that passively records Team
            Trials results into UmaHowa without modifying gameplay or network traffic.
          </p>

          {needsConsent && (
            <label className="p-2.5 rounded-[10px] bg-white border border-[var(--border-soft)] flex items-start gap-2.5 cursor-pointer">
              <input
                type="checkbox"
                checked={consentChecked}
                onChange={(e) => setConsentChecked(e.target.checked)}
                className="mt-0.5 accent-[#158045] w-4 h-4 shrink-0 cursor-pointer"
              />
              <span className="text-[11px] text-[#4A5D53] leading-relaxed select-text">
                I understand that loading any third-party DLL into a game process may technically
                violate the game&apos;s Terms of Service, and I choose to install and use{" "}
                <strong className="text-[var(--text-primary)]">Howa</strong> at my own discretion.
              </span>
            </label>
          )}

          <div className="flex items-center gap-2 pt-0.5">
            <button
              type="button"
              disabled={!canInstall}
              onClick={() => handleInstallOrUpdate(false)}
              className="h-[34px] px-4 rounded-[10px] bg-[#158045] hover:bg-[#116938] disabled:opacity-45 disabled:cursor-not-allowed text-white text-xs font-bold inline-flex items-center gap-1.5 cursor-pointer transition-colors"
            >
              <Download className="w-3.5 h-3.5" />
              {installOrUpdate.isPending ? "Verifying & Installing..." : "Install Howa (1-Click)"}
            </button>
          </div>
        </div>
      )}

      {isThirdParty && (
        <div className="p-3.5 rounded-[14px] bg-[#FFF1F2] border border-[#FECDD3] flex flex-col gap-2">
          <div className="flex items-center gap-2">
            <ShieldAlert className="w-4 h-4 text-[#BE123C] shrink-0" />
            <span className="font-num font-extrabold text-sm text-[#BE123C]">
              Third-Party version.dll Detected
            </span>
          </div>
          <p className="text-xs text-[#881337] leading-relaxed">
            Found an existing{" "}
            <code className="font-mono-dsl font-semibold">version.dll</code> belonging to{" "}
            <strong>{status.third_party_product ?? "another mod/loader"}</strong>. UmaHowa refuses
            to overwrite or delete third-party DLLs automatically. Remove or rename it manually if
            you want to install Howa.
          </p>
        </div>
      )}

      {isGameMissing && (
        <div className="p-3.5 rounded-[14px] bg-[#FFFBEB] border border-[#FDE68A] flex flex-col gap-1.5">
          <div className="flex items-center gap-2">
            <AlertTriangle className="w-4 h-4 text-[#D97706] shrink-0" />
            <span className="font-num font-extrabold text-sm text-[#92400E]">
              Game Installation Not Found
            </span>
          </div>
          <p className="text-xs text-[#78350F] leading-relaxed">
            Steam auto-discovery could not locate{" "}
            <code className="font-mono-dsl font-semibold">UmamusumePrettyDerby.exe</code>. Click{" "}
            <strong>Browse...</strong> below to select your game folder.
          </p>
        </div>
      )}

      {/* Action Feedback Banner */}
      {actionFeedback && (
        <div
          className={`px-3.5 py-2.5 rounded-xl border text-xs font-semibold ${
            actionFeedback.kind === "error"
              ? "bg-[#FFF1F2] border-[#FECDD3] text-[#BE123C]"
              : actionFeedback.kind === "success"
                ? "bg-[#EBF7EE] border-[#C4E8D0] text-[#115E36]"
                : "bg-[#EFF6FF] border-[#BFDBFE] text-[#1D4ED8]"
          }`}
        >
          {actionFeedback.message}
        </div>
      )}

      {/* Card 2: Game Installation Folder + 2-Col Safety Checks */}
      <div className="p-3.5 rounded-[14px] bg-white border border-[var(--border-soft)] flex flex-col gap-2.5">
        <div className="flex items-center justify-between gap-2">
          <span className="text-[13px] font-extrabold text-[var(--text-primary)]">
            Game Installation Folder
          </span>
          <span className="text-xs font-bold text-[#158045]">
            {status.game_dir_source === "steam_vdf"
              ? "Auto-detected via Steam VDF"
              : status.game_dir_source === "override"
                ? "Custom folder"
                : "Not detected"}
          </span>
        </div>

        <div className="flex items-center gap-2">
          <div
            title={status.game_dir ?? "Not found"}
            className="flex-1 min-w-0 h-[34px] px-2.5 rounded-[9px] bg-[var(--bg-subtle)] border border-[var(--border-soft)] flex items-center overflow-hidden"
          >
            <span className="font-mono-dsl text-[11px] font-medium text-[var(--text-primary)] truncate select-text">
              {status.game_dir ??
                "C:\\Program Files (x86)\\Steam\\steamapps\\common\\UmamusumePrettyDerby"}
            </span>
          </div>
          <button
            type="button"
            disabled={isBusy}
            onClick={handleBrowseFolder}
            className="h-[34px] px-3 rounded-[9px] bg-white hover:bg-[var(--bg-subtle)] border border-[var(--border-soft)] text-xs font-bold text-[var(--text-primary)] inline-flex items-center gap-1.5 shrink-0 cursor-pointer transition-colors"
          >
            <FolderOpen className="w-3.5 h-3.5 text-[#4A5D53]" />
            Browse...
          </button>
        </div>

        <div className="grid grid-cols-2 gap-2">
          <div className="p-2.5 rounded-[10px] bg-[var(--bg-subtle)] border border-[var(--border-soft)] flex flex-col gap-0.5">
            <div className="flex items-center gap-1.5">
              <span
                className="w-2 h-2 rounded-full shrink-0"
                style={{ backgroundColor: isThirdParty ? "#BE123C" : "#158045" }}
              />
              <span className="text-xs font-extrabold text-[var(--text-primary)]">
                Hachimi Coexistence
              </span>
            </div>
            <span className="text-[11px] text-[#4A5D53]">
              {isThirdParty
                ? "Blocked · 3rd-party version.dll"
                : status.hachimi_detected
                  ? "Hachimi detected · winhttp.dll safe"
                  : "PE check passed · version.dll safe"}
            </span>
          </div>

          <div className="p-2.5 rounded-[10px] bg-[var(--bg-subtle)] border border-[var(--border-soft)] flex flex-col gap-0.5">
            <div className="flex items-center gap-1.5">
              <ShieldCheck
                className="w-3.5 h-3.5 shrink-0"
                style={{
                  color:
                    status.sac_status === "blocked"
                      ? "#BE123C"
                      : status.sac_status === "passed"
                        ? "#1D4ED8"
                        : "#64748B",
                }}
              />
              <span className="text-xs font-extrabold text-[var(--text-primary)]">
                Smart App Control
              </span>
            </div>
            <span className="text-[11px] text-[#4A5D53] truncate" title={status.sac_message}>
              {status.sac_status === "passed"
                ? "Pre-flight DLL probe passed (no block)"
                : status.sac_message}
            </span>
          </div>
        </div>
      </div>

      {/* Card 3: Quick Folders Row */}
      <div className="px-3.5 py-2.5 rounded-xl bg-[var(--bg-subtle)] border border-[var(--border-soft)] flex items-center justify-between gap-3">
        <div className="min-w-0 flex flex-col gap-0.5">
          <span className="text-xs font-extrabold text-[var(--text-primary)]">
            Captures &amp; Runtime Logs
          </span>
          <span
            title={status.captures_dir}
            className="font-mono-dsl text-[11px] font-medium text-[#4A5D53] truncate select-text"
          >
            {status.captures_dir}
          </span>
        </div>

        <div className="flex items-center gap-1.5 shrink-0">
          <button
            type="button"
            onClick={() => void handleOpenFolder(() => commands.openCapturesFolder())}
            className="h-[30px] px-2.5 rounded-lg bg-white hover:bg-[#F5FBF7] border border-[var(--border-soft)] text-xs font-bold text-[var(--text-primary)] inline-flex items-center gap-1.5 cursor-pointer transition-colors"
          >
            <FolderOpen className="w-3.5 h-3.5 text-[#4A5D53]" />
            Open Captures
          </button>
          <button
            type="button"
            disabled={!status.logs_dir}
            onClick={() => void handleOpenFolder(() => commands.openHowaLogsFolder())}
            className="h-[30px] px-2.5 rounded-lg bg-white hover:bg-[#F5FBF7] disabled:opacity-45 border border-[var(--border-soft)] text-xs font-bold text-[var(--text-primary)] inline-flex items-center gap-1.5 cursor-pointer transition-colors"
          >
            <FileText className="w-3.5 h-3.5 text-[#4A5D53]" />
            Open Logs
          </button>
        </div>
      </div>
    </div>
  );
}
