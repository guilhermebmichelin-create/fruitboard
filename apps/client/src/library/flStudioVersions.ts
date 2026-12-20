import type {
  LibraryScanAdapter,
  ProjectOpenActionResult,
  ProjectOpenRecord,
} from "./contracts";

export interface FlStudioVersion {
  readonly id: string;
  readonly name: string;
}

export interface FlStudioVersionList {
  readonly versions: readonly FlStudioVersion[];
  readonly lastSelectedVersionId: string | null;
}

/** Optional extension kept separate from the shared library contract. */
export interface FlStudioVersionAdapter {
  getFlStudioVersions(): Promise<FlStudioVersionList>;
  openInFlStudioVersion(
    record: ProjectOpenRecord,
    versionId: string,
  ): Promise<ProjectOpenActionResult>;
}

export function getFlStudioVersionAdapter(
  adapter: LibraryScanAdapter | undefined,
): FlStudioVersionAdapter | undefined {
  if (adapter === undefined) return undefined;
  const candidate = adapter as LibraryScanAdapter &
    Partial<FlStudioVersionAdapter>;
  if (
    typeof candidate.getFlStudioVersions !== "function" ||
    typeof candidate.openInFlStudioVersion !== "function"
  ) {
    return undefined;
  }
  return candidate as FlStudioVersionAdapter;
}

export function validFlStudioVersionId(value: string): boolean {
  return /^fls-[0-9a-f]{16}$/.test(value);
}
