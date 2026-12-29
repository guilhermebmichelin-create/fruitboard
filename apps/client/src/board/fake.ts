import {
  BOARD_STAGE_MAX_COUNT,
  BOARD_STAGE_NAME_MAX_LENGTH,
  JOURNAL_BODY_MAX_LENGTH,
  PROJECT_NOTE_BODY_MAX_LENGTH,
  PROJECT_NOTE_DOCUMENT_VERSION,
  PROJECT_NOTE_HISTORY_PAGE_LIMIT,
  PROJECT_NOTE_TITLE_MAX_LENGTH,
  PROJECT_TASK_NOTES_MAX_LENGTH,
  PROJECT_TASK_TITLE_MAX_LENGTH,
  applyBoardFilters,
  isProtectedBoardStage,
  normalizeBoardTag,
  normalizeManualGenres,
  validateBoardTags,
  type BoardData,
  type BoardAdapter,
  type BoardFieldPatch,
  type BoardFreshness,
  type BoardProject,
  type BoardStage,
  type BoardStageCount,
  type JournalEntry,
  type JournalHistory,
  type JournalList,
  type JournalRevision,
  type FileGenreStatus,
  type ProjectGenre,
  type ProjectNote,
  type ProjectNoteHistory,
  type ProjectNoteRevision,
  type ProjectTask,
  type TaskList,
} from "./contracts";
import { escapeV1ProjectNoteBody } from "./projectNoteFormat";
import { createFakeProjectNoteSearch } from "./fakeNoteSearch";
import {
  hasNoteSearch,
  notifyProjectNoteChanged,
  validNoteSearch,
} from "./noteSearch";
import type { TimelineCursor, TimelineEvent, TimelinePage } from "./timeline";

export interface FakeTaskSeed {
  readonly id?: string;
  readonly title: string;
  readonly notes?: string;
  readonly completedAtMs?: number | null;
  readonly dueDateMs?: number | null;
}

export function createFakeProjectArchive() {
  const projectIds = new Set<string>();
  let revision = 0;
  return {
    get revision() {
      return revision;
    },
    has(projectFileId: string) {
      return projectIds.has(projectFileId);
    },
    set(projectFileId: string, archived: boolean) {
      if (projectIds.has(projectFileId) === archived) return;
      if (archived) projectIds.add(projectFileId);
      else projectIds.delete(projectFileId);
      revision++;
    },
  };
}

/** Seeded genre state for one logical project; unlisted projects are unknown. */
export interface FakeGenreSeed {
  readonly fileGenreStatus?: FileGenreStatus;
  readonly fileGenre?: string | null;
  readonly manualGenres?: readonly string[];
}

