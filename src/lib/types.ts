export type SourceType = "zip" | "folder";

export type TourInfo = {
  name: string;
  rootPath: string;
  indexPath: string;
  sourceType: SourceType;
  fileCount: number;
  detectedPlatform?: "cloudpano" | "generic";
  importedAt?: string;
};

export type CommandResult<T> = {
  success: boolean;
  data?: T;
  error?: string;
};

export type AppStatus = "idle" | "importing" | "ready" | "running" | "error";
