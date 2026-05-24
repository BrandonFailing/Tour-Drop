import { AlertCircle, CheckCircle2, Loader2, Radio, UploadCloud } from "lucide-react";
import type { AppStatus } from "../lib/types";

type Props = {
  status: AppStatus;
  message?: string;
};

const statusConfig = {
  idle: {
    icon: UploadCloud,
    label: "No tour loaded",
    className: "border-stone-200 bg-white text-stone-700",
  },
  importing: {
    icon: Loader2,
    label: "Importing...",
    className: "border-cyan-200 bg-cyan-50 text-cyan-900",
  },
  ready: {
    icon: CheckCircle2,
    label: "Tour ready",
    className: "border-emerald-200 bg-emerald-50 text-emerald-900",
  },
  running: {
    icon: Radio,
    label: "Server running",
    className: "border-amber-200 bg-amber-50 text-amber-950",
  },
  error: {
    icon: AlertCircle,
    label: "Error",
    className: "border-red-200 bg-red-50 text-red-950",
  },
};

export function StatusBanner({ status, message }: Props) {
  const config = statusConfig[status];
  const Icon = config.icon;

  return (
    <div className={`flex items-center gap-3 rounded-md border px-4 py-3 ${config.className}`}>
      <Icon className={`h-5 w-5 flex-none ${status === "importing" ? "animate-spin" : ""}`} />
      <div className="min-w-0">
        <p className="text-sm font-semibold">{config.label}</p>
        {message ? <p className="truncate text-sm opacity-80">{message}</p> : null}
      </div>
    </div>
  );
}
