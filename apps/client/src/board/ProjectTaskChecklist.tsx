import { useEffect, useState } from "react";
import { useFocusAfterCommit } from "../app/useFocusAfterCommit";
import {
  PROJECT_TASK_NOTES_MAX_LENGTH,
  PROJECT_TASK_TITLE_MAX_LENGTH,
  formatTaskDueDate,
  formatTaskSummary,
  parseTaskDueDateInput,
  type BoardAdapter,
  type BoardProject,
  type ProjectTask,
} from "./contracts";

type TaskLoadState = "loading" | "error" | "ready";

/**
 * Shared ordered project checklist used by the Board card and Project Detail.
 * Reads the committed task list, keeps add/edit drafts on failure, restores
 * focus after commits, and announces each committed change once through its
 * single status message.
 */
export function ProjectTaskChecklist({
  adapter,
  project,
  idPrefix,
  variant = "board",
  announceSummary = false,
  onSummaryChange,
}: {
  readonly adapter: BoardAdapter;
  readonly project: BoardProject;
  readonly idPrefix: string;
  readonly variant?: "board" | "detail";
  readonly announceSummary?: boolean;
  readonly onSummaryChange?: (
    total: number,
    completed: number,
    ready: boolean,
  ) => void;
}) {
  const [loadState, setLoadState] = useState<TaskLoadState>("loading");
  const [attempt, setAttempt] = useState(0);
  const [tasks, setTasks] = useState<readonly ProjectTask[]>([]);
  const [actionError, setActionError] = useState<string | null>(null);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [pending, setPending] = useState<ReadonlySet<string>>(new Set());
  const [adding, setAdding] = useState(false);
  const [addingTitle, setAddingTitle] = useState("");
  const [addingNotes, setAddingNotes] = useState("");
  const [addingDue, setAddingDue] = useState("");
  const [addError, setAddError] = useState<string | null>(null);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editTitle, setEditTitle] = useState("");
  const [editNotes, setEditNotes] = useState("");
  const [editDue, setEditDue] = useState("");
  const [editError, setEditError] = useState<string | null>(null);
  const [confirmingDeleteId, setConfirmingDeleteId] = useState<string | null>(
    null,
  );
  const { prepareFocus } = useFocusAfterCommit();

  const idScope = `${idPrefix}-task`;
  const checkId = (taskId: string) =>
    `${idScope}-check-${project.locationId}-${taskId}`;
  const addTitleId = `${idScope}-add-title-${project.locationId}`;
  const addNotesId = `${idScope}-add-notes-${project.locationId}`;
  const addDueId = `${idScope}-add-due-${project.locationId}`;
  const editTitleId = (taskId: string) =>
    `${idScope}-edit-title-${project.locationId}-${taskId}`;
  const editNotesId = (taskId: string) =>
    `${idScope}-edit-notes-${project.locationId}-${taskId}`;
  const editDueId = (taskId: string) =>
    `${idScope}-edit-due-${project.locationId}-${taskId}`;

  useEffect(() => {
    let active = true;
    void adapter.listProjectTasks(project.projectFileId).then(
      (list) => {
        if (!active) return;
        setTasks(list.tasks);
        setLoadState("ready");
      },
      () => {
        if (active) setLoadState("error");
      },
    );
    return () => {
      active = false;
    };
  }, [adapter, attempt, project.projectFileId]);

  const completedCount = tasks.filter(
    (task) => task.completedAtMs !== null,
  ).length;

  useEffect(() => {
    onSummaryChange?.(tasks.length, completedCount, loadState === "ready");
  }, [completedCount, loadState, onSummaryChange, tasks.length]);

  const markPending = (key: string) =>
    setPending((current) => new Set(current).add(key));
  const clearPending = (key: string) =>
    setPending((current) => {
      const next = new Set(current);
      next.delete(key);
      return next;
    });

  const toggleTask = async (task: ProjectTask) => {
    const restoreFocus = prepareFocus();
    markPending(task.id);
    setActionError(null);
    setStatusMessage(null);
    try {
      const updated = await adapter.setTaskCompleted(
        task.id,
        task.completedAtMs === null,
      );
      const nextTasks = tasks.map((item) =>
        item.id === updated.id ? updated : item,
      );
      setTasks(nextTasks);
      const nextCompleted = nextTasks.filter(
        (item) => item.completedAtMs !== null,
      ).length;
      setStatusMessage(
        updated.completedAtMs === null
          ? `"${updated.title}" reopened.`
          : announceSummary
            ? `"${updated.title}" done, ${nextCompleted} of ${nextTasks.length} done.`
            : `"${updated.title}" done.`,
      );
      const index = tasks.findIndex((item) => item.id === task.id);
      const nextTask = tasks[index + 1] ?? tasks[index - 1] ?? null;
      restoreFocus(() => {
        if (nextTask !== null) {
          return document.getElementById(checkId(nextTask.id));
        }
        return document.getElementById(addTitleId);
      });
    } catch {
      setActionError("the task could not be updated. try again.");
      restoreFocus(() => document.getElementById(checkId(task.id)));
    } finally {
      clearPending(task.id);
    }
  };

  const moveTask = async (taskId: string, direction: -1 | 1) => {
    const index = tasks.findIndex((task) => task.id === taskId);
    const swap = index + direction;
    if (index === -1 || swap < 0 || swap >= tasks.length) return;
    const reordered = [...tasks];
    const current = reordered[index];
    const other = reordered[swap];
    if (current === undefined || other === undefined) return;
    reordered[index] = other;
    reordered[swap] = current;
    const restoreFocus = prepareFocus();
    markPending(taskId);
    setActionError(null);
    setStatusMessage(null);
    try {
      const list = await adapter.reorderProjectTasks(
        project.projectFileId,
        reordered.map((task) => task.id),
      );
      setTasks(list.tasks);
      setStatusMessage(
        `"${current.title}" moved ${direction === -1 ? "up" : "down"}.`,
      );
      restoreFocus(() => document.getElementById(checkId(taskId)));
    } catch {
      setActionError("the order could not be saved. try again.");
      restoreFocus(() => document.getElementById(checkId(taskId)));
    } finally {
      clearPending(taskId);
    }
  };

  const submitAdd = async (event: { preventDefault(): void }) => {
    event.preventDefault();
    if (addingTitle.trim() === "") {
      setAddError("enter a title for the task.");
      return;
    }
    let dueDateMs: number | null;
    try {
      dueDateMs = parseTaskDueDateInput(addingDue);
    } catch {
      setAddError("enter a due date like 2026-12-20, or leave it blank.");
      return;
    }
    const restoreFocus = prepareFocus();
    setAdding(true);
    setAddError(null);
    setActionError(null);
    setStatusMessage(null);
    try {
      const created = await adapter.addProjectTask(project.projectFileId, {
        title: addingTitle,
        notes: addingNotes,
        dueDateMs,
      });
      setTasks((current) => [...current, created]);
      setAddingTitle("");
      setAddingNotes("");
      setAddingDue("");
      setStatusMessage(`"${created.title}" added.`);
      restoreFocus(() => document.getElementById(checkId(created.id)));
    } catch {
      setActionError("the task could not be added. try again.");
      restoreFocus(() => document.getElementById(addTitleId));
    } finally {
      setAdding(false);
    }
  };

  const startEditing = (task: ProjectTask) => {
    setEditingId(task.id);
    setEditTitle(task.title);
    setEditNotes(task.notes);
    setEditDue(formatTaskDueDate(task.dueDateMs));
    setEditError(null);
    setConfirmingDeleteId(null);
  };

  const submitEdit = async (event: { preventDefault(): void }) => {
    event.preventDefault();
    if (editingId === null) return;
    if (editTitle.trim() === "") {
      setEditError("enter a title for the task.");
      return;
    }
    let dueDateMs: number | null;
    try {
      dueDateMs = parseTaskDueDateInput(editDue);
    } catch {
      setEditError("enter a due date like 2026-12-20, or leave it blank.");
      return;
    }
    const editingTaskId = editingId;
    const restoreFocus = prepareFocus();
    markPending(editingTaskId);
    setEditError(null);
    setActionError(null);
    setStatusMessage(null);
    try {
      const updated = await adapter.updateProjectTask(editingTaskId, {
        title: editTitle,
        notes: editNotes,
        dueDateMs,
      });
      setTasks((current) =>
        current.map((item) => (item.id === updated.id ? updated : item)),
      );
      setEditingId(null);
      setStatusMessage(`"${updated.title}" saved.`);
      restoreFocus(() => document.getElementById(checkId(updated.id)));
    } catch {
      setEditError("the task could not be saved. try again.");
      restoreFocus(() => document.getElementById(editTitleId(editingTaskId)));
    } finally {
      clearPending(editingTaskId);
    }
  };

  const deleteTask = async (taskId: string) => {
    const index = tasks.findIndex((task) => task.id === taskId);
    const nextTask = tasks[index + 1] ?? tasks[index - 1] ?? null;
    const restoreFocus = prepareFocus();
    markPending(taskId);
    setActionError(null);
    setStatusMessage(null);
    try {
      const deletedId = await adapter.deleteProjectTask(taskId);
      setTasks((current) => current.filter((item) => item.id !== deletedId));
      setConfirmingDeleteId(null);
      if (editingId === taskId) setEditingId(null);
      setStatusMessage("task deleted.");
      restoreFocus(() => {
        if (nextTask !== null) {
          return document.getElementById(checkId(nextTask.id));
        }
        return document.getElementById(addTitleId);
      });
    } catch {
      setActionError("the task could not be deleted. try again.");
      restoreFocus(() => document.getElementById(checkId(taskId)));
    } finally {
      clearPending(taskId);
    }
  };

  const retryLoad = () => {
    setLoadState("loading");
    setAttempt((count) => count + 1);
  };

  const addDisabled = loadState !== "ready" || adding;

  return (
    <>
      <p aria-atomic="true" aria-live="polite" role="status">
        {statusMessage ?? ""}
      </p>
      <p aria-atomic="true" className="library-inline-error" role="alert">
        {actionError ?? ""}
      </p>
      {loadState === "loading" && <p role="status">loading tasks…</p>}
      {loadState === "error" && (
        <>
          <p className="library-inline-error" role="alert">
            {variant === "detail"
              ? "tasks could not be read."
              : "the checklist could not be loaded."}
          </p>
          <button
            className="library-button library-button--secondary"
            type="button"
            onClick={retryLoad}
          >
            try again
          </button>
        </>
      )}
      {loadState === "ready" && (
        <>
          {tasks.length === 0 ? (
            variant === "detail" ? (
              <>
                <p>no tasks yet</p>
                <p>add the first task</p>
              </>
            ) : (
              <p className="board-card__tasks-summary">no tasks yet.</p>
            )
          ) : variant === "detail" ? null : (
            <p className="board-card__tasks-summary">
              {formatTaskSummary(tasks.length, completedCount)}
            </p>
          )}
          {tasks.length > 0 && (
            <ul className="board-card__tasks-list">
              {tasks.map((task, index) => {
                const busy = pending.has(task.id);
                const completed = task.completedAtMs !== null;
                const checkboxId = checkId(task.id);
                return (
                  <li
                    key={task.id}
                    className="board-card__task"
                    data-completed={completed ? "true" : undefined}
                  >
                    <label
                      className="board-card__task-label"
                      htmlFor={checkboxId}
                    >
                      <input
                        id={checkboxId}
                        type="checkbox"
                        checked={completed}
                        disabled={busy}
                        onChange={() => void toggleTask(task)}
                      />
                      <span
                        className={
                          completed
                            ? "board-card__task-title board-card__task-title--done"
                            : "board-card__task-title"
                        }
                      >
                        <bdi>{task.title}</bdi>
                      </span>
                    </label>
                    {completed && <p className="board-card__task-due">done</p>}
                    {task.notes !== "" && (
                      <p className="board-card__task-notes">
                        <bdi>{task.notes}</bdi>
                      </p>
                    )}
                    {task.dueDateMs !== null && (
                      <p className="board-card__task-due">
                        due {formatTaskDueDate(task.dueDateMs)}
                      </p>
                    )}
                    <div className="board-card__task-buttons">
                      <button
                        className="library-button library-button--secondary"
                        disabled={busy || index === 0}
                        type="button"
                        aria-label={`move ${task.title} up`}
                        onClick={() => void moveTask(task.id, -1)}
                      >
                        up
                      </button>
                      <button
                        className="library-button library-button--secondary"
                        disabled={busy || index === tasks.length - 1}
                        type="button"
                        aria-label={`move ${task.title} down`}
                        onClick={() => void moveTask(task.id, 1)}
                      >
                        down
                      </button>
                      <button
                        className="library-button library-button--secondary"
                        disabled={busy}
                        type="button"
                        onClick={() => startEditing(task)}
                      >
                        edit
                      </button>
                      {confirmingDeleteId === task.id ? (
                        <>
                          <button
                            className="library-button library-button--secondary"
                            disabled={busy}
                            type="button"
                            onClick={() => void deleteTask(task.id)}
                          >
                            confirm delete
                          </button>
                          <button
                            className="library-button library-button--secondary"
                            disabled={busy}
                            type="button"
                            onClick={() => setConfirmingDeleteId(null)}
                          >
                            cancel
                          </button>
                        </>
                      ) : (
                        <button
                          className="library-button library-button--secondary"
                          disabled={busy}
                          type="button"
                          onClick={() => {
                            setConfirmingDeleteId(task.id);
                            setEditingId(null);
                          }}
                        >
                          delete
                        </button>
                      )}
                    </div>
                    {editingId === task.id && (
                      <form
                        className="board-card__task-edit"
                        noValidate
                        onSubmit={(event) => void submitEdit(event)}
                      >
                        <label
                          className="board-card__field"
                          htmlFor={editTitleId(task.id)}
                        >
                          <span>task title</span>
                          <input
                            id={editTitleId(task.id)}
                            maxLength={PROJECT_TASK_TITLE_MAX_LENGTH}
                            type="text"
                            value={editTitle}
                            onChange={(event) =>
                              setEditTitle(event.target.value)
                            }
                          />
                        </label>
                        <label
                          className="board-card__field"
                          htmlFor={editNotesId(task.id)}
                        >
                          <span>task notes</span>
                          <textarea
                            id={editNotesId(task.id)}
                            maxLength={PROJECT_TASK_NOTES_MAX_LENGTH}
                            rows={3}
                            value={editNotes}
                            onChange={(event) =>
                              setEditNotes(event.target.value)
                            }
                          />
                        </label>
                        <label
                          className="board-card__field"
                          htmlFor={editDueId(task.id)}
                        >
                          <span>due date</span>
                          <input
                            id={editDueId(task.id)}
                            type="date"
                            value={editDue}
                            onChange={(event) => setEditDue(event.target.value)}
                          />
                        </label>
                        {editError !== null && (
                          <p className="board-card__error" role="alert">
                            {editError}
                          </p>
                        )}
                        <div className="board-card__task-buttons">
                          <button
                            className="library-button library-button--primary"
                            disabled={busy}
                            type="submit"
                          >
                            save task
                          </button>
                          <button
                            className="library-button library-button--secondary"
                            disabled={busy}
                            type="button"
                            onClick={() => setEditingId(null)}
                          >
                            cancel
                          </button>
                        </div>
                      </form>
                    )}
                  </li>
                );
              })}
            </ul>
          )}
        </>
      )}
      <form
        className="board-card__task-add"
        noValidate
        onSubmit={(event) => void submitAdd(event)}
      >
        <label className="board-card__field" htmlFor={addTitleId}>
          <span>new task title</span>
          <input
            id={addTitleId}
            disabled={addDisabled}
            maxLength={PROJECT_TASK_TITLE_MAX_LENGTH}
            placeholder="tighten the low end"
            type="text"
            value={addingTitle}
            onChange={(event) => setAddingTitle(event.target.value)}
          />
        </label>
        <label className="board-card__field" htmlFor={addNotesId}>
          <span>notes (optional)</span>
          <textarea
            id={addNotesId}
            disabled={addDisabled}
            maxLength={PROJECT_TASK_NOTES_MAX_LENGTH}
            placeholder="reference mix, bypass chain"
            rows={2}
            value={addingNotes}
            onChange={(event) => setAddingNotes(event.target.value)}
          />
        </label>
        <label className="board-card__field" htmlFor={addDueId}>
          <span>due date (optional)</span>
          <input
            id={addDueId}
            disabled={addDisabled}
            type="date"
            value={addingDue}
            onChange={(event) => setAddingDue(event.target.value)}
          />
        </label>
        {addError !== null && (
          <p className="board-card__error" role="alert">
            {addError}
          </p>
        )}
        <button
          className="library-button library-button--primary"
          disabled={addDisabled}
          type="submit"
        >
          {adding ? "adding…" : "add task"}
        </button>
      </form>
    </>
  );
}
