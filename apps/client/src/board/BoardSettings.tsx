import { ArrowDown, ArrowUp, Plus } from "lucide-react";
import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type FormEvent,
} from "react";
import { AppIcon } from "../app/AppIcon";
import { useFocusAfterCommit } from "../app/useFocusAfterCommit";
import { LibraryAdapterError } from "../library/contracts";
import {
  BOARD_STAGE_NAME_MAX_LENGTH,
  displayBoardStageName,
  type BoardAdapter,
  type BoardProject,
  type BoardStage,
  type BoardStageCount,
} from "./contracts";

type LoadState =
  | { readonly kind: "loading" }
  | { readonly kind: "error" }
  | {
      readonly kind: "ready";
      readonly stages: readonly BoardStage[];
      readonly projects: readonly BoardProject[];
      readonly counts: readonly BoardStageCount[];
    };

type ActionState =
  | { readonly kind: "idle" }
  | { readonly kind: "working"; readonly action: string }
  | { readonly kind: "notice"; readonly message: string }
  | { readonly kind: "error"; readonly message: string };

type RenameState =
  | { readonly kind: "closed" }
  | { readonly kind: "editing"; readonly id: string; readonly draft: string };

function actionErrorMessage(error: unknown, deleting: boolean): string {
  if (error instanceof LibraryAdapterError) {
    if (error.code === "conflict" && deleting) {
      return "This stage still has projects on the board. Choose a replacement stage and try again.";
    }
    if (error.code === "conflict") {
      return "The board stages changed. Reopen Preferences and try again.";
    }
    if (error.code === "not_found") {
      return "That stage is no longer available. Reopen Preferences to confirm.";
    }
  }
  return "Fruitboard could not save that change. Try again.";
}

/** Limits by code point, matching the storage/desktop validators (the HTML
 * `maxLength` attribute counts UTF-16 units and would truncate differently). */
function limitStageName(value: string): string {
  return [...value].slice(0, BOARD_STAGE_NAME_MAX_LENGTH).join("");
}

function BoardSettingsUnavailable() {
  return (
    <section
      aria-labelledby="board-stages-unavailable-title"
      className="preferences-card settings-module preference-state"
      data-board-stages-state="unavailable"
    >
      <div>
        <h2 id="board-stages-unavailable-title">Board stages</h2>
        <p>
          The board stage settings need the desktop adapter. The built-in stages
          keep their current names and order.
        </p>
      </div>
    </section>
  );
}

export function BoardSettings({
  adapter,
}: {
  readonly adapter: BoardAdapter | undefined;
}) {
  if (adapter === undefined) return <BoardSettingsUnavailable />;
  return <ConnectedBoardSettings adapter={adapter} />;
}

