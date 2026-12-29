import { describe, expect, it } from "vitest";
import { createFakeBoardAdapter, makeBoardProject } from "./fake";
import { escapeV1ProjectNoteBody } from "./projectNoteFormat";

describe("fake board adapter project notes", () => {
  it("converts a restored v1 snapshot to literal v2 text without rewriting it", async () => {
    const v1Body = "## literal\n*star* and \\ slash";
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-v1" })],
      notes: {
        "song-v1": {
          title: "Old note",
          body: v1Body,
          documentVersion: 1,
        },
      },
    });
    expect(await adapter.getProjectNote("song-v1")).toMatchObject({
      title: "Old note",
      body: v1Body,
      documentVersion: 1,
      revisionNumber: 1,
    });

    await adapter.setProjectNote("song-v1", "Current", "fresh body", 1);
    const restored = await adapter.restoreProjectNoteRevision("song-v1", 1, 2);
    expect(restored).toMatchObject({
      title: "Old note",
      body: escapeV1ProjectNoteBody(v1Body),
      documentVersion: 2,
      revisionNumber: 3,
    });
    // Restoring the same v1 snapshot again is a no-op.
    expect(await adapter.restoreProjectNoteRevision("song-v1", 1, 3)).toEqual(
      restored,
    );
    const history = await adapter.getProjectNoteHistory("song-v1");
    expect(history.totalRevisions).toBe(3);
    expect(history.revisions[2]).toMatchObject({
      revisionNumber: 1,
      body: v1Body,
      documentVersion: 1,
    });
  });

  it("treats restoring a cleared legacy v1 state as unchanged", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-cleared" })],
      notes: {
        "song-cleared": {
          title: "",
          body: "",
          documentVersion: 1,
        },
      },
    });
    const before = await adapter.getProjectNote("song-cleared");
    expect(before.revisionNumber).toBe(1);
    expect(
      await adapter.restoreProjectNoteRevision("song-cleared", 1, 1),
    ).toEqual(before);
    expect(
      (await adapter.getProjectNoteHistory("song-cleared")).totalRevisions,
    ).toBe(1);
  });
});

describe("fake board adapter project genres", () => {
  it("mirrors the SQLite file-wins predicate and manual write rules", async () => {
    const adapter = createFakeBoardAdapter({
      projects: [makeBoardProject({ projectFileId: "song-file" })],
      genres: {
        "song-project": {
          fileGenreStatus: "present",
          fileGenre: " Techno ",
          manualGenres: ["House"],
        },
      },
    });
    await expect(adapter.getProjectGenre!("song-project")).resolves.toEqual({
      projectId: "song-project",
      fileGenreStatus: "present",
      fileGenre: "Techno",
      manualGenres: ["House"],
      effectiveSource: "file",
      effectiveGenres: ["Techno"],
    });
    // Storage semantics: trim and drop normalized repeats on write.
    await expect(
      adapter.setManualGenres!("song-project", [" disco ", "DISCO", "Ambient"]),
    ).resolves.toEqual(["disco", "Ambient"]);
    await expect(
      adapter.getProjectGenre!("song-project"),
    ).resolves.toMatchObject({
      manualGenres: ["disco", "Ambient"],
      effectiveGenres: ["Techno"],
    });
    for (const invalid of [
      [""],
      ["bad\tgenre"],
      ["x".repeat(81)],
      Array.from({ length: 9 }, (_, i) => `genre-${i}`),
    ]) {
      await expect(
        adapter.setManualGenres!("song-project", invalid),
      ).rejects.toMatchObject({ code: "conflict" });
    }
    // Rejected writes kept the prior values.
    await expect(
      adapter.getProjectGenre!("song-project"),
    ).resolves.toMatchObject({
      manualGenres: ["disco", "Ambient"],
    });
    await expect(adapter.getProjectGenre!("missing")).rejects.toMatchObject({
      code: "not_found",
    });
    // A seeded project file with no genre row stays unknown, never empty.
    await expect(adapter.getProjectGenre!("song-file")).resolves.toMatchObject({
      fileGenreStatus: "unknown",
      effectiveSource: "none",
      effectiveGenres: [],
    });
  });
});
