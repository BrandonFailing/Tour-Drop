import { UploadCloud } from "lucide-react";
import { useCallback, useState } from "react";

type Props = {
  disabled: boolean;
  onDropPath: (path: string) => void;
};

export function DropZone({ disabled, onDropPath }: Props) {
  const [active, setActive] = useState(false);

  const handleDrop = useCallback(
    (event: React.DragEvent<HTMLDivElement>) => {
      event.preventDefault();
      setActive(false);

      if (disabled) {
        return;
      }

      const file = event.dataTransfer.files.item(0);
      const path = file ? getTauriPath(file) : undefined;
      if (path) {
        onDropPath(path);
      }
    },
    [disabled, onDropPath],
  );

  return (
    <div
      className={`drop-zone ${active ? "drop-zone-active" : ""} ${disabled ? "opacity-60" : ""}`}
      onDragLeave={() => setActive(false)}
      onDragOver={(event) => {
        event.preventDefault();
        if (!disabled) {
          setActive(true);
        }
      }}
      onDrop={handleDrop}
    >
      <UploadCloud className="h-12 w-12 text-cyan-700" />
      <div>
        <p className="text-lg font-semibold text-stone-950">Drop a 360 tour ZIP or folder here</p>
        <p className="mt-1 text-sm text-stone-600">
          ZIP exports are copied into app storage; folders are served in place.
        </p>
      </div>
    </div>
  );
}

function getTauriPath(file: File): string | undefined {
  return (file as File & { path?: string }).path;
}
