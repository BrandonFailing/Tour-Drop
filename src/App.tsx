import { open } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { useCallback, useEffect, useMemo, useState } from "react";
import { ActionButtons } from "./components/ActionButtons";
import { DropZone } from "./components/DropZone";
import { StatusBanner } from "./components/StatusBanner";
import { TourInfoCard } from "./components/TourInfoCard";
import {
  clearLastTour,
  importFolder,
  importZip,
  loadLastTour,
  openTour,
  stopServer,
} from "./lib/tauriCommands";
import type { AppStatus, CommandResult, TourInfo } from "./lib/types";

function App() {
  const [tour, setTour] = useState<TourInfo | null>(null);
  const [status, setStatus] = useState<AppStatus>("idle");
  const [message, setMessage] = useState<string>();
  const [localUrl, setLocalUrl] = useState<string>();

  const busy = status === "importing";
  const running = status === "running";
  const canOpen = Boolean(tour);

  useEffect(() => {
    loadLastTour()
      .then((result) => {
        if (result.success && result.data) {
          setTour(result.data);
          setStatus("ready");
          setMessage("Restored last loaded tour.");
        }
      })
      .catch(() => {
        setStatus("idle");
      });
  }, []);

  const handleResult = useCallback((result: CommandResult<TourInfo>, readyMessage: string) => {
    if (result.success && result.data) {
      setTour(result.data);
      setLocalUrl(undefined);
      setStatus("ready");
      setMessage(readyMessage);
      return;
    }

    setStatus("error");
    setMessage(result.error ?? "The tour could not be imported.");
  }, []);

  const importPath = useCallback(
    async (path: string) => {
      setStatus("importing");
      setMessage("Scanning tour files...");

      try {
        const isZip = path.toLowerCase().endsWith(".zip");
        const result = isZip ? await importZip(path) : await importFolder(path);
        handleResult(result, isZip ? "ZIP imported successfully." : "Folder imported successfully.");
      } catch (error) {
        setStatus("error");
        setMessage(error instanceof Error ? error.message : "The tour could not be imported.");
      }
    },
    [handleResult],
  );

  useEffect(() => {
    let unlisten: (() => void) | undefined;

    getCurrentWebview()
      .onDragDropEvent((event) => {
        if (event.payload.type === "drop" && event.payload.paths[0]) {
          void importPath(event.payload.paths[0]);
        }
      })
      .then((listener) => {
        unlisten = listener;
      })
      .catch(() => undefined);

    return () => {
      unlisten?.();
    };
  }, [importPath]);

  const chooseZip = useCallback(async () => {
    const selected = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "ZIP archive", extensions: ["zip"] }],
    });

    if (typeof selected === "string") {
      void importPath(selected);
    }
  }, [importPath]);

  const chooseFolder = useCallback(async () => {
    const selected = await open({
      multiple: false,
      directory: true,
    });

    if (typeof selected === "string") {
      void importPath(selected);
    }
  }, [importPath]);

  const handleOpenTour = useCallback(async () => {
    if (!tour) {
      return;
    }

    setMessage("Starting local server...");

    try {
      const result = await openTour(tour.rootPath);
      if (result.success && result.data) {
        setLocalUrl(result.data.url);
        setStatus("running");
        setMessage("Opened in your default browser.");
        return;
      }

      setStatus("error");
      setMessage(result.error ?? "Could not open the tour.");
    } catch (error) {
      setStatus("error");
      setMessage(error instanceof Error ? error.message : "Could not open the tour.");
    }
  }, [tour]);

  const handleClear = useCallback(async () => {
    await stopServer().catch(() => undefined);
    await clearLastTour().catch(() => undefined);
    setTour(null);
    setLocalUrl(undefined);
    setStatus("idle");
    setMessage(undefined);
  }, []);

  const statusMessage = useMemo(() => {
    if (message) {
      return message;
    }
    if (tour) {
      return "Ready to launch offline.";
    }
    return undefined;
  }, [message, tour]);

  return (
    <main className="min-h-screen bg-stone-100 text-stone-950">
      <div className="mx-auto flex min-h-screen w-full max-w-5xl flex-col px-5 py-8">
        <header className="mb-6">
          <h1 className="text-4xl font-bold tracking-normal text-stone-950">TourDrop</h1>
          <p className="mt-1 text-lg text-stone-600">Offline 360 Tour Launcher</p>
        </header>

        <div className="grid flex-1 gap-5">
          <DropZone disabled={busy} onDropPath={importPath} />
          <ActionButtons
            busy={busy}
            canOpen={canOpen}
            onChooseFolder={chooseFolder}
            onChooseZip={chooseZip}
            onClear={handleClear}
            onOpenTour={handleOpenTour}
            running={running}
          />
          <StatusBanner message={statusMessage} status={status} />
          <TourInfoCard localUrl={localUrl} tour={tour} />
        </div>
      </div>
    </main>
  );
}

export default App;
