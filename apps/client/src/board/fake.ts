import type { BoardData, BoardAdapter, BoardProject } from "./contracts";

export interface FakeBoardOptions {
  readonly stages?: BoardData["stages"];
  readonly projects?: readonly BoardProject[];
}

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
  readonly calls: { readonly setStage: number; readonly setProgress: number };
} {
  let projects: BoardProject[] = [...(options.projects ?? [])];
  const stages = [...(options.stages ?? DEFAULT_STAGES)];
  let setStageCalls = 0;
  let setProgressCalls = 0;

  return {
    calls: {
      get setStage() {
        return setStageCalls;
      },
      get setProgress() {
        return setProgressCalls;
      },
    },
    async getBoard() {
      await Promise.resolve();
      return { stages: [...stages], projects: [...projects] };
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
