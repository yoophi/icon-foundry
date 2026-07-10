import { useCallback, useEffect, useMemo, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { buildMacOsIcon } from "@/entities/icon-job/api/iconBuilderApi";
import type { ConversionStatus, IconBuildResult } from "@/entities/icon-job/model/types";
import { deriveOutputName, isSupportedImagePath } from "@/shared/lib/path";

export function useIconConversion() {
  const [sourcePath, setSourcePath] = useState("");
  const [outputDir, setOutputDir] = useState("");
  const [outputName, setOutputName] = useState("");
  const [status, setStatus] = useState<ConversionStatus>("idle");
  const [message, setMessage] = useState("Waiting for source material.");
  const [result, setResult] = useState<IconBuildResult | null>(null);
  const [isDragging, setIsDragging] = useState(false);

  const acceptSource = useCallback((path: string) => {
    if (!isSupportedImagePath(path)) {
      setStatus("error");
      setMessage("Unsupported file. Drop a PNG, JPEG, or WebP image.");
      return;
    }
    setSourcePath(path);
    setOutputName(deriveOutputName(path));
    setResult(null);
    setStatus(outputDir ? "ready" : "idle");
    setMessage(outputDir ? "Source and destination are ready." : "Source loaded. Choose an output directory.");
  }, [outputDir]);

  useEffect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    getCurrentWebviewWindow()
      .onDragDropEvent((event) => {
        if (event.payload.type === "enter" || event.payload.type === "over") {
          setIsDragging(true);
        } else if (event.payload.type === "leave") {
          setIsDragging(false);
        } else if (event.payload.type === "drop") {
          setIsDragging(false);
          const firstPath = event.payload.paths[0];
          if (firstPath) acceptSource(firstPath);
        }
      })
      .then((stop) => {
        if (disposed) stop();
        else unlisten = stop;
      })
      .catch(() => undefined);

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [acceptSource]);

  const chooseSource = useCallback(async () => {
    const selected = await open({
      multiple: false,
      directory: false,
      title: "Choose source image",
      filters: [{ name: "Images", extensions: ["png", "jpg", "jpeg", "webp"] }],
    });
    if (typeof selected === "string") acceptSource(selected);
  }, [acceptSource]);

  const chooseOutputDir = useCallback(async () => {
    const selected = await open({ multiple: false, directory: true, title: "Choose output directory" });
    if (typeof selected !== "string") return;
    setOutputDir(selected);
    setResult(null);
    if (sourcePath) {
      setStatus("ready");
      setMessage("Source and destination are ready.");
    } else {
      setMessage("Destination set. Drop a source image.");
    }
  }, [sourcePath]);

  const build = useCallback(async () => {
    if (!sourcePath || !outputDir || !outputName.trim()) return;
    setStatus("building");
    setMessage("Forging iconset and ICNS resources…");
    setResult(null);
    try {
      const nextResult = await buildMacOsIcon({ sourcePath, outputDir, outputName });
      setResult(nextResult);
      setStatus("success");
      setMessage(`Built ${nextResult.generatedFiles} icon resources.`);
    } catch (error) {
      setStatus("error");
      setMessage(error instanceof Error ? error.message : String(error));
    }
  }, [outputDir, outputName, sourcePath]);

  return {
    sourcePath,
    outputDir,
    outputName,
    setOutputName,
    status,
    message,
    result,
    isDragging,
    chooseSource,
    chooseOutputDir,
    build,
    canBuild: useMemo(
      () => Boolean(sourcePath && outputDir && outputName.trim()) && status !== "building",
      [outputDir, outputName, sourcePath, status],
    ),
  };
}
