import {
  createContext,
  useContext,
  useEffect,
  useState,
  type ReactNode,
} from "react";
import { commands } from "../bindings";

export type ConditionDisplayMode = "natural" | "raw";

interface ConditionModeContextValue {
  mode: ConditionDisplayMode;
  setMode: (mode: ConditionDisplayMode) => void;
}

const STORAGE_KEY = "umahowa.conditionMode";

const ConditionModeContext = createContext<ConditionModeContextValue>({
  mode: "natural",
  setMode: () => {},
});

export function ConditionModeProvider({ children }: { children: ReactNode }) {
  const [mode, setModeState] = useState<ConditionDisplayMode>(() => {
    try {
      const saved = localStorage.getItem(STORAGE_KEY);
      return saved === "raw" ? "raw" : "natural";
    } catch {
      return "natural";
    }
  });

  useEffect(() => {
    let active = true;
    commands
      .getAppSettings()
      .then((res) => {
        if (!active || res.status !== "ok") return;
        const dbMode: ConditionDisplayMode =
          res.data.skill_condition_mode === "raw" ? "raw" : "natural";
        setModeState(dbMode);
        try {
          localStorage.setItem(STORAGE_KEY, dbMode);
        } catch {
          // ignore storage errors
        }
      })
      .catch(() => {
        // ignore startup hydration error when running outside Tauri
      });

    return () => {
      active = false;
    };
  }, []);

  const setMode = (next: ConditionDisplayMode) => {
    setModeState(next);
    try {
      localStorage.setItem(STORAGE_KEY, next);
    } catch {
      // ignore storage errors
    }
    void commands.updateAppSettings({
      skill_condition_mode: next,
      close_behavior: null,
      game_dir_override: null,
    });
  };

  return (
    <ConditionModeContext.Provider value={{ mode, setMode }}>
      {children}
    </ConditionModeContext.Provider>
  );
}

export function useConditionMode() {
  return useContext(ConditionModeContext);
}
