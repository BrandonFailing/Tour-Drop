import { FileText, Globe2, HardDrive, Route, Tag } from "lucide-react";
import type { TourInfo } from "../lib/types";

type Props = {
  tour: TourInfo | null;
  localUrl?: string;
};

export function TourInfoCard({ tour, localUrl }: Props) {
  if (!tour) {
    return (
      <section className="rounded-md border border-dashed border-stone-300 bg-white p-5">
        <p className="text-sm font-medium text-stone-700">No tour loaded</p>
        <p className="mt-1 text-sm text-stone-500">Choose a CloudPano export folder or ZIP to begin.</p>
      </section>
    );
  }

  return (
    <section className="rounded-md border border-stone-200 bg-white p-5 shadow-sm">
      <div className="flex items-start justify-between gap-4">
        <div className="min-w-0">
          <p className="text-xs font-semibold uppercase tracking-wide text-cyan-700">
            {tour.detectedPlatform ?? "generic"} tour
          </p>
          <h2 className="mt-1 truncate text-xl font-semibold text-stone-950">{tour.name}</h2>
        </div>
        <span className="rounded-md border border-stone-200 bg-stone-50 px-2.5 py-1 text-xs font-medium uppercase text-stone-600">
          {tour.sourceType}
        </span>
      </div>

      <dl className="mt-5 grid gap-3">
        <InfoRow icon={Route} label="Root folder" value={tour.rootPath} />
        <InfoRow icon={FileText} label="Detected index" value={tour.indexPath} />
        <InfoRow icon={HardDrive} label="File count" value={tour.fileCount.toLocaleString()} />
        <InfoRow icon={Tag} label="Imported" value={tour.importedAt ?? "Current session"} />
        <InfoRow icon={Globe2} label="Local URL" value={localUrl ?? "Not launched yet"} />
      </dl>
    </section>
  );
}

function InfoRow({
  icon: Icon,
  label,
  value,
}: {
  icon: React.ComponentType<{ className?: string }>;
  label: string;
  value: string;
}) {
  return (
    <div className="grid gap-1 rounded-md bg-stone-50 p-3 sm:grid-cols-[150px_minmax(0,1fr)] sm:items-center">
      <dt className="flex items-center gap-2 text-sm font-medium text-stone-600">
        <Icon className="h-4 w-4" />
        {label}
      </dt>
      <dd className="min-w-0 break-words text-sm text-stone-950">{value}</dd>
    </div>
  );
}
