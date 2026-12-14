import type {
  BoardData,
  BoardAdapter,
  BoardFreshness,
  BoardProject,
  BoardStageCount,
} from "./contracts";

export interface FakeBoardOptions {
  readonly stages?: BoardData["stages"];
  readonly projects?: readonly BoardProject[];
  readonly counts?: readonly BoardStageCount[];
  readonly totalProjects?: number;
  readonly truncated?: boolean;
  readonly freshness?: BoardFreshness;
}

const DEFAULT_FRESHNESS: BoardFreshness = {
  generatedAt: "2026-01-02T00:00:00Z",
  lastSuccessfulScanAt: null,
  lastSuccessfulGeneration: null,
  scannedRoots: 0,
  totalRoots: 0,
  cardLimit: 100,
};

const DEFAULT_STAGES: BoardData["stages"] = [
  {
    id: "ws_idea",
    name: "ideia",
    rankKey: 0,
    builtInKey: "idea",
    isTerminal: false,
  },
  {
    id: "ws_sketch",
    name: "esboço",
    rankKey: 1,
    builtInKey: "sketch",
    isTerminal: false,
  },
  {
    id: "ws_arrangement",
    name: "arranjo",
    rankKey: 2,
    builtInKey: "arrangement",
    isTerminal: false,
  },
  {
    id: "ws_mix",
    name: "mix",
    rankKey: 3,
    builtInKey: "mix",
    isTerminal: false,
  },
  {
    id: "ws_finished",
    name: "finalizada",
    rankKey: 4,
    builtInKey: "finished",
    isTerminal: true,
  },
];

export function createFakeBoardAdapter(
  options: FakeBoardOptions = {},
): BoardAdapter & {
  readonly calls: {
    readonly getBoard: number;
    readonly setStage: number;
    readonly setProgress: number;
  };
  /** Simulates one completed native scan for subscription tests. */
  triggerScanCompleted(): void;
} {
  let projects: BoardProject[] = [...(options.projects ?? [])];
  const stages = [...(options.stages ?? DEFAULT_STAGES)];
  const freshness = options.freshness ?? DEFAULT_FRESHNESS;
  const fixedCounts = options.counts;
  const fixedTotalProjects = options.totalProjects;
  const fixedTruncated = options.truncated;
  let setStageCalls = 0;
  let setProgressCalls = 0;
  let getBoardCalls = 0;
  let scanListener: (() => void) | null = null;

  const currentCounts = (): readonly BoardStageCount[] =>
    fixedCounts ??
    stages.map((stage) => ({
      stageId: stage.id,
      totalCount: projects.filter((project) => project.stageId === stage.id)
        .length,
    }));

  return {
    calls: {
      get getBoard() {
        return getBoardCalls;
      },
      get setStage() {
        return setStageCalls;
      },
      get setProgress() {
        return setProgressCalls;
      },
    },
    async getBoard() {
      await Promise.resolve();
      getBoardCalls += 1;
      const counts = currentCounts();
      const totalProjects =
        fixedTotalProjects ??
        counts.reduce((total, count) => total + count.totalCount, 0);
      const truncated =
        fixedTruncated ??
        counts.some((count) => count.totalCount > freshness.cardLimit);
      return {
        stages: [...stages],
        projects: [...projects],
        counts: [...counts],
        totalProjects,
        truncated,
        freshness: { ...freshness },
      };
    },
    subscribe(listener: () => void) {
      scanListener = listener;
      return () => {
        if (scanListener === listener) scanListener = null;
      };
    },
    triggerScanCompleted() {
      scanListener?.();
    },
    async setStage(projectFileId: string, stageId: string) {
      await Promise.resolve();
      setStageCalls += 1;
      const index = projects.findIndex(
        (project) => project.projectFileId === projectFileId,
      );
      if (index === -1 || !stages.some((stage) => stage.id === stageId)) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      const current = projects[index];
      if (current === undefined) throw new Error("missing board project");
      const next: BoardProject = { ...current, stageId };
      projects = [
        ...projects.slice(0, index),
        next,
        ...projects.slice(index + 1),
      ];
      return next;
    },
    async setProgress(projectFileId: string, progressPercent: number) {
      await Promise.resolve();
      setProgressCalls += 1;
      if (
        !Number.isInteger(progressPercent) ||
        progressPercent < 0 ||
        progressPercent > 100
      ) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("internal");
      }
      const index = projects.findIndex(
        (project) => project.projectFileId === projectFileId,
      );
      if (index === -1) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      const current = projects[index];
      if (current === undefined) throw new Error("missing board project");
      const next: BoardProject = { ...current, progressPercent };
      projects = [
        ...projects.slice(0, index),
        next,
        ...projects.slice(index + 1),
      ];
      return next;
    },
  };
}

export function makeBoardProject(
  overrides: Partial<BoardProject> & { readonly projectFileId: string },
): BoardProject {
  return {
    locationId: `location-${overrides.projectFileId}`,
    rootId: "root-1",
    rootDisplayName: "Projects",
    fileName: `${overrides.projectFileId}.flp`,
    relativePath: `${overrides.projectFileId}.flp`,
    byteSize: "1024",
    modifiedAt: "2026-01-02T00:00:00Z",
    presence: "present",
    stageId: "ws_idea",
    progressPercent: null,
    bpm: 128,
    flTimeMs: "11520000",
    ...overrides,
  };
}
