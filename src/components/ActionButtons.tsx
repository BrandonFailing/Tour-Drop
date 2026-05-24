import { FolderOpen, Play, RotateCcw, StopCircle, Upload } from "lucide-react";

type Props = {
  canOpen: boolean;
  busy: boolean;
  running: boolean;
  onChooseZip: () => void;
  onChooseFolder: () => void;
  onOpenTour: () => void;
  onClear: () => void;
};

export function ActionButtons({
  canOpen,
  busy,
  running,
  onChooseZip,
  onChooseFolder,
  onOpenTour,
  onClear,
}: Props) {
  return (
    <div className="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
      <button className="btn btn-secondary" disabled={busy} onClick={onChooseZip} type="button">
        <Upload className="h-4 w-4" />
        Choose ZIP
      </button>
      <button className="btn btn-secondary" disabled={busy} onClick={onChooseFolder} type="button">
        <FolderOpen className="h-4 w-4" />
        Choose Folder
      </button>
      <button className="btn btn-primary" disabled={!canOpen || busy} onClick={onOpenTour} type="button">
        {running ? <StopCircle className="h-4 w-4" /> : <Play className="h-4 w-4" />}
        Open Tour
      </button>
      <button className="btn btn-muted" disabled={busy} onClick={onClear} type="button">
        <RotateCcw className="h-4 w-4" />
        Clear
      </button>
    </div>
  );
}
