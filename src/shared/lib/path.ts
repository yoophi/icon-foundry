const SUPPORTED_EXTENSIONS = new Set(["png", "jpg", "jpeg", "webp"]);

export function fileNameFromPath(path: string) {
  return path.split(/[\\/]/).pop() ?? path;
}

export function deriveOutputName(path: string) {
  return fileNameFromPath(path).replace(/\.[^.]+$/, "") || "AppIcon";
}

export function isSupportedImagePath(path: string) {
  const extension = path.split(".").pop()?.toLowerCase() ?? "";
  return SUPPORTED_EXTENSIONS.has(extension);
}

export function compactPath(path: string, maxLength = 46) {
  if (path.length <= maxLength) return path;
  const tailLength = Math.max(18, Math.floor(maxLength * 0.62));
  return `…${path.slice(-tailLength)}`;
}
