import { FolderOpen } from "lucide-react";
import { compactPath } from "@/shared/lib/path";
import { Button } from "@/shared/ui/Button";

type OutputDirectoryFieldProps = {
  value: string;
  onChoose: () => void;
};

export function OutputDirectoryField({ value, onChoose }: OutputDirectoryFieldProps) {
  return (
    <div className="output-field">
      <div className="output-field__copy">
        <span className="eyebrow">Output directory</span>
        <strong title={value}>{value ? compactPath(value) : "Choose where the icon bundle lands"}</strong>
      </div>
      <Button icon={<FolderOpen size={17} />} onClick={onChoose}>
        Select
      </Button>
    </div>
  );
}