export interface FakeBoardOptions {
  readonly projectArchive?: ReturnType<typeof createFakeProjectArchive>;
  readonly projectNoteSearch?: ReturnType<typeof createFakeProjectNoteSearch>;
  readonly stages?: BoardData["stages"];
  readonly projects?: readonly BoardProject[];
  readonly counts?: readonly BoardStageCount[];
  readonly totalProjects?: number;
  readonly truncated?: boolean;
  readonly freshness?: BoardFreshness;
  /** Seeded notes keyed by projectFileId; unlisted files start empty. */
  readonly notes?: Readonly<
    Record<string, { title: string; body: string; documentVersion?: number }>
  >;
  /** Per-read history page size for tests; defaults to the native 500 cap. */
  readonly noteHistoryPageSize?: number;
  /** Seeded checklists keyed by projectFileId; unlisted files start empty. */
  readonly tasks?: Readonly<Record<string, readonly FakeTaskSeed[]>>;
  /** Pre-seeded per-project history, newest first. */
  readonly timelines?: Readonly<Record<string, readonly TimelineEvent[]>>;
  readonly timelinePageSize?: number;
  /** Seeded genre state keyed by logical projectId. */
  readonly genres?: Readonly<Record<string, FakeGenreSeed>>;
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
    readonly getProjectNoteHistory: number;
    readonly restoreProjectNoteRevision: number;
    readonly getJournal: number;
    readonly createJournalEntry: number;
    readonly updateJournalEntry: number;
    readonly getJournalHistory: number;
    readonly deleteJournalEntry: number;
    readonly restoreJournalEntry: number;
    readonly purgeJournalEntry: number;
    readonly removeJournalRevision: number;
    readonly listProjectTasks: number;
    readonly addProjectTask: number;
    readonly updateProjectTask: number;
    readonly setTaskCompleted: number;
    readonly deleteProjectTask: number;
    readonly reorderProjectTasks: number;
    readonly setFields: number;
    readonly setTags: number;
    readonly getTimeline: number;
    readonly getProjectGenre: number;
    readonly setManualGenres: number;
  };
  /** Simulates one completed native scan for subscription tests. */
  triggerScanCompleted(): void;
} {
  const archive = options.projectArchive ?? createFakeProjectArchive();
  const noteSearch = options.projectNoteSearch ?? createFakeProjectNoteSearch();
  let projects: BoardProject[] = [...(options.projects ?? [])];
  let stages: BoardStage[] = [...(options.stages ?? DEFAULT_STAGES)].sort(
    (a, b) => a.rankKey - b.rankKey || (a.id < b.id ? -1 : 1),
  );
  const freshness = options.freshness ?? DEFAULT_FRESHNESS;
  const fixedCounts = options.counts;
  const fixedTotalProjects = options.totalProjects;
  const fixedTruncated = options.truncated;
  const noteHistoryPageSize =
    options.noteHistoryPageSize ?? PROJECT_NOTE_HISTORY_PAGE_LIMIT;
  const noteRevisions = new Map<string, ProjectNoteRevision[]>();
  for (const [projectFileId, note] of Object.entries(options.notes ?? {})) {
    noteSearch.set({
      projectFileId,
      title: note.title.trim(),
      body: note.body,
      documentVersion: note.documentVersion ?? 2,
    });
    noteRevisions.set(projectFileId, [
      {
        id: `note-revision-${projectFileId}-1`,
        projectFileId,
        revisionNumber: 1,
        title: note.title.trim(),
        body: note.body,
        // Seeded notes default to the current v2 document version (the
        // post-migration state). Pass documentVersion: 1 to seed a literal
        // v1 snapshot for history/restore tests.
        documentVersion: note.documentVersion ?? 2,
        createdAtMs: 1_700_000_000_000,
      },
    ]);
  }
  // Genre state mirrors SQLite migration 036: the saved FLP genre wins
  // while present, manual choices stay underneath, and unanalyzed files
  // stay unknown rather than confirmed-empty.
  interface GenreState {
    fileGenreStatus: FileGenreStatus;
    fileGenre: string | null;
    manualGenres: string[];
  }
  const genreState = new Map<string, GenreState>();
  for (const [projectId, seed] of Object.entries(options.genres ?? {})) {
    const fileGenre =
      seed.fileGenreStatus === "present" && seed.fileGenre?.trim()
        ? seed.fileGenre.trim()
        : null;
    genreState.set(projectId, {
      fileGenreStatus: fileGenre
        ? "present"
        : (seed.fileGenreStatus ?? "unknown") === "confirmed-empty"
          ? "confirmed-empty"
          : "unknown",
      fileGenre,
      manualGenres: [...(normalizeManualGenres(seed.manualGenres ?? []) ?? [])],
    });
  }
  const knownGenreProjects = new Set<string>([
    ...genreState.keys(),
    ...projects.map((project) => project.projectFileId),
  ]);
  const resolveGenre = (projectId: string): ProjectGenre => {
    const state = genreState.get(projectId) ?? {
      fileGenreStatus: "unknown" as FileGenreStatus,
      fileGenre: null,
      manualGenres: [] as string[],
    };
    const effectiveSource =
      state.fileGenre !== null
        ? ("file" as const)
        : state.manualGenres.length > 0
          ? ("manual" as const)
          : ("none" as const);
    return {
      projectId,
      fileGenreStatus: state.fileGenreStatus,
      fileGenre: state.fileGenre,
      manualGenres: [...state.manualGenres],
      effectiveSource,
      effectiveGenres:
        effectiveSource === "file"
          ? [state.fileGenre as string]
          : effectiveSource === "manual"
            ? [...state.manualGenres]
            : [],
    };
  };
  const timelinePageSize = options.timelinePageSize ?? 50;
  const timelines = new Map<string, TimelineEvent[]>(
    Object.entries(options.timelines ?? {}).map(([fileId, events]) => [
      fileId,
      [...events],
    ]),
  );
  // Synthetic timeline clock: every fake mutation advances one second past
  // the default freshness instant so appended entries stay newest-first.
  let timelineTick = 0;
  const nextOccurredAt = (): string => {
    timelineTick += 1;
    return new Date(
      Date.parse(DEFAULT_FRESHNESS.generatedAt) + timelineTick * 1000,
    ).toISOString();
  };
  let eventSequence = 0;
  const recordTimelineEvent = (event: TimelineEvent): void => {
    const entries = timelines.get(event.projectFileId) ?? [];
    timelines.set(event.projectFileId, [event, ...entries]);
  };
  const makeTimelineEvent = (
    projectFileId: string,
    detail: TimelineEvent["detail"],
    actor: TimelineEvent["actor"],
  ): TimelineEvent => {
    eventSequence += 1;
    return {
      id: `fake-event-${eventSequence}`,
      projectFileId,
      eventType: detail.kind,
      occurredAt: nextOccurredAt(),
      actor,
      detail,
      sourceId: null,
    };
  };
  let setStageCalls = 0;
  let setProgressCalls = 0;
  let setFieldsCalls = 0;
  let setTagsCalls = 0;
  let getProjectGenreCalls = 0;
  let setManualGenresCalls = 0;
  let getBoardCalls = 0;
  let createStageCalls = 0;
  let renameStageCalls = 0;
  let reorderStagesCalls = 0;
  let deleteStageCalls = 0;
  let customStageCounter = 0;
  let getProjectNoteCalls = 0;
  let setProjectNoteCalls = 0;
  let getProjectNoteHistoryCalls = 0;
  let restoreProjectNoteRevisionCalls = 0;
  let noteStamp = 1_700_000_000_000;
  let getJournalCalls = 0;
  let createJournalEntryCalls = 0;
  let updateJournalEntryCalls = 0;
  let getJournalHistoryCalls = 0;
  let deleteJournalEntryCalls = 0;
  let restoreJournalEntryCalls = 0;
  let purgeJournalEntryCalls = 0;
  let removeJournalRevisionCalls = 0;
  let getTimelineCalls = 0;
  let scanListener: (() => void) | null = null;
  let journalSequence = 0;
  let journalStamp = 1_700_000_100_000;
  const journalEntries: JournalEntry[] = [];
  const journalRevisions: JournalRevision[] = [];

  const hasJournalProject = (projectFileId: string): boolean =>
    projects.some((project) => project.projectFileId === projectFileId);

  let listTasksCalls = 0;
  let addTaskCalls = 0;
  let updateTaskCalls = 0;
  let completeTaskCalls = 0;
  let deleteTaskCalls = 0;
  let reorderTasksCalls = 0;
  let taskSequence = 0;
  let taskStamp = 1_700_000_000_000;

  const checklists = new Map<string, ProjectTask[]>(
    Object.entries(options.tasks ?? {}).map(([projectFileId, seeds]) => [
      projectFileId,
      seeds.map((seed, index) => ({
        id: seed.id ?? `task-${projectFileId}-${index}`,
        projectFileId,
        title: seed.title,
        notes: seed.notes ?? "",
        completedAtMs: seed.completedAtMs ?? null,
        dueDateMs: seed.dueDateMs ?? null,
        rankKey: index,
        createdAtMs: 1_700_000_000_000,
        updatedAtMs: 1_700_000_000_000,
      })),
    ]),
  );

  const hasTaskProject = (projectFileId: string): boolean =>
    projects.some((project) => project.projectFileId === projectFileId);

  const summarize = (
    projectFileId: string,
    tasks: readonly ProjectTask[],
  ): TaskList => ({
    projectFileId,
    tasks: [...tasks],
    totalCount: tasks.length,
    completedCount: tasks.filter((task) => task.completedAtMs !== null).length,
  });

  const findTask = (
    taskId: string,
  ): { projectFileId: string; index: number } | null => {
    for (const [projectFileId, tasks] of checklists) {
      const index = tasks.findIndex((task) => task.id === taskId);
      if (index !== -1) return { projectFileId, index };
    }
    return null;
  };

  const orderedStages = (): readonly BoardStage[] =>
    [...stages]
      .sort((a, b) => a.rankKey - b.rankKey || (a.id < b.id ? -1 : 1))
      .map((stage) => ({ ...stage }));

  const orderedTimeline = (projectFileId: string): TimelineEvent[] =>
    [...(timelines.get(projectFileId) ?? [])].sort(
      (a, b) =>
        Date.parse(b.occurredAt) - Date.parse(a.occurredAt) ||
        (a.id < b.id ? 1 : a.id > b.id ? -1 : 0),
    );

  const currentCounts = (): readonly BoardStageCount[] =>
    fixedCounts ??
    stages.map((stage) => ({
      stageId: stage.id,
      totalCount: projects.filter((project) => project.stageId === stage.id)
        .length,
    }));

  const hasNoteProject = (projectFileId: string): boolean =>
    projects.some((project) => project.projectFileId === projectFileId);

  const currentNote = (
    projectFileId: string,
    revisionList: ProjectNoteRevision[],
  ): ProjectNote => {
    const latest = revisionList[revisionList.length - 1];
    if (latest === undefined) {
      return {
        projectFileId,
        title: "",
        body: "",
        updatedAtMs: null,
        revisionNumber: 0,
        documentVersion: PROJECT_NOTE_DOCUMENT_VERSION,
      };
    }
    return {
      projectFileId,
      title: latest.title,
      body: latest.body,
      updatedAtMs: latest.createdAtMs,
      revisionNumber: latest.revisionNumber,
      documentVersion: latest.documentVersion,
    };
  };

  const appendNoteRevision = (
    projectFileId: string,
    revisionList: ProjectNoteRevision[],
    title: string,
    body: string,
  ): ProjectNote => {
    noteStamp += 1_000;
    const previous = revisionList[revisionList.length - 1];
    const revisionNumber = (previous?.revisionNumber ?? 0) + 1;
    revisionList.push({
      id: `note-revision-${projectFileId}-${revisionNumber}`,
      projectFileId,
      revisionNumber,
      title,
      body,
      // New saves, clears, and restores write the current document
      // version (2), mirroring the native writer.
      documentVersion: PROJECT_NOTE_DOCUMENT_VERSION,
      createdAtMs: noteStamp,
    });
    const note = currentNote(projectFileId, revisionList);
    noteSearch.set(note);
    notifyProjectNoteChanged();
    return note;
  };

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
      get getProjectNoteHistory() {
        return getProjectNoteHistoryCalls;
      },
      get restoreProjectNoteRevision() {
        return restoreProjectNoteRevisionCalls;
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
      get deleteJournalEntry() {
        return deleteJournalEntryCalls;
      },
      get restoreJournalEntry() {
        return restoreJournalEntryCalls;
      },
      get purgeJournalEntry() {
        return purgeJournalEntryCalls;
      },
      get removeJournalRevision() {
        return removeJournalRevisionCalls;
      },
      get listProjectTasks() {
        return listTasksCalls;
      },
      get addProjectTask() {
        return addTaskCalls;
      },
      get updateProjectTask() {
        return updateTaskCalls;
      },
      get setTaskCompleted() {
        return completeTaskCalls;
      },
      get deleteProjectTask() {
        return deleteTaskCalls;
      },
      get reorderProjectTasks() {
        return reorderTasksCalls;
      },
      get setFields() {
        return setFieldsCalls;
      },
      get setTags() {
        return setTagsCalls;
      },
      get getProjectGenre() {
        return getProjectGenreCalls;
      },
      get setManualGenres() {
        return setManualGenresCalls;
      },
      get getTimeline() {
        return getTimelineCalls;
      },
    },
    async getProjectDetail(projectFileId: string) {
      await Promise.resolve();
      const versions = projects
        .filter((project) => project.projectFileId === projectFileId)
        .sort(
          (left, right) =>
            (left.relativePath < right.relativePath
              ? -1
              : left.relativePath > right.relativePath
                ? 1
                : 0) ||
            (left.locationId < right.locationId
              ? -1
              : left.locationId > right.locationId
                ? 1
                : 0),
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
    async setProjectArchived(projectFileId, archived) {
      if (!hasNoteProject(projectFileId)) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      archive.set(projectFileId, archived);
    },
    async getBoard(filters) {
      await Promise.resolve();
      getBoardCalls += 1;
      if (!validNoteSearch(filters?.noteSearch))
        return fakeAdapterError("internal");
      const active =
        filters !== undefined &&
        (filters.search.trim() !== "" ||
          hasNoteSearch(filters.noteSearch ?? "") ||
          (filters.query ?? "").trim() !== "" ||
          filters.presence !== null ||
          filters.stageId !== null ||
          filters.favoritesOnly ||
          filters.tags.length > 0 ||
          (filters.albums?.length ?? 0) > 0 ||
          (filters.genres?.length ?? 0) > 0 ||
          filters.rating != null ||
          filters.priority != null ||
          filters.disposition != null);
      const archived = filters?.archiveScope === "archived";
      const scoped = projects.filter(
        (project) => archive.has(project.projectFileId) === archived,
      );
      const matchesNote = noteSearch.matches(filters?.noteSearch);
      const matching = active
        ? applyBoardFilters(scoped, filters, stages).filter((project) =>
            matchesNote(project.projectFileId),
          )
        : scoped;
      const scopeChanged = archived || archive.revision !== 0;
      const counts =
        active || scopeChanged
          ? stages.map((stage) => ({
              stageId: stage.id,
              totalCount: matching.filter(
                (project) => project.stageId === stage.id,
              ).length,
            }))
          : currentCounts();
      const totalProjects = scopeChanged
        ? scoped.length
        : (fixedTotalProjects ??
          currentCounts().reduce(
            (total, count) => total + count.totalCount,
            0,
          ));
      const matchedProjects = counts.reduce(
        (total, count) => total + count.totalCount,
        0,
      );
      const truncated =
        (active || scopeChanged ? undefined : fixedTruncated) ??
        counts.some((count) => count.totalCount > freshness.cardLimit);
      return {
        stages: orderedStages(),
        projects: [...matching],
        counts: [...counts],
        totalProjects,
        matchedProjects,
        truncated,
        freshness: { ...freshness },
      };
    },
    async getTimeline(
      projectFileId: string,
      cursor?: TimelineCursor,
    ): Promise<TimelinePage> {
      await Promise.resolve();
      getTimelineCalls += 1;
      if (
        !projects.some((project) => project.projectFileId === projectFileId)
      ) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      let ordered = orderedTimeline(projectFileId);
      if (cursor !== undefined) {
        const atMs = Number(cursor.occurredAtMs);
        ordered = ordered.filter((event) => {
          const eventMs = Date.parse(event.occurredAt);
          return eventMs < atMs || (eventMs === atMs && event.id < cursor.id);
        });
      }
      const events = ordered.slice(0, timelinePageSize);
      return {
        events,
        totalCount: orderedTimeline(projectFileId).length,
        hasMore: ordered.length > events.length,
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
      const current = projects.find(
        (project) => project.projectFileId === projectFileId,
      );
      if (
        current === undefined ||
        !stages.some((stage) => stage.id === stageId)
      ) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      if (current.stageId !== stageId) {
        recordTimelineEvent(
          makeTimelineEvent(
            projectFileId,
            {
              kind: "stage_changed",
              fromStageId: current.stageId,
              toStageId: stageId,
            },
            "local_user",
          ),
        );
      }
      projects = projects.map((project) =>
        project.projectFileId === projectFileId
          ? { ...project, stageId }
          : project,
      );
      return { ...current, stageId };
    },
    async setProgress(projectFileId: string, progressPercent: number | null) {
      await Promise.resolve();
      setProgressCalls += 1;
      if (
        progressPercent !== null &&
        (!Number.isInteger(progressPercent) ||
          progressPercent < 0 ||
          progressPercent > 100)
      ) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("internal");
      }
      const current = projects.find(
        (project) => project.projectFileId === projectFileId,
      );
      if (current === undefined) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      if (current.progressPercent !== progressPercent) {
        recordTimelineEvent(
          makeTimelineEvent(
            projectFileId,
            {
              kind: "progress_changed",
              fromProgress: current.progressPercent,
              toProgress: progressPercent,
            },
            "local_user",
          ),
        );
      }
      projects = projects.map((project) =>
        project.projectFileId === projectFileId
          ? { ...project, progressPercent }
          : project,
      );
      return { ...current, progressPercent };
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
      const target = stages.find((stage) => stage.id === stageId);
      if (!target) {
        return fakeAdapterError("not_found");
      }
      if (isProtectedBoardStage(target)) {
        return fakeAdapterError("conflict");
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
        for (const project of projects) {
          if (project.stageId === stageId) {
            recordTimelineEvent(
              makeTimelineEvent(
                project.projectFileId,
                {
                  kind: "stage_changed",
                  fromStageId: stageId,
                  toStageId: replacementStageId,
                },
                "local_user",
              ),
            );
          }
        }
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
        return await fakeAdapterError("not_found");
      }
      return currentNote(projectFileId, noteRevisions.get(projectFileId) ?? []);
    },
    async setProjectNote(
      projectFileId: string,
      title: string,
      body: string,
      baseRevision: number,
    ) {
      await Promise.resolve();
      setProjectNoteCalls += 1;
      if (!hasNoteProject(projectFileId)) {
        return await fakeAdapterError("not_found");
      }
      if (
        title.length > PROJECT_NOTE_TITLE_MAX_LENGTH ||
        body.length > PROJECT_NOTE_BODY_MAX_LENGTH ||
        !Number.isSafeInteger(baseRevision) ||
        baseRevision < 0
      ) {
        return await fakeAdapterError("internal");
      }
      const revisionList = noteRevisions.get(projectFileId) ?? [];
      const latest = currentNote(projectFileId, revisionList);
      if (baseRevision !== latest.revisionNumber) {
        return await fakeAdapterError("conflict");
      }
      const trimmedTitle = title.trim();
      const isClear = trimmedTitle === "" && body.trim() === "";
      const nextTitle = isClear ? "" : trimmedTitle;
      const nextBody = isClear ? "" : body;
      if (latest.title === nextTitle && latest.body === nextBody) {
        return latest;
      }
      if (!noteRevisions.has(projectFileId)) {
        noteRevisions.set(projectFileId, revisionList);
      }
      return appendNoteRevision(
        projectFileId,
        revisionList,
        nextTitle,
        nextBody,
      );
    },
    async getProjectNoteHistory(
      projectFileId: string,
      beforeRevision?: number,
    ): Promise<ProjectNoteHistory> {
      await Promise.resolve();
      getProjectNoteHistoryCalls += 1;
      if (!hasNoteProject(projectFileId)) {
        return await fakeAdapterError("not_found");
      }
      if (
        beforeRevision !== undefined &&
        (!Number.isSafeInteger(beforeRevision) || beforeRevision < 1)
      ) {
        return await fakeAdapterError("internal");
      }
      const all = noteRevisions.get(projectFileId) ?? [];
      const filtered = [...all]
        .sort((left, right) => right.revisionNumber - left.revisionNumber)
        .filter(
          (revision) =>
            beforeRevision === undefined ||
            revision.revisionNumber < beforeRevision,
        );
      const revisions = filtered
        .slice(0, noteHistoryPageSize)
        .map((revision) => ({ ...revision }));
      const hasMore = filtered.length > revisions.length;
      return {
        note: currentNote(projectFileId, all),
        revisions,
        totalRevisions: all.length,
        hasMore,
        nextBeforeRevision: hasMore
          ? (revisions[revisions.length - 1]?.revisionNumber ?? null)
          : null,
      };
    },
    async restoreProjectNoteRevision(
      projectFileId: string,
      revisionNumber: number,
      baseRevision: number,
    ): Promise<ProjectNote> {
      await Promise.resolve();
      restoreProjectNoteRevisionCalls += 1;
      if (!hasNoteProject(projectFileId)) {
        return await fakeAdapterError("not_found");
      }
      if (
        !Number.isSafeInteger(revisionNumber) ||
        revisionNumber < 1 ||
        !Number.isSafeInteger(baseRevision) ||
        baseRevision < 0
      ) {
        return await fakeAdapterError("internal");
      }
      const revisionList = noteRevisions.get(projectFileId) ?? [];
      const latest = currentNote(projectFileId, revisionList);
      if (baseRevision !== latest.revisionNumber) {
        return await fakeAdapterError("conflict");
      }
      const target = revisionList.find(
        (revision) => revision.revisionNumber === revisionNumber,
      );
      if (target === undefined) {
        return await fakeAdapterError("not_found");
      }
      // Mirror the native restore boundary: a v1 snapshot restores as
      // literal v2 text (the v1 snapshot itself stays untouched); a v2
      // snapshot restores verbatim.
      const restoredBody =
        target.documentVersion === 1
          ? escapeV1ProjectNoteBody(target.body)
          : target.body;
      const unchanged =
        latest.title === target.title &&
        latest.body === restoredBody &&
        (latest.documentVersion === PROJECT_NOTE_DOCUMENT_VERSION ||
          (target.title === "" && restoredBody === ""));
      if (unchanged) {
        return latest;
      }
      if (!noteRevisions.has(projectFileId)) {
        noteRevisions.set(projectFileId, revisionList);
      }
      return appendNoteRevision(
        projectFileId,
        revisionList,
        target.title,
        restoredBody,
      );
    },
    async getJournal(projectFileId: string): Promise<JournalList> {
      await Promise.resolve();
      getJournalCalls += 1;
      if (!hasJournalProject(projectFileId)) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      const entries = journalEntries
        .filter(
          (entry) =>
            entry.projectFileId === projectFileId && entry.deletedAtMs === null,
        )
        .sort(
          (a, b) => a.occurredAtMs - b.occurredAtMs || (a.id < b.id ? -1 : 1),
        )
        .map((entry) => ({ ...entry }));
      const deletedEntries = journalEntries
        .filter(
          (entry) =>
            entry.projectFileId === projectFileId && entry.deletedAtMs !== null,
        )
        .sort(
          (a, b) =>
            (b.deletedAtMs ?? 0) - (a.deletedAtMs ?? 0) ||
            (a.id < b.id ? 1 : -1),
        )
        .map((entry) => ({ ...entry }));
      return {
        entries,
        totalEntries: entries.length,
        truncated: false,
        deletedEntries,
        deletedTotalEntries: deletedEntries.length,
        deletedTruncated: false,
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
        deletedAtMs: null,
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
      if (current.deletedAtMs !== null) {
        throw new LibraryAdapterError("conflict");
      }
      if (current.occurredAtMs === occurredAtMs && current.body === body) {
        return { ...current };
      }
      journalSequence += 1;
      journalStamp += 1_000;
      const revisionNumber =
        journalRevisions
          .filter((revision) => revision.journalEntryId === entryId)
          .reduce(
            (max, revision) => Math.max(max, revision.revisionNumber),
            0,
          ) + 1;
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
    async deleteJournalEntry(entryId: string): Promise<JournalEntry> {
      await Promise.resolve();
      deleteJournalEntryCalls += 1;
      const { LibraryAdapterError } = await import("../library/contracts");
      const index = journalEntries.findIndex((entry) => entry.id === entryId);
      if (index === -1) throw new LibraryAdapterError("not_found");
      const current = journalEntries[index];
      if (current === undefined) throw new Error("missing journal entry");
      if (current.deletedAtMs !== null) {
        throw new LibraryAdapterError("conflict");
      }
      journalStamp += 1_000;
      const deleted: JournalEntry = { ...current, deletedAtMs: journalStamp };
      journalEntries[index] = deleted;
      return { ...deleted };
    },
    async restoreJournalEntry(entryId: string): Promise<JournalEntry> {
      await Promise.resolve();
      restoreJournalEntryCalls += 1;
      const { LibraryAdapterError } = await import("../library/contracts");
      const index = journalEntries.findIndex((entry) => entry.id === entryId);
      if (index === -1) throw new LibraryAdapterError("not_found");
      const current = journalEntries[index];
      if (current === undefined) throw new Error("missing journal entry");
      if (current.deletedAtMs === null) {
        throw new LibraryAdapterError("conflict");
      }
      const restored: JournalEntry = { ...current, deletedAtMs: null };
      journalEntries[index] = restored;
      return { ...restored };
    },
    async purgeJournalEntry(entryId: string): Promise<string> {
      await Promise.resolve();
      purgeJournalEntryCalls += 1;
      const { LibraryAdapterError } = await import("../library/contracts");
      const index = journalEntries.findIndex((entry) => entry.id === entryId);
      if (index === -1) throw new LibraryAdapterError("not_found");
      const current = journalEntries[index];
      if (current === undefined) throw new Error("missing journal entry");
      if (current.deletedAtMs === null) {
        throw new LibraryAdapterError("conflict");
      }
      journalEntries.splice(index, 1);
      for (let cursor = journalRevisions.length - 1; cursor >= 0; cursor -= 1) {
        if (journalRevisions[cursor]?.journalEntryId === entryId) {
          journalRevisions.splice(cursor, 1);
        }
      }
      return entryId;
    },
    async removeJournalRevision(
      entryId: string,
      revisionId: string,
    ): Promise<string> {
      await Promise.resolve();
      removeJournalRevisionCalls += 1;
      const { LibraryAdapterError } = await import("../library/contracts");
      const entry = journalEntries.find((item) => item.id === entryId);
      if (entry === undefined) throw new LibraryAdapterError("not_found");
      if (revisionId === "") throw new LibraryAdapterError("not_found");
      const revisions = journalRevisions.filter(
        (revision) => revision.journalEntryId === entryId,
      );
      const target = revisions.find((revision) => revision.id === revisionId);
      if (target === undefined) throw new LibraryAdapterError("not_found");
      const latestNumber = revisions.reduce(
        (max, revision) => Math.max(max, revision.revisionNumber),
        0,
      );
      if (target.revisionNumber >= latestNumber) {
        throw new LibraryAdapterError("conflict");
      }
      const index = journalRevisions.findIndex(
        (revision) =>
          revision.id === revisionId && revision.journalEntryId === entryId,
      );
      if (index !== -1) journalRevisions.splice(index, 1);
      return revisionId;
    },
    async listProjectTasks(projectFileId: string) {
      await Promise.resolve();
      listTasksCalls += 1;
      if (!hasTaskProject(projectFileId)) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      return summarize(projectFileId, checklists.get(projectFileId) ?? []);
    },
    async addProjectTask(
      projectFileId: string,
      input: {
        readonly title: string;
        readonly notes?: string;
        readonly dueDateMs?: number | null;
      },
    ) {
      await Promise.resolve();
      addTaskCalls += 1;
      const { LibraryAdapterError } = await import("../library/contracts");
      if (!hasTaskProject(projectFileId)) {
        throw new LibraryAdapterError("not_found");
      }
      const title = input.title.trim();
      const notes = input.notes ?? "";
      const dueDateMs = input.dueDateMs ?? null;
      if (
        title === "" ||
        title.length > PROJECT_TASK_TITLE_MAX_LENGTH ||
        notes.length > PROJECT_TASK_NOTES_MAX_LENGTH ||
        (dueDateMs !== null &&
          (!Number.isSafeInteger(dueDateMs) || dueDateMs < 0))
      ) {
        throw new LibraryAdapterError("internal");
      }
      const tasks = checklists.get(projectFileId) ?? [];
      taskSequence += 1;
      taskStamp += 1_000;
      const task: ProjectTask = {
        id: `task-${projectFileId}-${taskSequence}`,
        projectFileId,
        title,
        notes,
        completedAtMs: null,
        dueDateMs,
        rankKey: tasks.length,
        createdAtMs: taskStamp,
        updatedAtMs: taskStamp,
      };
      checklists.set(projectFileId, [...tasks, task]);
      return task;
    },
    async updateProjectTask(
      taskId: string,
      input: {
        readonly title?: string;
        readonly notes?: string;
        readonly dueDateMs?: number | null;
      },
    ) {
      await Promise.resolve();
      updateTaskCalls += 1;
      const { LibraryAdapterError } = await import("../library/contracts");
      const found = findTask(taskId);
      if (found === null) throw new LibraryAdapterError("not_found");
      const tasks = checklists.get(found.projectFileId) ?? [];
      const current = tasks[found.index];
      if (current === undefined) throw new Error("missing board task");
      const title =
        input.title === undefined ? current.title : input.title.trim();
      const notes = input.notes === undefined ? current.notes : input.notes;
      const dueDateMs =
        input.dueDateMs === undefined ? current.dueDateMs : input.dueDateMs;
      if (
        title === "" ||
        title.length > PROJECT_TASK_TITLE_MAX_LENGTH ||
        notes.length > PROJECT_TASK_NOTES_MAX_LENGTH ||
        (dueDateMs !== null &&
          (!Number.isSafeInteger(dueDateMs) || dueDateMs < 0))
      ) {
        throw new LibraryAdapterError("internal");
      }
      taskStamp += 1_000;
      const next: ProjectTask = {
        ...current,
        title,
        notes,
        dueDateMs,
        updatedAtMs: taskStamp,
      };
      checklists.set(found.projectFileId, [
        ...tasks.slice(0, found.index),
        next,
        ...tasks.slice(found.index + 1),
      ]);
      return next;
    },
    async setTaskCompleted(taskId: string, completed: boolean) {
      await Promise.resolve();
      completeTaskCalls += 1;
      const { LibraryAdapterError } = await import("../library/contracts");
      const found = findTask(taskId);
      if (found === null) throw new LibraryAdapterError("not_found");
      const tasks = checklists.get(found.projectFileId) ?? [];
      const current = tasks[found.index];
      if (current === undefined) throw new Error("missing board task");
      taskStamp += 1_000;
      const next: ProjectTask = {
        ...current,
        completedAtMs: completed ? taskStamp : null,
        updatedAtMs: taskStamp,
      };
      checklists.set(found.projectFileId, [
        ...tasks.slice(0, found.index),
        next,
        ...tasks.slice(found.index + 1),
      ]);
      return next;
    },
    async deleteProjectTask(taskId: string) {
      await Promise.resolve();
      deleteTaskCalls += 1;
      const { LibraryAdapterError } = await import("../library/contracts");
      const found = findTask(taskId);
      if (found === null) throw new LibraryAdapterError("not_found");
      const tasks = checklists.get(found.projectFileId) ?? [];
      checklists.set(
        found.projectFileId,
        tasks.filter((task) => task.id !== taskId),
      );
      return taskId;
    },
    async reorderProjectTasks(
      projectFileId: string,
      orderedIds: readonly string[],
    ) {
      await Promise.resolve();
      reorderTasksCalls += 1;
      const { LibraryAdapterError } = await import("../library/contracts");
      if (!hasTaskProject(projectFileId)) {
        throw new LibraryAdapterError("not_found");
      }
      const tasks = checklists.get(projectFileId) ?? [];
      if (
        orderedIds.length !== tasks.length ||
        new Set(orderedIds).size !== orderedIds.length ||
        orderedIds.some((id) => !tasks.some((task) => task.id === id))
      ) {
        throw new LibraryAdapterError("internal");
      }
      taskStamp += 1_000;
      const byId = new Map(tasks.map((task) => [task.id, task]));
      const reordered = orderedIds.map((id, rankKey) => {
        const task = byId.get(id);
        if (task === undefined) throw new Error("missing board task");
        return { ...task, rankKey, updatedAtMs: taskStamp };
      });
      checklists.set(projectFileId, reordered);
      return summarize(projectFileId, reordered);
    },
    async setFields(projectFileId: string, patch: BoardFieldPatch) {
      await Promise.resolve();
      setFieldsCalls += 1;
      if (
        patch.rating !== undefined &&
        patch.rating !== null &&
        (!Number.isInteger(patch.rating) ||
          patch.rating < 1 ||
          patch.rating > 5)
      ) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("internal");
      }
      if (
        patch.priority !== undefined &&
        patch.priority !== "none" &&
        patch.priority !== "low" &&
        patch.priority !== "medium" &&
        patch.priority !== "high"
      ) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("internal");
      }
      if (
        patch.disposition !== undefined &&
        patch.disposition !== "normal" &&
        patch.disposition !== "abandoned" &&
        patch.disposition !== "deprecated"
      ) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("internal");
      }
      const current = projects.find(
        (project) => project.projectFileId === projectFileId,
      );
      if (current === undefined) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      const patchFields = {
        ...(patch.rating !== undefined ? { rating: patch.rating } : {}),
        ...(patch.priority !== undefined ? { priority: patch.priority } : {}),
        ...(patch.isFavorite !== undefined
          ? { isFavorite: patch.isFavorite }
          : {}),
        ...(patch.disposition !== undefined
          ? { disposition: patch.disposition }
          : {}),
      };
      projects = projects.map((project) =>
        project.projectFileId === projectFileId
          ? { ...project, ...patchFields }
          : project,
      );
      return { ...current, ...patchFields };
    },
    async setTags(projectFileId: string, tags: string[]) {
      await Promise.resolve();
      setTagsCalls += 1;
      if (validateBoardTags(tags) !== null) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("internal");
      }
      const seen = new Set<string>();
      for (const tag of tags) {
        const normalized = normalizeBoardTag(tag);
        if (normalized === null || seen.has(normalized)) {
          const { LibraryAdapterError } = await import("../library/contracts");
          throw new LibraryAdapterError("internal");
        }
        seen.add(normalized);
      }
      const current = projects.find(
        (project) => project.projectFileId === projectFileId,
      );
      if (current === undefined) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      const nextTags = tags.map((tag) => tag.trim());
      projects = projects.map((project) =>
        project.projectFileId === projectFileId
          ? { ...project, tags: [...nextTags] }
          : project,
      );
      return { ...current, tags: [...nextTags] };
    },
    async getProjectGenre(projectId: string) {
      await Promise.resolve();
      getProjectGenreCalls += 1;
      if (!knownGenreProjects.has(projectId)) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      return resolveGenre(projectId);
    },
    async setManualGenres(projectId: string, genres: readonly string[]) {
      await Promise.resolve();
      setManualGenresCalls += 1;
      if (!knownGenreProjects.has(projectId)) {
        const { LibraryAdapterError } = await import("../library/contracts");
        throw new LibraryAdapterError("not_found");
      }
      // Storage semantics: trim, drop normalized repeats, reject the
      // rest. A rejected write changes nothing.
      const normalized = normalizeManualGenres(genres);
      if (normalized === null) return fakeAdapterError("conflict");
      const state = genreState.get(projectId) ?? {
        fileGenreStatus: "unknown" as FileGenreStatus,
        fileGenre: null,
        manualGenres: [] as string[],
      };
      state.manualGenres = [...normalized];
      genreState.set(projectId, state);
      return [...normalized];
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
    rating: null,
    priority: "none",
    isFavorite: false,
    disposition: "normal",
    tags: [],
    bpm: 128,
    flTimeMs: "11520000",
    ...overrides,
  };
}
