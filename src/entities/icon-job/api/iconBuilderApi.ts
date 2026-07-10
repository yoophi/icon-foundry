import { invoke } from "@tauri-apps/api/core";
import type { IconBuildRequest, IconBuildResult } from "@/entities/icon-job/model/types";

export function buildMacOsIcon(request: IconBuildRequest) {
  return invoke<IconBuildResult>("build_macos_icon", { request });
}
