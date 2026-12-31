import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { commands, type IconKind, type PlaybookStyleFilter, type SampleWindow } from "../bindings";

function unwrapResult<T>(res: { status: "ok"; data: T } | { status: "error"; error: string }): T {
  if (res.status === "error") {
    throw new Error(res.error);
  }
  return res.data;
}

export function useSquadOverview(window: SampleWindow) {
  return useQuery({
    queryKey: ["squad-overview", window],
    queryFn: async () => unwrapResult(await commands.getSquadOverview(window)),
  });
}

export function useUmaDeepDive(
  trainedCharaId: number | null,
  distanceType: number | null,
  playbookFilter: PlaybookStyleFilter,
) {
  return useQuery({
    queryKey: ["uma-deep-dive", trainedCharaId, distanceType, playbookFilter],
    enabled: trainedCharaId !== null && distanceType !== null,
    queryFn: async () =>
      unwrapResult(
        await commands.getUmaDeepDive(trainedCharaId!, distanceType!, playbookFilter),
      ),
  });
}

export function useSnapshotDiff(
  currentId: number | null,
  compareId: number | null,
  distanceType: number | null,
) {
  return useQuery({
    queryKey: ["snapshot-diff", currentId, compareId, distanceType],
    enabled: currentId !== null && compareId !== null && distanceType !== null && currentId !== compareId,
    queryFn: async () =>
      unwrapResult(await commands.compareSnapshots(currentId!, compareId!, distanceType!)),
  });
}

export function useSkillHover(skillId: number | null, enabled: boolean) {
  return useQuery({
    queryKey: ["skill-hover", skillId],
    enabled: enabled && skillId !== null && skillId > 0,
    staleTime: 1000 * 60 * 30,
    queryFn: async () => unwrapResult(await commands.getSkillHover(skillId!)),
  });
}

export function useAssetIcon(kind: IconKind, id: number) {
  return useQuery({
    queryKey: ["asset-icon", kind, id],
    enabled: id > 0,
    staleTime: Infinity,
    gcTime: Infinity,
    queryFn: async () => unwrapResult(await commands.resolveAssetIcon(kind, id)),
  });
}

export function useAppDataStatus() {
  return useQuery({
    queryKey: ["app-data-status"],
    queryFn: async () => unwrapResult(await commands.getAppDataStatus()),
  });
}

export function useRescanCaptures() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: async () => unwrapResult(await commands.rescanCaptures()),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["squad-overview"] });
      qc.invalidateQueries({ queryKey: ["uma-deep-dive"] });
      qc.invalidateQueries({ queryKey: ["snapshot-diff"] });
      qc.invalidateQueries({ queryKey: ["app-data-status"] });
    },
  });
}
