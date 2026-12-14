export type BoardPresence = "present" | "missing";

export interface BoardStage {
  readonly id: string;
  readonly name: string;
  readonly rankKey: number;
  readonly builtInKey: string;
  readonly isTerminal: boolean;
}

export interface BoardProject {
  readonly locationId: string;
  readonly projectFileId: string;
  readonly rootId: string;
  readonly rootDisplayName: string;
  readonly fileName: string;
  readonly relativePath: string;
  readonly byteSize: string;
  readonly modifiedAt: string;
  readonly presence: BoardPresence;
  readonly stageId: string;
  readonly progressPercent: number | null;
  readonly bpm: number | null;
  readonly flTimeMs: string | null;
}

export interface BoardData {
  readonly stages: readonly BoardStage[];
  readonly projects: readonly BoardProject[];
}

export interface BoardAdapter {
  getBoard(): Promise<BoardData>;
  setStage(projectFileId: string, stageId: string): Promise<BoardProject>;
  setProgress(
    projectFileId: string,
    progressPercent: number,
  ): Promise<BoardProject>;
}

export class BoardAdapterError extends Error {
  readonly code: string;
  constructor(code: string) {
    super(code);
    this.name = "BoardAdapterError";
    this.code = code;
  }
}

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null;

const isNonEmptyString = (value: unknown): value is string =>
  typeof value === "string" && value.length > 0;

export function parseBoardStage(value: unknown): BoardStage {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const { id, name, rankKey, builtInKey, isTerminal } = value;
  if (
    !isNonEmptyString(id) ||
    !isNonEmptyString(name) ||
    typeof rankKey !== "number" ||
    !Number.isSafeInteger(rankKey) ||
    rankKey < 0 ||
    !isNonEmptyString(builtInKey) ||
    typeof isTerminal !== "boolean"
  ) {
    throw new BoardAdapterError("internal");
  }
  return { id, name, rankKey, builtInKey, isTerminal };
}

export function parseBoardProject(value: unknown): BoardProject {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const locationId = value["locationId"];
  const projectFileId = value["projectFileId"];
  const rootId = value["rootId"];
  const rootDisplayName = value["rootDisplayName"];
  const fileName = value["fileName"];
  const relativePath = value["relativePath"];
  const byteSize = value["byteSize"];
  const modifiedAt = value["modifiedAt"];
  const presence = value["presence"];
  const stageId = value["stageId"];
  const progressPercent = value["progressPercent"];
  const bpm = value["bpm"];
  const flTimeMs = value["flTimeMs"];
  if (
    !isNonEmptyString(locationId) ||
    !isNonEmptyString(projectFileId) ||
    !isNonEmptyString(rootId) ||
    !isNonEmptyString(rootDisplayName) ||
    !isNonEmptyString(fileName) ||
    !isNonEmptyString(relativePath) ||
    typeof byteSize !== "string" ||
    !/^(0|[1-9]\d*)$/.test(byteSize) ||
    typeof modifiedAt !== "string" ||
    modifiedAt.length === 0 ||
    (presence !== "present" && presence !== "missing") ||
    !isNonEmptyString(stageId)
  ) {
    throw new BoardAdapterError("internal");
  }
  if (
    progressPercent !== null &&
    (typeof progressPercent !== "number" ||
      !Number.isInteger(progressPercent) ||
      progressPercent < 0 ||
      progressPercent > 100)
  ) {
    throw new BoardAdapterError("internal");
  }
  if (
    bpm !== null &&
    (typeof bpm !== "number" || !Number.isFinite(bpm) || bpm < 0 || bpm > 999)
  ) {
    throw new BoardAdapterError("internal");
  }
  if (
    flTimeMs !== null &&
    (typeof flTimeMs !== "string" || !/^(0|[1-9]\d*)$/.test(flTimeMs))
  ) {
    throw new BoardAdapterError("internal");
  }
  return {
    locationId,
    projectFileId,
    rootId,
    rootDisplayName,
    fileName,
    relativePath,
    byteSize,
    modifiedAt,
    presence,
    stageId,
    progressPercent,
    bpm,
    flTimeMs,
  };
}

export function parseBoardData(value: unknown): BoardData {
  if (!isRecord(value)) throw new BoardAdapterError("internal");
  const { stages, projects } = value;
  if (!Array.isArray(stages) || !Array.isArray(projects)) {
    throw new BoardAdapterError("internal");
  }
  return {
    stages: stages.map(parseBoardStage),
    projects: projects.map(parseBoardProject),
  };
}

export function groupBoardProjects(
  stages: readonly BoardStage[],
  projects: readonly BoardProject[],
): ReadonlyMap<string, readonly BoardProject[]> {
  const ordered = [...stages].sort(
    (a, b) => a.rankKey - b.rankKey || (a.id < b.id ? -1 : 1),
  );
  const groups = new Map<string, BoardProject[]>();
  for (const stage of ordered) groups.set(stage.id, []);
  for (const project of projects) {
    const bucket = groups.get(project.stageId);
    if (bucket !== undefined) bucket.push(project);
    else {
      // Unknown stage (tampered ledger) falls back to the first lane so the
      // card is never hidden; the native default is ideia.
      const first = ordered[0];
      if (first !== undefined) groups.get(first.id)?.push(project);
    }
  }
  for (const bucket of groups.values()) {
    bucket.sort((a, b) =>
      a.fileName.toLowerCase() < b.fileName.toLowerCase()
        ? -1
        : a.fileName.toLowerCase() > b.fileName.toLowerCase()
          ? 1
          : a.locationId < b.locationId
            ? -1
            : 1,
    );
  }
  return groups;
}

export function filterBoardProjects(
  projects: readonly BoardProject[],
  search: string,
  presence: BoardPresence | null,
): readonly BoardProject[] {
  const term = search.trim().toLowerCase().replaceAll("\\", "/");
  return projects.filter(
    (project) =>
      (presence === null || project.presence === presence) &&
      (term === "" ||
        project.fileName.toLowerCase().includes(term) ||
        project.relativePath
          .replaceAll("\\", "/")
          .toLowerCase()
          .includes(term)),
  );
}

export function nextStageId(
  stages: readonly BoardStage[],
  stageId: string,
): string | null {
  const ordered = [...stages].sort((a, b) => a.rankKey - b.rankKey);
  const index = ordered.findIndex((stage) => stage.id === stageId);
  if (index === -1 || index + 1 >= ordered.length) return null;
  return ordered[index + 1]?.id ?? null;
}

export function formatBoardMeta(project: BoardProject): string {
  const bpm = project.bpm === null ? "— bpm" : `${project.bpm} bpm`;
  const time =
    project.flTimeMs === null
      ? "— no fl"
      : `${formatFlTime(project.flTimeMs)} no fl`;
  return `${bpm} · ${time}`;
}

export function formatFlTime(flTimeMs: string): string {
  const totalMs = Number(flTimeMs);
  if (!Number.isSafeInteger(totalMs) || totalMs < 0) return "—";
  const totalSeconds = Math.floor(totalMs / 1000);
  const hours = Math.floor(totalSeconds / 3600);
  const minutes = Math.floor((totalSeconds % 3600) / 60);
  const seconds = totalSeconds % 60;
  if (hours > 0) return `${hours}h${String(minutes).padStart(2, "0")}`;
  if (minutes > 0) return `${minutes}min`;
  return `${seconds}s`;
}

export function progressSegments(progress: number | null): readonly boolean[] {
  const filled = progress === null ? 0 : Math.round(progress / 10);
  return Array.from({ length: 10 }, (_, index) => index < filled);
}
