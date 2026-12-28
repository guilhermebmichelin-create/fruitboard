import { chooseOption } from "../test/chooseOption";
import { fireEvent, render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { LibraryAdapterError } from "../library/contracts";
import { BoardSettings } from "./BoardSettings";
import { BoardPage } from "./BoardPage";
import type { BoardAdapter } from "./contracts";
import { createFakeBoardAdapter, makeBoardProject } from "./fake";

function renderSettings(adapter: ReturnType<typeof createFakeBoardAdapter>) {
  return render(<BoardSettings adapter={adapter} />);
}

describe("BoardSettings", () => {
  it("lists stages in board order with counts and built-in markers", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "a", stageId: "ws_mix" })],
    });
    renderSettings(adapter);

    expect(
      await screen.findByRole("heading", { name: "board stages" }),
    ).toBeTruthy();
    expect(screen.getByText("Idea")).toBeTruthy();
    expect(screen.getAllByText("built-in")).toHaveLength(5);
    expect(screen.getByText("terminal")).toBeTruthy();
    expect(screen.getByText("1 project on the board")).toBeTruthy();
    expect(screen.getByRole("button", { name: "move up Idea" })).toHaveProperty(
      "disabled",
      true,
    );
    expect(
      screen.getByRole("button", { name: "move down Finalized" }),
    ).toHaveProperty("disabled", true);
  });

  it("shows an honest unavailable state without an adapter", async () => {
    render(<BoardSettings adapter={undefined} />);
    expect(
      await screen.findByRole("heading", { name: "board stages" }),
    ).toBeTruthy();
    expect(screen.getByText(/need the desktop adapter/)).toBeTruthy();
  });

  it("adds a stage and returns focus to the name field", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter();
    renderSettings(adapter);
    await screen.findByRole("heading", { name: "board stages" });

    const input = screen.getByLabelText("new stage name");
    await user.type(input, "Review");
    await user.click(screen.getByRole("button", { name: "add stage" }));

    expect(await screen.findByText("Review")).toBeTruthy();
    expect(screen.getByText("stage added.")).toBeTruthy();
    expect(adapter.calls.createStage).toBe(1);
    expect(document.activeElement).toBe(input);
  });

  it("renames inline, restores focus, and cancels with Escape", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter();
    renderSettings(adapter);
    await screen.findByRole("heading", { name: "board stages" });

    await user.click(screen.getByRole("button", { name: "rename Mix" }));
    const input = screen.getByLabelText("stage name");
    expect(document.activeElement).toBe(input);
    await user.clear(input);
    await user.type(input, "Mixdown");
    await user.click(screen.getByRole("button", { name: "save name" }));

    expect(await screen.findByText("Mixdown")).toBeTruthy();
    expect(screen.getByText("stage name saved.")).toBeTruthy();
    expect(adapter.calls.renameStage).toBe(1);
    const renameButton = screen.getByRole("button", { name: "rename Mixdown" });
    expect(document.activeElement).toBe(renameButton);

    await user.click(renameButton);
    const editing = screen.getByLabelText("stage name");
    await user.clear(editing);
    await user.type(editing, "discarded");
    await user.keyboard("{Escape}");
    expect(screen.queryByLabelText("stage name")).toBeNull();
    expect(screen.getByText("Mixdown")).toBeTruthy();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "rename Mixdown" }),
    );
  });

  it("reorders with the keyboard and keeps focus on the move button", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter();
    renderSettings(adapter);
    await screen.findByRole("heading", { name: "board stages" });

    const moveDown = screen.getByRole("button", { name: "move down Idea" });
    moveDown.focus();
    await user.keyboard("{Enter}");

    expect(
      await screen.findByRole("button", { name: "move up Idea" }),
    ).toBeTruthy();
    expect(adapter.calls.reorderStages).toBe(1);
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "move down Idea" }),
    );
    const names = [...document.querySelectorAll(".scan-roots-item strong")].map(
      (element) => element.textContent,
    );
    expect(names.slice(0, 2)).toEqual(["Sketch", "Idea"]);
  });

  it("allows renaming Finalized but prevents deletion before and after the rename", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter();
    renderSettings(adapter);

    const original = await screen.findByRole("button", {
      name: "delete Finalized",
    });
    expect(original).toHaveProperty("disabled", true);
    await user.click(original);
    expect(screen.queryByText(/this cannot be undone/)).toBeNull();

    await user.click(screen.getByRole("button", { name: "rename Finalized" }));
    const input = screen.getByLabelText("stage name");
    await user.clear(input);
    await user.type(input, "Ready");
    await user.click(screen.getByRole("button", { name: "save name" }));

    const renamed = await screen.findByRole("button", { name: "delete Ready" });
    expect(renamed).toHaveProperty("disabled", true);
    await user.click(renamed);
    expect(screen.queryByText(/this cannot be undone/)).toBeNull();
    expect(adapter.calls.deleteStage).toBe(0);
    expect((await adapter.getBoard()).stages).toContainEqual(
      expect.objectContaining({
        name: "Ready",
        builtInKey: "finished",
        isTerminal: true,
      }),
    );
  });

  it("refuses direct deletion of Finalized even with a replacement", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({ projectFileId: "a", stageId: "ws_finished" }),
      ],
    });
    const before = await adapter.getBoard();
    await expect(
      adapter.deleteStage("ws_finished", "ws_mix"),
    ).rejects.toMatchObject({ code: "conflict" });
    expect(await adapter.getBoard()).toEqual(before);
  });

  it("deletes an empty custom Finalized after confirmation while protecting its built-in namesake", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter();
    await adapter.createStage("Finalized");
    renderSettings(adapter);
    await screen.findByRole("heading", { name: "board stages" });

    expect(
      screen.getByRole("button", { name: "delete Finalized (stage 5)" }),
    ).toHaveProperty("disabled", true);
    await user.click(
      screen.getByRole("button", { name: "delete Finalized (stage 6)" }),
    );
    const warning = screen.getByText(/this cannot be undone/);
    expect(warning.textContent).toContain("0 projects");
    expect(document.activeElement).toBe(warning);
    expect(
      screen
        .getByLabelText("move projects to")
        .getAttribute("aria-describedby"),
    ).toBe(warning.id);
    expect(
      screen
        .getByRole("button", { name: "delete stage Finalized (stage 6)" })
        .getAttribute("aria-describedby"),
    ).toBe(warning.id);
    await user.click(
      screen.getByRole("button", { name: "delete stage Finalized (stage 6)" }),
    );

    expect(await screen.findByText("stage deleted.")).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "delete Finalized" }),
    ).toHaveProperty("disabled", true);
    expect(adapter.calls.deleteStage).toBe(1);
    expect(document.activeElement).toBe(
      screen.getByLabelText("new stage name"),
    );
  });

  it("requires a replacement stage before deleting a stage with projects", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "a", stageId: "ws_mix" })],
    });
    renderSettings(adapter);
    await screen.findByRole("heading", { name: "board stages" });

    await user.click(screen.getByRole("button", { name: "delete Mix" }));
    const confirm = screen.getByRole("button", { name: "delete stage Mix" });
    expect(confirm).toHaveProperty("disabled", true);
    const warning = screen.getByText(/has 1 project on the board/);
    expect(document.activeElement).toBe(warning);
    expect(confirm.getAttribute("aria-describedby")).toBe(warning.id);
    await user.click(screen.getByRole("button", { name: "keep Mix" }));
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "delete Mix" }),
    );
    await user.click(screen.getByRole("button", { name: "delete Mix" }));
    const reopenedConfirm = screen.getByRole("button", {
      name: "delete stage Mix",
    });

    await chooseOption(
      user,
      screen.getByLabelText("move projects to"),
      "ws_sketch",
    );
    expect(reopenedConfirm).toHaveProperty("disabled", false);
    await user.click(reopenedConfirm);

    expect(await screen.findByText("stage deleted.")).toBeTruthy();
    const { projects, stages } = await adapter.getBoard();
    expect(projects[0]?.stageId).toBe("ws_sketch");
    expect(stages.some((stage) => stage.id === "ws_mix")).toBe(false);
  });

  it("keeps the confirmation panel open when the server reports a conflict", async () => {
    const user = userEvent.setup();
    const base = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "a", stageId: "ws_mix" })],
    });
    const adapter: BoardAdapter = {
      ...base,
      deleteStage: vi
        .fn()
        .mockRejectedValue(new LibraryAdapterError("conflict")),
    };
    render(<BoardSettings adapter={adapter} />);
    await screen.findByRole("heading", { name: "board stages" });

    await user.click(screen.getByRole("button", { name: "delete Mix" }));
    await chooseOption(
      user,
      screen.getByLabelText("move projects to"),
      "ws_sketch",
    );
    await user.click(screen.getByRole("button", { name: "delete stage Mix" }));

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).toContain("choose a replacement stage");
    expect(document.activeElement).toBe(
      screen.getByLabelText("move projects to"),
    );
    expect(
      screen.getByRole("button", { name: "delete stage Mix" }),
    ).toBeTruthy();
  });

  it("associates the only-stage reason with the disabled delete control", async () => {
    const stages = (await createFakeBoardAdapter().getBoard()).stages;
    const adapter = createFakeBoardAdapter({ stages: stages.slice(0, 1) });
    renderSettings(adapter);
    const button = await screen.findByRole("button", { name: "delete Idea" });
    const reason = screen.getByText("keep at least one stage on the board.");
    expect(button).toHaveProperty("disabled", true);
    expect(button.getAttribute("aria-describedby")).toBe(reason.id);
  });

  it("shows a retryable error state when stages cannot be loaded", async () => {
    const base = createFakeBoardAdapter();
    const adapter: BoardAdapter = {
      ...base,
      getBoard: vi.fn().mockRejectedValue(new LibraryAdapterError("internal")),
    };
    render(<BoardSettings adapter={adapter} />);

    expect(
      await screen.findByRole("heading", {
        name: "board stages unavailable",
      }),
    ).toBeTruthy();
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain("were not changed");
    expect(
      screen.getAllByText("your board stages were not changed."),
    ).toHaveLength(1);
    expect(screen.getByText("your board stages were not changed.")).toBe(alert);
    expect(screen.getByRole("button", { name: "try again" })).toBeTruthy();
  });

  it("keeps the same live-region nodes across loading, error and ready states", async () => {
    const user = userEvent.setup();
    const base = createFakeBoardAdapter();
    let calls = 0;
    const adapter: BoardAdapter = {
      ...base,
      getBoard: vi.fn(async (...args: Parameters<BoardAdapter["getBoard"]>) => {
        calls += 1;
        if (calls === 1) throw new LibraryAdapterError("internal");
        return base.getBoard(...args);
      }),
    };
    render(<BoardSettings adapter={adapter} />);

    const status = await screen.findByText("loading your board stages…");
    const alert = screen.getByRole("alert");

    expect(
      await screen.findByRole("heading", {
        name: "board stages unavailable",
      }),
    ).toBeTruthy();
    expect(document.contains(status)).toBe(true);
    expect(status.textContent).toBe("");
    expect(screen.getByRole("alert")).toBe(alert);
    expect(alert.textContent).toContain("were not changed");
    expect(
      screen.getAllByText("your board stages were not changed."),
    ).toHaveLength(1);

    await user.click(screen.getByRole("button", { name: "try again" }));
    expect(
      await screen.findByRole("heading", { name: "board stages" }),
    ).toBeTruthy();
    expect(document.contains(status)).toBe(true);
    expect(screen.getByRole("alert")).toBe(alert);
    expect(alert.textContent).toBe("");
  });

  it("reflects a rename on the board immediately", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "a", stageId: "ws_idea" })],
    });
    const settings = renderSettings(adapter);
    await screen.findByRole("heading", { name: "board stages" });

    await user.click(screen.getByRole("button", { name: "rename Idea" }));
    const input = screen.getByLabelText("stage name");
    await user.clear(input);
    await user.type(input, "inbox");
    await user.click(screen.getByRole("button", { name: "save name" }));
    expect(await screen.findByText("inbox")).toBeTruthy();
    settings.unmount();

    render(
      <MemoryRouter>
        <BoardPage adapter={adapter} />
      </MemoryRouter>,
    );
    expect(await screen.findByRole("heading", { name: "inbox" })).toBeTruthy();
  });

  it("keeps focus on the opposite move button when a move reaches the edge", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter();
    renderSettings(adapter);
    await screen.findByRole("heading", { name: "board stages" });

    const moveUp = screen.getByRole("button", { name: "move up Sketch" });
    moveUp.focus();
    await user.keyboard("{Enter}");

    expect(
      await screen.findByText("Sketch moved to position 1 of 5."),
    ).toBeTruthy();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "move down Sketch" }),
    );
  });

  it("restores focus to the rename input when saving fails", async () => {
    const user = userEvent.setup();
    const base = createFakeBoardAdapter();
    const adapter: BoardAdapter = {
      ...base,
      renameStage: vi
        .fn()
        .mockRejectedValue(new LibraryAdapterError("internal")),
    };
    render(<BoardSettings adapter={adapter} />);
    await screen.findByRole("heading", { name: "board stages" });

    await user.click(screen.getByRole("button", { name: "rename Mix" }));
    const input = screen.getByLabelText("stage name");
    await user.clear(input);
    await user.type(input, "Mixdown");
    await user.click(screen.getByRole("button", { name: "save name" }));

    expect(await screen.findByRole("alert")).toBeTruthy();
    expect(screen.getByLabelText("stage name")).toBe(input);
    expect(document.activeElement).toBe(input);
  });

  it("disambiguates controls for stages that share a name", async () => {
    const adapter = createFakeBoardAdapter();
    await adapter.createStage("review");
    await adapter.createStage("review");
    renderSettings(adapter);
    await screen.findByRole("heading", { name: "board stages" });

    expect(
      screen.getByRole("button", { name: "rename review (stage 6)" }),
    ).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "rename review (stage 7)" }),
    ).toBeTruthy();
  });

  it("limits stage names to 80 characters by code point", async () => {
    const adapter = createFakeBoardAdapter();
    renderSettings(adapter);
    await screen.findByRole("heading", { name: "board stages" });

    const input = screen.getByLabelText("new stage name");
    fireEvent.change(input, { target: { value: "á".repeat(90) } });
    expect((input as HTMLInputElement).value).toHaveLength(80);
    fireEvent.change(input, { target: { value: "\u{1f3a7}".repeat(90) } });
    expect([...(input as HTMLInputElement).value]).toHaveLength(80);
  });

  it("keeps exact totals when deleting a long lane into a just-created stage", async () => {
    const user = userEvent.setup();
    const projects = Array.from({ length: 100 }, (_, index) =>
      makeBoardProject({
        projectFileId: `long-${index}`,
        stageId: "ws_mix",
      }),
    );
    const adapter = createFakeBoardAdapter({
      projects,
      counts: [
        { stageId: "ws_idea", totalCount: 0 },
        { stageId: "ws_sketch", totalCount: 0 },
        { stageId: "ws_arrangement", totalCount: 0 },
        { stageId: "ws_mix", totalCount: 150 },
        { stageId: "ws_finished", totalCount: 0 },
      ],
    });
    renderSettings(adapter);
    await screen.findByRole("heading", { name: "board stages" });
    // Exact total from the bounded read, not the 100 loaded cards.
    expect(screen.getByText("150 projects on the board")).toBeTruthy();

    const input = screen.getByLabelText("new stage name");
    await user.type(input, "extra");
    await user.click(screen.getByRole("button", { name: "add stage" }));
    expect(await screen.findByText("extra")).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "delete Mix" }));
    await user.click(screen.getByLabelText("move projects to"));
    await user.click(screen.getByRole("option", { name: "extra" }));
    await user.click(screen.getByRole("button", { name: "delete stage Mix" }));

    expect(await screen.findByText("stage deleted.")).toBeTruthy();
    expect(screen.getByText("150 projects on the board")).toBeTruthy();
    expect(adapter.calls.deleteStage).toBe(1);
  });

  it("has no automated axe violations in ready, editing, and confirming states", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "a", stageId: "ws_mix" })],
    });
    const view = renderSettings(adapter);
    await screen.findByRole("heading", { name: "board stages" });
    let results = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations).toEqual([]);

    await user.click(screen.getByRole("button", { name: "rename Mix" }));
    results = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations).toEqual([]);

    await user.keyboard("{Escape}");
    await user.click(screen.getByRole("button", { name: "delete Mix" }));
    results = await axe.run(view.container, {
      rules: { "color-contrast": { enabled: false } },
    });
    expect(results.violations).toEqual([]);
    view.unmount();

    const item = within(view.container).queryByText("Mix", { exact: true });
    expect(item).toBeNull();
  });
});
