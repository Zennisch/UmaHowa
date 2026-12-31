import { createContext, useContext, useState, type ReactNode } from "react";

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

  const setMode = (next: ConditionDisplayMode) => {
    setModeState(next);
    try {
      localStorage.setItem(STORAGE_KEY, next);
    } catch {
      // ignore storage errors
    }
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
