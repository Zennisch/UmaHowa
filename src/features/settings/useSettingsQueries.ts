import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  commands,
  type AppSettingsDto,
  type CatalogSyncStatusDto,
  type HowaReleaseInfoDto,
  type HowaStatusDto,
  type InstallHowaInput,
  type UpdateAppSettingsInput,
} from "../../bindings";

function unwrap<T>(
  res: { status: "ok"; data: T } | { status: "error"; error: string },
): T {
  if (res.status === "error") {
    throw new Error(res.error);
  }
  return res.data;
}

export function useAppSettings() {
  return useQuery<AppSettingsDto>({
    queryKey: ["app-settings"],
    queryFn: async () => unwrap(await commands.getAppSettings()),
    staleTime: 10_000,
  });
}

export function useUpdateAppSettings() {
  const queryClient = useQueryClient();
  return useMutation<AppSettingsDto, Error, UpdateAppSettingsInput>({
    mutationFn: async (input) => unwrap(await commands.updateAppSettings(input)),
    onSuccess: (updated) => {
      queryClient.setQueryData(["app-settings"], updated);
      queryClient.invalidateQueries({ queryKey: ["howa-status"] });
    },
  });
}

export function useHowaStatus() {
  return useQuery<HowaStatusDto>({
    queryKey: ["howa-status"],
    queryFn: async () => unwrap(await commands.getHowaStatus()),
    staleTime: 5_000,
    refetchOnWindowFocus: true,
  });
}

export function useCheckHowaUpdates() {
  return useMutation<HowaReleaseInfoDto, Error, void>({
    mutationFn: async () => unwrap(await commands.checkHowaUpdates()),
  });
}

export function useInstallOrUpdateHowa() {
  const queryClient = useQueryClient();
  return useMutation<HowaStatusDto, Error, InstallHowaInput>({
    mutationFn: async (input) => unwrap(await commands.installOrUpdateHowa(input)),
    onSuccess: (status) => {
      queryClient.setQueryData(["howa-status"], status);
      queryClient.invalidateQueries({ queryKey: ["app-settings"] });
    },
  });
}

export function useRemoveHowa() {
  const queryClient = useQueryClient();
  return useMutation<HowaStatusDto, Error, void>({
    mutationFn: async () => unwrap(await commands.removeHowa()),
    onSuccess: (status) => {
      queryClient.setQueryData(["howa-status"], status);
    },
  });
}

export function useSyncCatalogNow() {
  const queryClient = useQueryClient();
  return useMutation<CatalogSyncStatusDto, Error, void>({
    mutationFn: async () => unwrap(await commands.syncCatalogNow()),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["app-settings"] });
      queryClient.invalidateQueries({ queryKey: ["app-data-status"] });
      queryClient.invalidateQueries({ queryKey: ["squad-overview"] });
      queryClient.invalidateQueries({ queryKey: ["uma-deep-dive"] });
    },
  });
}
