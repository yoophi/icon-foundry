import { ImagePlus, MousePointer2 } from "lucide-react";
import { convertFileSrc } from "@tauri-apps/api/core";
import { fileNameFromPath } from "@/shared/lib/path";

type DropZoneProps = {
  sourcePath: string;
  isDragging: boolean;
  onBrowse: () => void;
};

export function DropZone({ sourcePath, isDragging, onBrowse }: DropZoneProps) {
  return (
    <button
      type="button"
      className={`drop-zone ${isDragging ? "drop-zone--active" : ""} ${sourcePath ? "drop-zone--loaded" : ""}`}
      onClick={onBrowse}
      aria-label={sourcePath ? "Choose a different source image" : "Choose a source image"}
    >
      <span className="drop-zone__scan" />
      {sourcePath ? (
        <>
          <img className="drop-zone__preview" src={convertFileSrc(sourcePath)} alt="Selected source" />
          <span className="drop-zone__loaded-copy">
            <span className="eyebrow">Source locked</span>
            <strong>{fileNameFromPath(sourcePath)}</strong>
            <small>Click or drop another image to replace</small>
          </span>
        </>
      ) : (
        <span className="drop-zone__empty-copy">
          <span className="drop-zone__icon"><ImagePlus size={34} strokeWidth={1.5} /></span>
          <span className="drop-zone__headline">Drop source image</span>
          <span className="drop-zone__hint"><MousePointer2 size={14} /> or click to browse</span>
          <span className="drop-zone__formats">PNG · JPEG · WEBP</span>
        </span>
      )}
    </button>
  );
}