function ConnectedBoardSettings({
  adapter,
}: {
  readonly adapter: BoardAdapter;
}) {
  const [loadState, setLoadState] = useState<LoadState>({ kind: "loading" });
  const [loadAttempt, setLoadAttempt] = useState(0);
  const [actionState, setActionState] = useState<ActionState>({
    kind: "idle",
  });
  const [newName, setNewName] = useState("");
  const [renameState, setRenameState] = useState<RenameState>({
    kind: "closed",
  });
  const [confirmingDeleteId, setConfirmingDeleteId] = useState<string | null>(
    null,
  );
  const [replacementId, setReplacementId] = useState("");
  const mounted = useRef(true);
  const newStageInputReference = useRef<HTMLInputElement | null>(null);
  const renameInputReference = useRef<HTMLInputElement | null>(null);
  const replacementSelectReference = useRef<HTMLSelectElement | null>(null);
  const renameButtonReferences = useRef(new Map<string, HTMLButtonElement>());
  const deleteButtonReferences = useRef(new Map<string, HTMLButtonElement>());
  const moveUpButtonReferences = useRef(new Map<string, HTMLButtonElement>());
  const moveDownButtonReferences = useRef(new Map<string, HTMLButtonElement>());
  const { requestFocus, prepareFocus } = useFocusAfterCommit();

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  useEffect(() => {
    let current = true;
    void adapter.getBoard().then(
      (data) => {
        if (current) {
          setLoadState({
            kind: "ready",
            stages: [...data.stages].sort((a, b) => a.rankKey - b.rankKey),
            projects: data.projects,
            counts: data.counts,
          });
        }
      },
      () => {
        if (current) {
          setLoadState({ kind: "error" });
        }
      },
    );
    return () => {
      current = false;
    };
  }, [adapter, loadAttempt]);

  const applyStages = useCallback((stages: readonly BoardStage[]) => {
    setLoadState((current) => {
      if (current.kind !== "ready") return current;
      // Keep a counts entry for every stage (new stages start at 0) so a
      // later delete into that stage can add the deleted lane's exact total.
      // Entries are never dropped here: the delete handler reads the deleted
      // stage's entry after applyStages runs.
      const missingCounts = stages
        .filter(
          (stage) =>
            !current.counts.some((count) => count.stageId === stage.id),
        )
        .map((stage) => ({ stageId: stage.id, totalCount: 0 }));
      return {
        ...current,
        stages: [...stages].sort((a, b) => a.rankKey - b.rankKey),
        counts: [...current.counts, ...missingCounts],
      };
    });
  }, []);

  const retry = () => {
    setActionState({ kind: "idle" });
    setNewName("");
    setRenameState({ kind: "closed" });
    setConfirmingDeleteId(null);
    setReplacementId("");
    setLoadState({ kind: "loading" });
    setLoadAttempt((attempt) => attempt + 1);
  };

  if (loadState.kind === "loading") {
    return (
      <section
        aria-busy="true"
        aria-labelledby="board-stages-title"
        className="preferences-card settings-module preference-state"
      >
        <h2 id="board-stages-title">Board stages</h2>
        <p aria-live="polite" role="status">
          Loading your board stages…
        </p>
      </section>
    );
  }

  if (loadState.kind === "error") {
    return (
      <section
        aria-labelledby="board-stages-error-title"
        className="preferences-card settings-module preference-state preference-state--error"
      >
        <div role="alert">
          <h2 id="board-stages-error-title">Board stages unavailable</h2>
          <p>Your board stages were not changed.</p>
        </div>
        <button className="preference-button" onClick={retry} type="button">
          Try again
        </button>
      </section>
    );
  }

  const stages = [...loadState.stages].sort(
    (a, b) => a.rankKey - b.rankKey || (a.id < b.id ? -1 : 1),
  );
  const projectCounts = new Map<string, number>();
  for (const project of loadState.projects) {
    projectCounts.set(
      project.stageId,
      (projectCounts.get(project.stageId) ?? 0) + 1,
    );
  }
  // The bounded read's exact per-lane totals win over the loaded cards,
  // which are capped per lane and would undercount a long lane.
  for (const count of loadState.counts) {
    projectCounts.set(count.stageId, count.totalCount);
  }
  const busy = actionState.kind === "working";
  const onlyStage = stages.length <= 1;
  const nameCounts = new Map<string, number>();
  for (const stage of stages) {
    const display = displayBoardStageName(stage);
    nameCounts.set(display, (nameCounts.get(display) ?? 0) + 1);
  }
  // Duplicate stage names stay allowed; disambiguate controls by position.
  // Writes and keys keep raw ids; only labels use the display name.
  const stageLabel = (stage: BoardStage): string => {
    const display = displayBoardStageName(stage);
    if ((nameCounts.get(display) ?? 0) <= 1) return display;
    const index = stages.findIndex((candidate) => candidate.id === stage.id);
    return `${display} (stage ${index + 1})`;
  };

  const addStage = async (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();
    const name = newName.trim();
    if (busy || name === "") return;
    const restoreFocus = prepareFocus();
    setActionState({ kind: "working", action: "Adding the stage…" });
    try {
      const updated = await adapter.createStage(name);
      if (!mounted.current) return;
      setNewName("");
      applyStages(updated);
      setActionState({ kind: "notice", message: "Stage added." });
    } catch (error) {
      if (mounted.current) {
        setActionState({
          kind: "error",
          message: actionErrorMessage(error, false),
        });
      }
    } finally {
      restoreFocus(() => newStageInputReference.current);
    }
  };

  const saveRename = async (stage: BoardStage, draft: string) => {
    const name = draft.trim();
    if (busy || name === "" || name === stage.name) return;
    const restoreFocus = prepareFocus();
    setActionState({ kind: "working", action: "Saving the name…" });
    let succeeded = false;
    try {
      const updated = await adapter.renameStage(stage.id, name);
      succeeded = true;
      if (!mounted.current) return;
      setRenameState({ kind: "closed" });
      applyStages(updated);
      setActionState({ kind: "notice", message: "Stage name saved." });
    } catch (error) {
      if (mounted.current) {
        setActionState({
          kind: "error",
          message: actionErrorMessage(error, false),
        });
      }
    } finally {
      // On failure the editor stays open; keep focus in its input instead of
      // dropping it to <body> while the controls re-enable.
      restoreFocus(() =>
        succeeded
          ? (renameButtonReferences.current.get(stage.id) ?? null)
          : renameInputReference.current,
      );
    }
  };

  const cancelRename = (stage: BoardStage) => {
    setRenameState({ kind: "closed" });
    setActionState({ kind: "idle" });
    requestFocus(() => renameButtonReferences.current.get(stage.id) ?? null);
  };

  const moveStage = async (stage: BoardStage, direction: -1 | 1) => {
    const index = stages.findIndex((candidate) => candidate.id === stage.id);
    const target = index + direction;
    if (busy || index === -1 || target < 0 || target >= stages.length) return;
    const orderedIds = stages.map((candidate) => candidate.id);
    const moving = orderedIds[index];
    const swapping = orderedIds[target];
    if (moving === undefined || swapping === undefined) return;
    orderedIds[index] = swapping;
    orderedIds[target] = moving;
    const restoreFocus = prepareFocus();
    setActionState({ kind: "working", action: "Moving the stage…" });
    let succeeded = false;
    try {
      const updated = await adapter.reorderStages(orderedIds);
      succeeded = true;
      if (!mounted.current) return;
      applyStages(updated);
      setActionState({
        kind: "notice",
        message: `${displayBoardStageName(stage)} moved to position ${target + 1} of ${stages.length}.`,
      });
    } catch (error) {
      if (mounted.current) {
        setActionState({
          kind: "error",
          message: actionErrorMessage(error, false),
        });
      }
    } finally {
      restoreFocus(() => {
        // At the new edge the clicked button disables itself; land on the
        // opposite move button instead of losing focus to <body>.
        const atNewEdge =
          succeeded &&
          ((direction < 0 && target === 0) ||
            (direction > 0 && target === stages.length - 1));
        if (direction < 0) {
          return (
            (atNewEdge
              ? moveDownButtonReferences.current.get(stage.id)
              : moveUpButtonReferences.current.get(stage.id)) ?? null
          );
        }
        return (
          (atNewEdge
            ? moveUpButtonReferences.current.get(stage.id)
            : moveDownButtonReferences.current.get(stage.id)) ?? null
        );
      });
    }
  };

  const openDelete = (stage: BoardStage) => {
    setConfirmingDeleteId(stage.id);
    setReplacementId("");
    setActionState({ kind: "idle" });
    requestFocus(() => replacementSelectReference.current);
  };

  const cancelDelete = (stage: BoardStage) => {
    setConfirmingDeleteId(null);
    setReplacementId("");
    setActionState({ kind: "idle" });
    requestFocus(() => deleteButtonReferences.current.get(stage.id) ?? null);
  };

  const confirmDelete = async (stage: BoardStage) => {
    const replacement = replacementId === "" ? null : replacementId;
    const restoreFocus = prepareFocus();
    setActionState({ kind: "working", action: "Deleting the stage…" });
    let succeeded = false;
    try {
      const updated = await adapter.deleteStage(stage.id, replacement);
      succeeded = true;
      if (!mounted.current) return;
      setConfirmingDeleteId(null);
      setReplacementId("");
      applyStages(updated);
      setLoadState((current) => {
        if (current.kind !== "ready") return current;
        const deletedCount =
          current.counts.find((count) => count.stageId === stage.id)
            ?.totalCount ??
          current.projects.filter((project) => project.stageId === stage.id)
            .length;
        return {
          ...current,
          projects:
            replacement !== null
              ? current.projects.map((project) =>
                  project.stageId === stage.id
                    ? { ...project, stageId: replacement }
                    : project,
                )
              : current.projects,
          counts: current.counts
            .filter((count) => count.stageId !== stage.id)
            .map((count) =>
              replacement !== null && count.stageId === replacement
                ? { ...count, totalCount: count.totalCount + deletedCount }
                : count,
            ),
        };
      });
      setActionState({ kind: "notice", message: "Stage deleted." });
    } catch (error) {
      if (mounted.current) {
        setActionState({
          kind: "error",
          message: actionErrorMessage(error, true),
        });
      }
    } finally {
      restoreFocus(() =>
        succeeded
          ? newStageInputReference.current
          : replacementSelectReference.current,
      );
    }
  };

  return (
    <section
      aria-labelledby="board-stages-title"
      className="preferences-card settings-module"
    >
      <div className="section-heading section-heading--compact">
        <div>
          <h2 id="board-stages-title">Board stages</h2>
        </div>
        <p>
          Rename, reorder, add, or delete the columns shown on the Production
          board. Deleting a stage with projects moves those projects to the
          replacement stage you choose.
        </p>
      </div>

      <ul className="scan-roots-list board-stages-list">
        {stages.map((stage, index) => {
          const count = projectCounts.get(stage.id) ?? 0;
          const isRenaming =
            renameState.kind === "editing" && renameState.id === stage.id;
          const isConfirmingDelete = confirmingDeleteId === stage.id;
          return (
            <li className="scan-roots-item" key={stage.id}>
              <div className="scan-roots-item__copy">
                {isRenaming ? (
                  <form
                    className="scan-roots-rename board-stage-rename"
                    onSubmit={(event) => {
                      event.preventDefault();
                      void saveRename(stage, renameState.draft);
                    }}
                  >
                    <label htmlFor={`board-stage-name-${stage.id}`}>
                      Stage name
                    </label>
                    <input
                      disabled={busy}
                      id={`board-stage-name-${stage.id}`}
                      onChange={(event) => {
                        setRenameState({
                          kind: "editing",
                          id: stage.id,
                          draft: limitStageName(event.target.value),
                        });
                      }}
                      onKeyDown={(event) => {
                        if (event.key === "Escape") {
                          cancelRename(stage);
                        }
                      }}
                      ref={renameInputReference}
                      value={renameState.draft}
                    />
                    <div className="scan-roots-item__actions">
                      <button
                        className="preference-button"
                        disabled={
                          busy ||
                          renameState.draft.trim() === "" ||
                          renameState.draft.trim() === stage.name
                        }
                        type="submit"
                      >
                        Save name
                      </button>
                      <button
                        className="preference-button preference-button--secondary"
                        disabled={busy}
                        onClick={() => cancelRename(stage)}
                        type="button"
                      >
                        Cancel
                      </button>
                    </div>
                  </form>
                ) : (
                  <>
                    <strong>{displayBoardStageName(stage)}</strong>
                    <div className="board-stage-meta">
                      <span className="scan-roots-item__status">
                        {count === 1
                          ? "1 project on the board"
                          : `${count} projects on the board`}
                      </span>
                      {stage.builtInKey !== null && (
                        <span className="scan-roots-item__status">
                          Built-in
                        </span>
                      )}
                      {stage.isTerminal && (
                        <span className="scan-roots-item__status">
                          Terminal
                        </span>
                      )}
                    </div>
                  </>
                )}
              </div>

              <div className="scan-roots-item__settings">
                {isConfirmingDelete ? (
                  <div className="board-stage-delete">
                    <p>
                      {count > 0
                        ? `${displayBoardStageName(stage)} has ${count === 1 ? "1 project" : `${count} projects`} on the board. Move ${count === 1 ? "it" : "them"} to another stage to delete this stage.`
                        : `Delete ${displayBoardStageName(stage)}? This cannot be undone.`}
                    </p>
                    <div className="preference-field">
                      <label htmlFor={`board-stage-replacement-${stage.id}`}>
                        Move projects to
                      </label>
                      <select
                        disabled={busy}
                        id={`board-stage-replacement-${stage.id}`}
                        onChange={(event) =>
                          setReplacementId(event.target.value)
                        }
                        ref={replacementSelectReference}
                        value={replacementId}
                      >
                        <option value="">No replacement</option>
                        {stages
                          .filter((candidate) => candidate.id !== stage.id)
                          .map((candidate) => (
                            <option key={candidate.id} value={candidate.id}>
                              {stageLabel(candidate)}
                            </option>
                          ))}
                      </select>
                    </div>
                    <div className="scan-roots-item__actions">
                      <button
                        aria-label={`Delete stage ${stageLabel(stage)}`}
                        className="preference-button"
                        disabled={busy || (count > 0 && replacementId === "")}
                        onClick={() => void confirmDelete(stage)}
                        type="button"
                      >
                        Delete stage
                      </button>
                      <button
                        aria-label={`Keep ${stageLabel(stage)}`}
                        className="preference-button preference-button--secondary"
                        disabled={busy}
                        onClick={() => cancelDelete(stage)}
                        type="button"
                      >
                        Keep
                      </button>
                    </div>
                  </div>
                ) : (
                  <div className="scan-roots-item__actions">
                    <button
                      aria-label={`Move up ${stageLabel(stage)}`}
                      className="preference-button preference-button--secondary"
                      disabled={busy || index === 0}
                      onClick={() => void moveStage(stage, -1)}
                      ref={(element) => {
                        if (element) {
                          moveUpButtonReferences.current.set(stage.id, element);
                        } else {
                          moveUpButtonReferences.current.delete(stage.id);
                        }
                      }}
                      type="button"
                    >
                      <AppIcon icon={ArrowUp} size="small" />
                      Move up
                    </button>
                    <button
                      aria-label={`Move down ${stageLabel(stage)}`}
                      className="preference-button preference-button--secondary"
                      disabled={busy || index + 1 >= stages.length}
                      onClick={() => void moveStage(stage, 1)}
                      ref={(element) => {
                        if (element) {
                          moveDownButtonReferences.current.set(
                            stage.id,
                            element,
                          );
                        } else {
                          moveDownButtonReferences.current.delete(stage.id);
                        }
                      }}
                      type="button"
                    >
                      <AppIcon icon={ArrowDown} size="small" />
                      Move down
                    </button>
                    {!isRenaming && (
                      <>
                        <button
                          aria-label={`Rename ${stageLabel(stage)}`}
                          className="preference-button preference-button--secondary"
                          disabled={busy}
                          onClick={() => {
                            setRenameState({
                              kind: "editing",
                              id: stage.id,
                              draft: stage.name,
                            });
                            setActionState({ kind: "idle" });
                            requestFocus(() => renameInputReference.current);
                          }}
                          ref={(element) => {
                            if (element) {
                              renameButtonReferences.current.set(
                                stage.id,
                                element,
                              );
                            } else {
                              renameButtonReferences.current.delete(stage.id);
                            }
                          }}
                          type="button"
                        >
                          Rename
                        </button>
                        <button
                          aria-label={`Delete ${stageLabel(stage)}`}
                          className="preference-button preference-button--secondary"
                          disabled={busy || onlyStage}
                          onClick={() => openDelete(stage)}
                          ref={(element) => {
                            if (element) {
                              deleteButtonReferences.current.set(
                                stage.id,
                                element,
                              );
                            } else {
                              deleteButtonReferences.current.delete(stage.id);
                            }
                          }}
                          type="button"
                        >
                          Delete
                        </button>
                      </>
                    )}
                  </div>
                )}
              </div>
            </li>
          );
        })}
      </ul>

      {onlyStage && (
        <p className="preference-hint" role="status">
          Keep at least one stage on the board.
        </p>
      )}

      <form
        className="board-stage-add"
        onSubmit={(event) => void addStage(event)}
      >
        <div className="preference-field">
          <label htmlFor="board-stage-new-name">New stage name</label>
          <input
            disabled={busy}
            id="board-stage-new-name"
            onChange={(event) => setNewName(limitStageName(event.target.value))}
            ref={newStageInputReference}
            value={newName}
          />
        </div>
        <button
          aria-busy={busy}
          className="preference-button"
          disabled={busy || newName.trim() === ""}
          type="submit"
        >
          <AppIcon icon={Plus} size="small" />
          Add stage
        </button>
      </form>
      <p className="preference-hint">
        New stages start at the end of the board. Use Move up to place a stage
        earlier.
      </p>

      {actionState.kind === "working" && (
        <p aria-live="polite" className="preference-message" role="status">
          {actionState.action}
        </p>
      )}
      {actionState.kind === "notice" && (
        <p aria-live="polite" className="preference-message" role="status">
          {actionState.message}
        </p>
      )}
      {actionState.kind === "error" && (
        <p
          className="preference-message preference-message--error"
          role="alert"
        >
          {actionState.message}
        </p>
      )}
    </section>
  );
}
