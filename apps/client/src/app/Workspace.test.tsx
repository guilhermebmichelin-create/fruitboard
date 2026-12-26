import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter } from "react-router";
import { describe, expect, it, vi } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "../board/fake";
import { HomePage } from "./Workspace";

describe("studio overview", () => {
  it("filters by stage and favorite without losing location identity", async () => {
    const user = userEvent.setup();
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "first",
          locationId: "a & b",
          fileName: "Sun.flp",
          stageId: "ws_mix",
          isFavorite: true,
          modifiedAt: "2026-11-01T10:00:00Z",
        }),
        makeBoardProject({
          projectFileId: "second",
          fileName: "Moon.flp",
          modifiedAt: "2026-12-11T10:00:00Z",
        }),
      ],
    });
    render(
      <MemoryRouter>
        <HomePage adapter={adapter} />
      </MemoryRouter>,
    );
    const list = await screen.findByRole("region", { name: "Recent projects" });
    expect(within(list).getAllByRole("link")[0]?.textContent).toContain(
      "Moon.flp",
    );
    const mix = screen.getByRole("button", { name: /Mix/ });
    await user.click(mix);
    expect(screen.queryByText("Moon.flp")).toBeNull();
    expect(
      screen.getByRole("link", { name: /Sun.flp/ }).getAttribute("href"),
    ).toBe("/project/first?location=a%20%26%20b");
    await user.click(mix);
    await user.click(screen.getByRole("button", { name: "Favorites" }));
    expect(screen.queryByText("Moon.flp")).toBeNull();
    await user.click(screen.getByRole("button", { name: /Idea/ }));
    await user.click(screen.getByRole("button", { name: "Show all stages" }));
    expect(screen.getByText("Moon.flp")).toBeTruthy();
    expect(adapter.calls.getBoard).toBe(1);
  });
  it("reveals more files in order and labels a missing file independently of its date", async () => {
    const adapter = createFakeBoardAdapter({
      projects: Array.from({ length: 6 }, (_, i) =>
        makeBoardProject({
          projectFileId: String(i),
          fileName: "Track " + i + ".flp",
          modifiedAt: "2026-11-0" + (i + 1) + "T00:00:00Z",
          presence: i === 0 ? "missing" : "present",
        }),
      ),
    });
    render(
      <MemoryRouter>
        <HomePage adapter={adapter} />
      </MemoryRouter>,
    );
    const more = await screen.findByRole("button", { name: "Show more" });
    expect(screen.queryByText("Track 0.flp")).toBeNull();
    await userEvent.click(more);
    expect(
      screen.getByRole("link", { name: /Track 0.flp.*Missing/ }),
    ).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: "Show fewer" }));
    expect(screen.queryByText("Track 0.flp")).toBeNull();
  });

  it("distinguishes same-name copies by their folders and location links", async () => {
    const adapter = createFakeBoardAdapter({
      projects: ["Mixes", "Bounces"].map((folder, i) =>
        makeBoardProject({
          projectFileId: "file-" + i,
          locationId: "copy-" + i,
          fileName: "Arrival.flp",
          relativePath: folder + "/Arrival.flp",
        }),
      ),
    });
    render(
      <MemoryRouter>
        <HomePage adapter={adapter} />
      </MemoryRouter>,
    );
    const mix = await screen.findByRole("link", { name: /Arrival.flp.*Mixes/ });
    const bounce = screen.getByRole("link", { name: /Arrival.flp.*Bounces/ });
    expect(mix.getAttribute("href")).toContain("location=copy-0");
    expect(bounce.getAttribute("href")).toContain("location=copy-1");
  });

  it("keeps total counts and marks bounded lists without inventing missing tempos", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [
        makeBoardProject({
          projectFileId: "partial",
          bpm: 149,
          compactFacts: {
            baseTempoStatus: "unavailable",
            snapshotOutcome: "partial",
          },
        }),
      ],
      totalProjects: 157,
      truncated: true,
    });
    render(
      <MemoryRouter>
        <HomePage adapter={adapter} />
      </MemoryRouter>,
    );
    expect(await screen.findByText("157")).toBeTruthy();
    expect(screen.getByText(/within the first 100/)).toBeTruthy();
    expect(screen.queryByText("149 bpm")).toBeNull();
    expect(screen.getByText(/partial coverage/)).toBeTruthy();
  });
  it("allows retry after a failed read and provides setup actions without sample data", async () => {
    const adapter = createFakeBoardAdapter();
    vi.spyOn(adapter, "getBoard").mockRejectedValueOnce(new Error("private"));
    render(
      <MemoryRouter>
        <HomePage adapter={adapter} />
      </MemoryRouter>,
    );
    await userEvent.click(
      await screen.findByRole("button", { name: "Reload summary" }),
    );
    expect(await screen.findByText(/Choose a folder/)).toBeTruthy();
    expect(screen.queryByText(/private/)).toBeNull();
    expect(
      screen.getByRole("link", { name: "manage folders" }).getAttribute("href"),
    ).toBe("/preferences");
  });
});
