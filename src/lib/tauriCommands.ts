import { invoke } from "@tauri-apps/api/core";
import type { CommandResult, TourInfo } from "./types";

export function importFolder(path: string) {
  return invoke<CommandResult<TourInfo>>("import_folder", { path });
}

export function importZip(path: string) {
  return invoke<CommandResult<TourInfo>>("import_zip", { path });
}

export function openTour(tourRoot: string) {
  return invoke<CommandResult<{ url: string }>>("open_tour", { tourRoot });
}

export function stopServer() {
  return invoke<CommandResult<null>>("stop_server");
}

export function loadLastTour() {
  return invoke<CommandResult<TourInfo | null>>("load_last_tour");
}

export function clearLastTour() {
  return invoke<CommandResult<null>>("clear_last_tour");
}
