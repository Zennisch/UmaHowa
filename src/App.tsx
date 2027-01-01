import { useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { useQueryClient } from "@tanstack/react-query";
import { SettingsModal, type SettingsTabId } from "./features/settings/SettingsModal";
import { SquadOverviewScreen } from "./features/squad-overview/SquadOverviewScreen";
import { UmaDeepDiveScreen } from "./features/uma-deep-dive/UmaDeepDiveScreen";

type ActiveRoute =
  | { screen: "squad" }
  | { screen: "deep_dive"; trainedCharaId: number; distanceType: number };

export default function App() {
  const [route, setRoute] = useState<ActiveRoute>({ screen: "squad" });
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [settingsTab, setSettingsTab] = useState<SettingsTabId>("howa");
  const queryClient = useQueryClient();

  const openSettings = (tab: SettingsTabId = "howa") => {
    setSettingsTab(tab);
    setSettingsOpen(true);
  };

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    listen("captures:ingested", () => {
      queryClient.invalidateQueries({ queryKey: ["squad-overview"] });
      queryClient.invalidateQueries({ queryKey: ["uma-deep-dive"] });
      queryClient.invalidateQueries({ queryKey: ["snapshot-diff"] });
      queryClient.invalidateQueries({ queryKey: ["app-data-status"] });
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      if (unlisten) unlisten();
    };
  }, [queryClient]);

  return (
    <>
      {route.screen === "deep_dive" ? (
        <UmaDeepDiveScreen
          trainedCharaId={route.trainedCharaId}
          distanceType={route.distanceType}
          onSelectUma={(id) =>
            setRoute({
              screen: "deep_dive",
              trainedCharaId: id,
              distanceType: route.distanceType,
            })
          }
          onBack={() => setRoute({ screen: "squad" })}
          onOpenSettings={() => openSettings("howa")}
        />
      ) : (
        <SquadOverviewScreen
          onOpenUma={(trainedCharaId, distanceType) =>
            setRoute({ screen: "deep_dive", trainedCharaId, distanceType })
          }
          onOpenSettings={() => openSettings("howa")}
        />
      )}

      <SettingsModal
        open={settingsOpen}
        initialTab={settingsTab}
        onClose={() => setSettingsOpen(false)}
      />
    </>
  );
}
