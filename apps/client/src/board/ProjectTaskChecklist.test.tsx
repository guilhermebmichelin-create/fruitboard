import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "./fake";
import { ProjectTaskChecklist } from "./ProjectTaskChecklist";
import type { BoardAdapter } from "./contracts";

async function renderChecklist(adapter: BoardAdapter) {
  const view = render(
    <ProjectTaskChecklist
      adapter={adapter}
      idPrefix="test"
      project={makeBoardProject({ projectFileId: "song-a" })}
    />,
  );
  await screen.findByText("Draft");
  return view;
}

function failingAdapter() {
  return createFakeBoardAdapter({
    projects: [makeBoardProject({ projectFileId: "song-a" })],
    tasks: {
      "song-a": [{ title: "Draft" }, { title: "Second" }],
    },
  });
}

describe("ProjectTaskChecklist action failures", () => {
  it("announces a toggle failure through the persistent alert without refocusing the checkbox initiator", async () => {
    const user = userEvent.setup();
    const adapter = failingAdapter();
    let rejectToggle!: (error: Error) => void;
    adapter.setTaskCompleted = () =>
      new Promise((_resolve, reject) => {
        rejectToggle = reject;
      });
    await renderChecklist(adapter);
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toBe("");
    const checkbox = screen.getByRole("checkbox", { name: "Draft" });
    const focusSpy = vi.spyOn(checkbox, "focus");

    await user.click(checkbox);
    await waitFor(() => expect(rejectToggle).toBeDefined());
    // The click itself focused the checkbox; the failure path must not
    // focus it again, or the initiator is announced alongside the alert.
    focusSpy.mockClear();
    await act(async () => {
      rejectToggle(new Error("update failed"));
      await Promise.resolve();
    });

    await waitFor(() =>
      expect(alert.textContent).toBe(
        "the task could not be updated. try again.",
      ),
    );
    expect(screen.getByRole("alert")).toBe(alert);
    expect(
      screen.getAllByRole("alert").filter((el) => el.textContent !== ""),
    ).toHaveLength(1);
    // No refocus call: the failure announces in place through the alert.
    // Where focus settles (body vs. the still-focused checkbox) depends on
    // how the DOM handles disabling the pending initiator, so it is not
    // asserted here.
    expect(focusSpy).not.toHaveBeenCalled();
  });

  it("announces a reorder failure through the persistent alert without refocusing the checkbox initiator", async () => {
    const user = userEvent.setup();
    const adapter = failingAdapter();
    adapter.reorderProjectTasks = () =>
      Promise.reject(new Error("reorder failed"));
    await renderChecklist(adapter);
    const alert = screen.getByRole("alert");
    const checkbox = screen.getByRole("checkbox", { name: "Draft" });

    await user.click(screen.getByRole("button", { name: "move Draft down" }));

    await waitFor(() =>
      expect(alert.textContent).toBe(
        "the order could not be saved. try again.",
      ),
    );
    expect(screen.getByRole("alert")).toBe(alert);
    expect(
      screen.getAllByRole("alert").filter((el) => el.textContent !== ""),
    ).toHaveLength(1);
    expect(document.activeElement).not.toBe(checkbox);
  });

  it("announces an add failure through the persistent alert without moving focus to the title field", async () => {
    const user = userEvent.setup();
    const adapter = failingAdapter();
    adapter.addProjectTask = () => Promise.reject(new Error("add failed"));
    await renderChecklist(adapter);
    const alert = screen.getByRole("alert");
    const title = screen.getByLabelText("new task title");
    await user.type(title, "New task");

    await user.click(screen.getByRole("button", { name: "add task" }));

    await waitFor(() =>
      expect(alert.textContent).toBe("the task could not be added. try again."),
    );
    expect(screen.getByRole("alert")).toBe(alert);
    expect(
      screen.getAllByRole("alert").filter((el) => el.textContent !== ""),
    ).toHaveLength(1);
    expect(document.activeElement).not.toBe(title);
    expect(title).toHaveProperty("value", "New task");
  });

  it("announces an edit failure through the persistent alert without moving focus to the edit field", async () => {
    const user = userEvent.setup();
    const adapter = failingAdapter();
    adapter.updateProjectTask = () => Promise.reject(new Error("save failed"));
    await renderChecklist(adapter);
    const alert = screen.getByRole("alert");

    await user.click(screen.getAllByRole("button", { name: "edit" })[0]!);
    const title = screen.getByLabelText("task title");
    await user.clear(title);
    await user.type(title, "Edited draft");
    await user.click(screen.getByRole("button", { name: "save task" }));

    await waitFor(() =>
      expect(alert.textContent).toBe("the task could not be saved. try again."),
    );
    expect(screen.getByRole("alert")).toBe(alert);
    expect(
      screen.getAllByRole("alert").filter((el) => el.textContent !== ""),
    ).toHaveLength(1);
    expect(document.activeElement).not.toBe(title);
    expect(title).toHaveProperty("value", "Edited draft");
  });

  it("announces a delete failure through the persistent alert without refocusing the checkbox initiator", async () => {
    const user = userEvent.setup();
    const adapter = failingAdapter();
    adapter.deleteProjectTask = () =>
      Promise.reject(new Error("delete failed"));
    await renderChecklist(adapter);
    const alert = screen.getByRole("alert");
    const checkbox = screen.getByRole("checkbox", { name: "Draft" });

    await user.click(screen.getAllByRole("button", { name: "delete" })[0]!);
    await user.click(screen.getByRole("button", { name: "confirm delete" }));

    await waitFor(() =>
      expect(alert.textContent).toBe(
        "the task could not be deleted. try again.",
      ),
    );
    expect(screen.getByRole("alert")).toBe(alert);
    expect(
      screen.getAllByRole("alert").filter((el) => el.textContent !== ""),
    ).toHaveLength(1);
    expect(document.activeElement).not.toBe(checkbox);
    expect(screen.getByRole("button", { name: "confirm delete" })).toBeTruthy();
  });
});
