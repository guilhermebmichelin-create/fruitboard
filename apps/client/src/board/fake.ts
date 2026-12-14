import {
  BOARD_STAGE_MAX_COUNT,
  BOARD_STAGE_NAME_MAX_LENGTH,
  JOURNAL_BODY_MAX_LENGTH,
  PROJECT_NOTE_BODY_MAX_LENGTH,
  PROJECT_NOTE_TITLE_MAX_LENGTH,
  type BoardData,
  type BoardAdapter,
  type BoardFreshness,
  type BoardProject,
  type BoardStage,
  type BoardStageCount,
  type JournalEntry,
  type JournalHistory,
  type JournalList,
  type JournalRevision,
  type ProjectNote,
} from "./contracts";

export interface FakeBoardOptions {
  readonly stages?: BoardData["stages"];
  readonly projects?: readonly BoardProject[];
  readonly counts?: readonly BoardStageCount[];
  readonly totalProjects?: number;
  readonly truncated?: boolean;
  readonly freshness?: BoardFreshness;
  /** Seeded notes keyed by projectFileId; unlisted files start empty. */
  readonly notes?: Readonly<Record<string, { title: string; body: string }>>;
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

async function fakeAdapterError(
  code: "conflict" | "internal" | "not_found",
): Promise<never> {
  const { LibraryAdapterError } = await import("../library/contracts");
  throw new LibraryAdapterError(code);
}

function hasControlCharacter(value: string): boolean {
  return [...value].some((character) => {
    const codePoint = character.codePointAt(0) ?? 0;
    return codePoint <= 0x1f || codePoint === 0x7f;
  });
}

function fakeStageName(name: string): string | null {
  const trimmed = name.trim();
  if (
    trimmed === "" ||
    [...trimmed].length > BOARD_STAGE_NAME_MAX_LENGTH ||
    hasControlCharacter(trimmed)
  ) {
    return null;
  }
  return trimmed;
}

export function createFakeBoardAdapter(
  options: FakeBoardOptions = {},
): BoardAdapter & {
  readonly calls: {
    readonly getBoard: number;
    readonly setStage: number;
    readonly setProgress: number;
    readonly createStage: number;
    readonly renameStage: number;
    readonly reorderStages: number;
    readonly deleteStage: number;
    readonly getProjectNote: number;
    readonly setProjectNote: number;
    readonly getJournal: number;
    readonly createJournalEntry: number;
    readonly updateJournalEntry: number;
    readonly getJournalHistory: number;
  };
  /** Simulates one completed native scan for subscription tests. */
  triggerScanCompleted(): void;
} {
  let projects: BoardProject[] = [...(options.projects ?? [])];
  let stages: BoardStage[] = [...(options.stages ?? DEFAULT_STAGES)].sort(
    (a, b) => a.rankKey - b.rankKey || (a.id < b.id ? -1 : 1),
  );
  const freshness = options.freshness ?? DEFAULT_FRESHNESS;
  const fixedCounts = options.counts;
  const fixedTotalProjects = options.totalProjects;
  const fixedTruncated = options.truncated;
  const notes = new Map<string, ProjectNote>(
    Object.entries(options.notes ?? {}).map(([projectFileId, note]) => [
      projectFileId,
      { projectFileId, ...note, updatedAtMs: 1_700_000_000_000 },
    ]),
  );
  let setStageCalls = 0;
  let setProgressCalls = 0;
  let getBoardCalls = 0;
  let createStageCalls = 0;
  let renameStageCalls = 0;
  let reorderStagesCalls = 0;
  let deleteStageCalls = 0;
  let customStageCounter = 0;
  let getProjectNoteCalls = 0;
  let setProjectNoteCalls = 0;
  let noteStamp = 1_700_000_000_000;
  let getJournalCalls = 0;
  let createJournalEntryCalls = 0;
  let updateJournalEntryCalls = 0;
  let getJournalHistoryCalls = 0;
  let scanListener: (() => void) | null = null;
  let journalSequence = 0;
  let journalStamp = 1_700_000_100_000;
  const journalEntries: JournalEntry[] = [];
  const journalRevisions: JournalRevision[] = [];

  const hasJournalProject = (projectFileId: string): boolean =>
    projects.some((project) => project.projectFileId === projectFileId);

  const orderedStages = (): readonly BoardStage[] =>
    [...stages]
      .sort((a, b) => a.rankKey - b.rankKey || (a.id < b.id ? -1 : 1))
      .map((stage) => ({ ...stage }));

  const currentCounts = (): readonly BoardStageCount[] =>
    fixedCounts ??
    stages.map((stage) => ({
      stageId: stage.id,
      totalCount: projects.filter((project) => project.stageId === stage.id)
        .length,
    }));

  const hasNoteProject = (projectFileId: string): boolean =>
    projects.some((project) => project.projectFileId === projectFileId);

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
      get createStage() {
        return createStageCalls;
      },
      get renameStage() {
        return renameStageCalls;
      },
      get reorderStages() {
        return reorderStagesCalls;
      },
      get deleteStage() {
        return deleteStageCalls;
      },
      get getProjectNote() {
        return getProjectNoteCalls;
      },
      get setProjectNote() {
        return setProjectNoteCalls;
      },
      get getJournal() {
        return getJournalCalls;
      },
      get createJournalEntry() {
        return createJournalEntryCalls;
      },
      get updateJournalEntry() {
        return updateJournalEntryCalls;
      },
      get getJournalHistory() {
        return getJournalHistoryCalls;
      },
    },
    async getProjectDetail(projectFileId: string) {
      await Promise.resolve();
      const versions = projects.filter(
        (project) => project.projectFileId === projectFileId,
      );
      const project = versions[0];
      if (project === undefined) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      return {
        project: { ...project },
        versions: versions.map((entry) => ({ ...entry })),
        stages: orderedStages(),
        freshness: { ...freshness },
      };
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
        stages: orderedStages(),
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
    async createStage(name: string) {
      await Promise.resolve();
      createStageCalls += 1;
      const trimmed = fakeStageName(name);
      if (trimmed === null) return fakeAdapterError("internal");
      if (stages.length >= BOARD_STAGE_MAX_COUNT) {
        return fakeAdapterError("conflict");
      }
      let id = "";
      do {
        customStageCounter += 1;
        id = `ws_custom_${customStageCounter}`;
      } while (stages.some((stage) => stage.id === id));
      const rankKey =
        stages.reduce((max, stage) => Math.max(max, stage.rankKey), -1) + 1;
      stages = [
        ...stages,
        { id, name: trimmed, rankKey, builtInKey: null, isTerminal: false },
      ];
      return orderedStages();
    },
    async renameStage(stageId: string, name: string) {
      await Promise.resolve();
      renameStageCalls += 1;
      const trimmed = fakeStageName(name);
      if (trimmed === null) return fakeAdapterError("internal");
      if (!stages.some((stage) => stage.id === stageId)) {
        return fakeAdapterError("not_found");
      }
      stages = stages.map((stage) =>
        stage.id === stageId ? { ...stage, name: trimmed } : stage,
      );
      return orderedStages();
    },
    async reorderStages(stageIds: readonly string[]) {
      await Promise.resolve();
      reorderStagesCalls += 1;
      if (stageIds.some((stageId) => !stages.some((s) => s.id === stageId))) {
        return fakeAdapterError("not_found");
      }
      if (
        new Set(stageIds).size !== stageIds.length ||
        stageIds.length !== stages.length
      ) {
        return fakeAdapterError("conflict");
      }
      stages = stages.map((stage) => ({
        ...stage,
        rankKey: stageIds.indexOf(stage.id),
      }));
      return orderedStages();
    },
    async deleteStage(stageId: string, replacementStageId: string | null) {
      await Promise.resolve();
      deleteStageCalls += 1;
      if (!stages.some((stage) => stage.id === stageId)) {
        return fakeAdapterError("not_found");
      }
      if (
        replacementStageId !== null &&
        !stages.some((stage) => stage.id === replacementStageId)
      ) {
        return fakeAdapterError("not_found");
      }
      if (replacementStageId === stageId || stages.length <= 1) {
        return fakeAdapterError("conflict");
      }
      if (
        replacementStageId === null &&
        projects.some((project) => project.stageId === stageId)
      ) {
        return fakeAdapterError("conflict");
      }
      if (replacementStageId !== null) {
        projects = projects.map((project) =>
          project.stageId === stageId
            ? { ...project, stageId: replacementStageId }
            : project,
        );
      }
      stages = stages.filter((stage) => stage.id !== stageId);
      return orderedStages();
    },
    async getProjectNote(projectFileId: string) {
      await Promise.resolve();
      getProjectNoteCalls += 1;
      if (!hasNoteProject(projectFileId)) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      return (
        notes.get(projectFileId) ?? {
          projectFileId,
          title: "",
          body: "",
          updatedAtMs: null,
        }
      );
    },
    async setProjectNote(projectFileId: string, title: string, body: string) {
      await Promise.resolve();
      setProjectNoteCalls += 1;
      if (
        !hasNoteProject(projectFileId) ||
        title.length > PROJECT_NOTE_TITLE_MAX_LENGTH ||
        body.length > PROJECT_NOTE_BODY_MAX_LENGTH
      ) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError(
          hasNoteProject(projectFileId) ? "internal" : "not_found",
        );
      }
      const trimmedTitle = title.trim();
      if (trimmedTitle === "" && body.trim() === "") {
        notes.delete(projectFileId);
        return {
          projectFileId,
          title: "",
          body: "",
          updatedAtMs: null,
        } satisfies ProjectNote;
      }
      noteStamp += 1_000;
      const saved: ProjectNote = {
        projectFileId,
        title: trimmedTitle,
        body,
        updatedAtMs: noteStamp,
      };
      notes.set(projectFileId, saved);
      return saved;
    },
    async getJournal(projectFileId: string): Promise<JournalList> {
      await Promise.resolve();
      getJournalCalls += 1;
      if (!hasJournalProject(projectFileId)) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      const entries = journalEntries
        .filter((entry) => entry.projectFileId === projectFileId)
        .sort(
          (a, b) => a.occurredAtMs - b.occurredAtMs || (a.id < b.id ? -1 : 1),
        )
        .map((entry) => ({ ...entry }));
      return {
        entries,
        totalEntries: entries.length,
        truncated: false,
      };
    },
    async createJournalEntry(
      projectFileId: string,
      occurredAtMs: number,
      body: string,
    ): Promise<JournalEntry> {
      await Promise.resolve();
      createJournalEntryCalls += 1;
      const { LibraryAdapterError } = await import("../library/contracts");
      if (!hasJournalProject(projectFileId)) {
        throw new LibraryAdapterError("not_found");
      }
      if (
        !Number.isSafeInteger(occurredAtMs) ||
        occurredAtMs < 0 ||
        body.length > JOURNAL_BODY_MAX_LENGTH ||
        body.includes("\0") ||
        body.trim() === ""
      ) {
        throw new LibraryAdapterError("internal");
      }
      journalSequence += 1;
      journalStamp += 1_000;
      const entry: JournalEntry = {
        id: `journal-${journalSequence}`,
        projectFileId,
        occurredAtMs,
        body,
        createdAtMs: journalStamp,
        updatedAtMs: journalStamp,
      };
      journalEntries.push(entry);
      journalRevisions.push({
        id: `journal-revision-${journalSequence}-1`,
        journalEntryId: entry.id,
        revisionNumber: 1,
        body,
        occurredAtMs,
        createdAtMs: journalStamp,
      });
      return { ...entry };
    },
    async updateJournalEntry(
      entryId: string,
      occurredAtMs: number,
      body: string,
    ): Promise<JournalEntry> {
      await Promise.resolve();
      updateJournalEntryCalls += 1;
      const { LibraryAdapterError } = await import("../library/contracts");
      const index = journalEntries.findIndex((entry) => entry.id === entryId);
      if (index === -1) throw new LibraryAdapterError("not_found");
      if (
        !Number.isSafeInteger(occurredAtMs) ||
        occurredAtMs < 0 ||
        body.length > JOURNAL_BODY_MAX_LENGTH ||
        body.includes("\0") ||
        body.trim() === ""
      ) {
        throw new LibraryAdapterError("internal");
      }
      const current = journalEntries[index];
      if (current === undefined) throw new Error("missing journal entry");
      if (current.occurredAtMs === occurredAtMs && current.body === body) {
        return { ...current };
      }
      journalSequence += 1;
      journalStamp += 1_000;
      const revisionNumber =
        journalRevisions.filter(
          (revision) => revision.journalEntryId === entryId,
        ).length + 1;
      journalRevisions.push({
        id: `journal-revision-${journalSequence}-${revisionNumber}`,
        journalEntryId: entryId,
        revisionNumber,
        body,
        occurredAtMs,
        createdAtMs: journalStamp,
      });
      const next: JournalEntry = {
        ...current,
        occurredAtMs,
        body,
        updatedAtMs: journalStamp,
      };
      journalEntries[index] = next;
      return { ...next };
    },
    async getJournalHistory(entryId: string): Promise<JournalHistory> {
      await Promise.resolve();
      getJournalHistoryCalls += 1;
      const entry = journalEntries.find((item) => item.id === entryId);
      if (entry === undefined) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      const revisions = journalRevisions
        .filter((revision) => revision.journalEntryId === entryId)
        .sort((a, b) => a.revisionNumber - b.revisionNumber)
        .map((revision) => ({ ...revision }));
      return {
        entry: { ...entry },
        revisions,
        totalRevisions: revisions.length,
        truncated: false,
      };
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
