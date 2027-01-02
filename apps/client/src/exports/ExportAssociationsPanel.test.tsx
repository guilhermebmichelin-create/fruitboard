import { chooseOption } from "../test/chooseOption";
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { describe, expect, it, vi } from "vitest";
import type { AppHealth, PlatformPort, ScanRoot } from "../platform/contracts";
import {
  ExportAssociationsError,
  type ExportAssociationPage,
  type ExportAssociationsAdapter,
  type ExportCandidatePage,
  type PlaybackSession,
} from "./contracts";
import {
  createFakeExportAssociationsAdapter,
  makeAssociation,
  makeAssociationPage,
  makeCandidate,
  makeCandidatePage,
  makeEvidence,
  makeReplacement,
  TEST_FINGERPRINT_A,
  TEST_FINGERPRINT_B,
} from "./fake";
import { ExportAssociationsPanel } from "./ExportAssociationsPanel";

const projectId = "project-1";
const rootId = "root-1";
const headingId = "project-detail-exports-title";
type PlaybackAccess = Pick<PlatformPort, "getAppHealth" | "listScanRoots">;

function panel(
  adapter: ExportAssociationsAdapter | undefined,
  fileId = projectId,
  folderId = rootId,
  playbackAccess?: PlaybackAccess,
  onOpenPlaybackPreferences?: () => void,
) {
  return (
    <section aria-labelledby={headingId}>
      <h2 id={headingId} tabIndex={-1}>
        Exports
      </h2>
      <ExportAssociationsPanel
        adapter={adapter}
        headingId={headingId}
        projectDisplayFilename="Song.flp"
        projectFileId={fileId}
        rootId={folderId}
        playbackAccess={playbackAccess}
        onOpenPlaybackPreferences={onOpenPlaybackPreferences}
      />
    </section>
  );
}

function renderPanel(adapter: ExportAssociationsAdapter | undefined) {
  return render(panel(adapter));
}

function spyAdapter(base: ExportAssociationsAdapter) {
  return {
    enumerateExports: vi.fn((rootId: string) => base.enumerateExports(rootId)),
    listProjectAssociations: vi.fn(
      (projectFileId: string, cursor: string | null) =>
        base.listProjectAssociations(projectFileId, cursor),
    ),
    listCandidates: vi.fn((rootId: string, cursor: string | null) =>
      base.listCandidates(rootId, cursor),
    ),
    recomputeAssociations: vi.fn(() => base.recomputeAssociations()),
    confirmAssociation: vi.fn((id: string, fp: string) =>
      base.confirmAssociation(id, fp),
    ),
    rejectAssociation: vi.fn((id: string, fp: string) =>
      base.rejectAssociation(id, fp),
    ),
    associateManually: vi.fn((project: string, audio: string, fp: string) =>
      base.associateManually(project, audio, fp),
    ),
    reconfirmReplacedExport: vi.fn(
      (id: string, oldFp: string, replacement: string, newFp: string) =>
        base.reconfirmReplacedExport(id, oldFp, replacement, newFp),
    ),
    removeAssociation: vi.fn((id: string, fp: string) =>
      base.removeAssociation(id, fp),
    ),
    createPlaybackSession: vi.fn((id: string, fp: string) =>
      base.createPlaybackSession(id, fp),
    ),
    stopPlaybackSession: vi.fn((sessionId: string) =>
      base.stopPlaybackSession(sessionId),
    ),
  };
}

async function expectNoAxeViolations(container: HTMLElement) {
  const results = await axe.run(container, {
    rules: { "color-contrast": { enabled: false } },
  });
  expect(
    results.violations.map(({ id, nodes }) => ({
      id,
      targets: nodes.map((node) => node.target),
    })),
  ).toEqual([]);
}

describe("ExportAssociationsPanel", () => {
  it("shows likely evidence with rule version and never auto-confirms on render, focus, or refresh", async () => {
    const base = createFakeExportAssociationsAdapter({
      associations: [
        makeAssociation({
          id: "assoc-1",
          projectFileId: projectId,
          exportedAudioId: "audio-1",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    const confirm = await screen.findByRole("button", {
      name: "Confirm association Song.wav",
    });
    expect(screen.getByText("Likely match")).toBeTruthy();
    expect(screen.getByText(/Rule version:/).textContent).toContain(
      "export-match-v1",
    );
    expect(
      screen.getAllByText(/Normalized filename stem exactly matches \(\+100\)/)
        .length,
    ).toBeGreaterThanOrEqual(1);
    expect(
      screen.getAllByText(/Same folder \(\+20\)/).length,
    ).toBeGreaterThanOrEqual(1);
    expect(adapter.confirmAssociation).not.toHaveBeenCalled();
    expect(adapter.rejectAssociation).not.toHaveBeenCalled();
    expect(adapter.recomputeAssociations).not.toHaveBeenCalled();
    expect(base.recomputeCalls()).toBe(0);

    expect(
      container.querySelector('[data-association-state="populated"]'),
    ).toBeTruthy();
    confirm.focus();
    await user.tab();
    await user.tab();
    window.dispatchEvent(new Event("focus"));
    expect(adapter.confirmAssociation).not.toHaveBeenCalled();
    expect(adapter.recomputeAssociations).not.toHaveBeenCalled();

    await user.click(
      screen.getByRole("button", { name: "Find likely matches" }),
    );
    await waitFor(() =>
      expect(adapter.recomputeAssociations).toHaveBeenCalledTimes(1),
    );
    expect(adapter.confirmAssociation).not.toHaveBeenCalled();
    expect(base.associations()[0]?.state).toBe("suggested");
    expect(
      await screen.findByText(/Nothing was confirmed automatically/),
    ).toBeTruthy();
    await expectNoAxeViolations(container);
  });

  it("confirms and rejects explicitly, preserves rejection memory, announces, and restores focus", async () => {
    const base = createFakeExportAssociationsAdapter({
      associations: [
        makeAssociation({
          id: "assoc-1",
          projectFileId: projectId,
          exportedAudioId: "audio-1",
          exportDisplayFilename: "Song.wav",
        }),
        makeAssociation({
          id: "assoc-2",
          projectFileId: projectId,
          exportedAudioId: "audio-2",
          exportDisplayFilename: "Mix.flac",
          fingerprint: TEST_FINGERPRINT_B,
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    renderPanel(adapter);
    const confirm = await screen.findByRole("button", {
      name: "Confirm association Song.wav",
    });
    await user.click(confirm);
    await waitFor(() =>
      expect(adapter.confirmAssociation).toHaveBeenCalledWith(
        "assoc-1",
        TEST_FINGERPRINT_A,
      ),
    );
    expect(await screen.findByText("Song.wav confirmed.")).toBeTruthy();
    const remove = await screen.findByRole("button", {
      name: "Remove association Song.wav",
    });
    expect(screen.getByText(/Manual confirm at/)).toBeTruthy();
    expect(
      base.associations().find((item) => item.id === "assoc-1")?.state,
    ).toBe("confirmed");
    await waitFor(() => expect(document.activeElement).toBe(remove));

    const reject = await screen.findByRole("button", {
      name: "Reject association Mix.flac",
    });
    await user.click(reject);
    await waitFor(() =>
      expect(adapter.rejectAssociation).toHaveBeenCalledWith(
        "assoc-2",
        TEST_FINGERPRINT_B,
      ),
    );
    expect(
      await screen.findByText(
        "Mix.flac rejected. It will not be suggested again.",
      ),
    ).toBeTruthy();
    expect(
      screen.queryByRole("button", { name: "Confirm association Mix.flac" }),
    ).toBeNull();
    const rejectedRow = screen
      .getByText("Mix.flac")
      .closest("li") as HTMLElement;
    expect(
      within(rejectedRow).getByText("Rejected - not suggested again"),
    ).toBeTruthy();
    const removeRejected = within(rejectedRow).getByRole("button", {
      name: "Remove association Mix.flac",
    });
    await waitFor(() => expect(document.activeElement).toBe(removeRejected));

    await user.click(removeRejected);
    await waitFor(() =>
      expect(adapter.removeAssociation).toHaveBeenCalledWith(
        "assoc-2",
        TEST_FINGERPRINT_B,
      ),
    );
    expect(
      await screen.findByText(
        "Association for Mix.flac removed. The audio file was not changed.",
      ),
    ).toBeTruthy();
    expect(base.associations().some((item) => item.id === "assoc-2")).toBe(
      false,
    );
  });

  it("keeps the picker trigger and its target accessible across instances and reopening", async () => {
    const adapter = spyAdapter(
      createFakeExportAssociationsAdapter({
        candidates: [makeCandidate({ exportedAudioId: "audio-1" })],
      }),
    );
    const user = userEvent.setup();
    const first = renderPanel(adapter);
    const second = renderPanel(adapter);
    const firstPanel = within(first.container);
    const secondPanel = within(second.container);
    const trigger = await firstPanel.findByRole("button", {
      name: "Associate an export manually",
    });
    const otherTrigger = await secondPanel.findByRole("button", {
      name: "Associate an export manually",
    });
    expect(adapter.listCandidates).not.toHaveBeenCalled();
    expect(trigger.getAttribute("aria-expanded")).toBe("false");
    expect(trigger.hasAttribute("aria-controls")).toBe(false);

    trigger.focus();
    await user.keyboard("{Enter}");
    expect(
      firstPanel.getByRole("button", { name: "Close manual association" }),
    ).toBe(trigger);
    expect(document.activeElement).toBe(trigger);
    expect(trigger.getAttribute("aria-expanded")).toBe("true");
    const firstId = trigger.getAttribute("aria-controls");
    expect(firstId).toBeTruthy();
    expect(document.getElementById(firstId!)).toBe(
      first.container.querySelector(".export-associations__picker"),
    );
    const select = await firstPanel.findByLabelText("Export candidate");
    await user.tab();
    expect(document.activeElement).toBe(select);

    await user.click(otherTrigger);
    await secondPanel.findByLabelText("Export candidate");
    const secondId = otherTrigger.getAttribute("aria-controls");
    expect(secondId).toBeTruthy();
    expect(secondId).not.toBe(firstId);
    expect(document.getElementById(secondId!)).toBe(
      second.container.querySelector(".export-associations__picker"),
    );
    expect(select.id).not.toBe(
      secondPanel.getByLabelText("Export candidate").id,
    );
    expect(adapter.listCandidates).toHaveBeenCalledTimes(2);

    trigger.focus();
    await user.keyboard(" ");
    expect(document.activeElement).toBe(trigger);
    expect(trigger.getAttribute("aria-expanded")).toBe("false");
    expect(trigger.hasAttribute("aria-controls")).toBe(false);
    expect(document.getElementById(firstId!)).toBeNull();
    expect(otherTrigger.getAttribute("aria-expanded")).toBe("true");
    await user.keyboard("{Enter}");
    expect(
      firstPanel.getByRole("button", { name: "Close manual association" }),
    ).toBe(trigger);
    expect(trigger.getAttribute("aria-expanded")).toBe("true");
    expect(trigger.getAttribute("aria-controls")).toBe(firstId);
    expect(document.getElementById(firstId!)).toBe(
      first.container.querySelector(".export-associations__picker"),
    );
    expect(document.activeElement).toBe(trigger);
    await firstPanel.findByLabelText("Export candidate");
    expect(adapter.listCandidates).toHaveBeenCalledTimes(3);
  });

  it("manual association requires opening, selecting, and clicking with opaque IDs only", async () => {
    const base = createFakeExportAssociationsAdapter({
      projectDisplayFilename: "Song.flp",
      candidates: [
        makeCandidate({
          exportedAudioId: "audio-1",
          displayFilename: "Song.wav",
        }),
        makeCandidate({
          exportedAudioId: "audio-2",
          displayFilename: "Other.wav",
          locationId: "location-2",
          fingerprint: TEST_FINGERPRINT_B,
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    renderPanel(adapter);
    expect(await screen.findByText("No export associations yet")).toBeTruthy();
    expect(adapter.listCandidates).not.toHaveBeenCalled();
    expect(adapter.associateManually).not.toHaveBeenCalled();
    expect(screen.queryByRole("textbox")).toBeNull();

    await user.click(
      screen.getByRole("button", { name: "Associate an export manually" }),
    );
    const select = await screen.findByLabelText("Export candidate");
    await waitFor(() =>
      expect(adapter.listCandidates).toHaveBeenCalledTimes(1),
    );
    expect(adapter.associateManually).not.toHaveBeenCalled();
    const associate = screen.getByRole<HTMLButtonElement>("button", {
      name: "Associate selected export",
    });
    expect(associate.disabled).toBe(true);

    await chooseOption(user, select, "audio-2");
    expect(adapter.associateManually).not.toHaveBeenCalled();
    expect(associate.disabled).toBe(false);
    await user.click(associate);
    await waitFor(() =>
      expect(adapter.associateManually).toHaveBeenCalledWith(
        projectId,
        "audio-2",
        TEST_FINGERPRINT_B,
      ),
    );
    expect(
      await screen.findByText(/Other.wav associated manually\./),
    ).toBeTruthy();
    expect(base.associations()[0]?.origin).toBe("manual_association");
    expect(base.associations()[0]?.suggestion).toBeNull();
    expect(
      screen.getByRole("button", { name: "Remove association Other.wav" }),
    ).toBeTruthy();
    expect(screen.queryByRole("textbox")).toBeNull();
  });

  it("shows replacement identity/fingerprint and requires explicit re-confirmation", async () => {
    const old = makeAssociation({
      id: "assoc-old",
      projectFileId: projectId,
      exportedAudioId: "audio-old",
      state: "confirmed",
      replacement: makeReplacement({
        replacementExportedAudioId: "audio-new",
        replacementDisplayFilename: "Song.wav",
      }),
      playbackGate: "replacement_reconfirmation_required",
    });
    const base = createFakeExportAssociationsAdapter({
      projectDisplayFilename: "Song.flp",
      associations: [old],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    renderPanel(adapter);
    expect(
      await screen.findByRole("heading", {
        name: "Replacement re-confirmation required",
      }),
    ).toBeTruthy();
    expect(screen.getByText(/File identity changed/)).toBeTruthy();
    expect(screen.getByText(TEST_FINGERPRINT_A)).toBeTruthy();
    expect(screen.getByText(TEST_FINGERPRINT_B)).toBeTruthy();
    expect(
      screen.getByText(/old association and manual decision stay in history/),
    ).toBeTruthy();
    expect(adapter.reconfirmReplacedExport).not.toHaveBeenCalled();
    const reconfirm = screen.getByRole("button", {
      name: "Re-confirm replacement Song.wav",
    });
    reconfirm.focus();
    expect(adapter.reconfirmReplacedExport).not.toHaveBeenCalled();
    await user.click(reconfirm);
    await waitFor(() =>
      expect(adapter.reconfirmReplacedExport).toHaveBeenCalledWith(
        "assoc-old",
        TEST_FINGERPRINT_A,
        "audio-new",
        TEST_FINGERPRINT_B,
      ),
    );
    expect(
      await screen.findByText("Replacement for Song.wav re-confirmed."),
    ).toBeTruthy();
    expect(
      await screen.findByRole("heading", { name: "Confirmed (1)" }),
    ).toBeTruthy();
    expect(
      screen.getByRole("heading", {
        name: "Rejected and historical associations (1)",
      }),
    ).toBeTruthy();
    const oldState = base
      .associations()
      .find((item) => item.id === "assoc-old");
    expect(oldState?.state).toBe("confirmed");
    expect(oldState?.replacement?.reconfirmedByAssociationId).toBeTruthy();
    expect(screen.getByText(/Historical confirmed association/)).toBeTruthy();
    expect(
      screen.getByText(/Replacement re-confirmed in association/),
    ).toBeTruthy();
  });

  it("keeps replacement re-confirmation pending after common confirmation of the replacement suggestion", async () => {
    const old = makeAssociation({
      id: "assoc-old",
      projectFileId: projectId,
      exportedAudioId: "audio-old",
      state: "confirmed",
      fingerprint: TEST_FINGERPRINT_A,
      replacement: makeReplacement({
        replacementExportedAudioId: "audio-new",
        replacementDisplayFilename: "Song.wav",
        previousFingerprint: TEST_FINGERPRINT_A,
        replacementFingerprint: TEST_FINGERPRINT_B,
      }),
      playbackGate: "replacement_reconfirmation_required",
    });
    const suggestion = makeAssociation({
      id: "assoc-new",
      projectFileId: projectId,
      exportedAudioId: "audio-new",
      exportDisplayFilename: "Song.wav",
      fingerprint: TEST_FINGERPRINT_B,
    });
    const base = createFakeExportAssociationsAdapter({
      projectDisplayFilename: "Song.flp",
      associations: [old, suggestion],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    renderPanel(adapter);
    expect(
      await screen.findByRole("heading", {
        name: "Replacement re-confirmation required",
      }),
    ).toBeTruthy();
    await user.click(
      screen.getByRole("button", { name: "Confirm association Song.wav" }),
    );
    await waitFor(() =>
      expect(adapter.confirmAssociation).toHaveBeenCalledWith(
        "assoc-new",
        TEST_FINGERPRINT_B,
      ),
    );
    expect(
      await screen.findByText(
        "Confirmed - replacement requires re-confirmation before replay",
      ),
    ).toBeTruthy();
    expect(
      screen.getByRole("heading", {
        name: "Replacement re-confirmation required",
      }),
    ).toBeTruthy();
    expect(
      screen.getByRole("button", {
        name: "Re-confirm replacement Song.wav",
      }),
    ).toBeTruthy();
    const afterCommon = base.associations();
    expect(
      afterCommon.find((item) => item.id === "assoc-new")?.playbackGate,
    ).toBe("replacement_reconfirmation_required");
    expect(
      afterCommon.find((item) => item.id === "assoc-old")?.replacement
        ?.reconfirmedByAssociationId,
    ).toBeNull();

    await user.click(
      screen.getByRole("button", {
        name: "Re-confirm replacement Song.wav",
      }),
    );
    await waitFor(() =>
      expect(adapter.reconfirmReplacedExport).toHaveBeenCalledWith(
        "assoc-old",
        TEST_FINGERPRINT_A,
        "audio-new",
        TEST_FINGERPRINT_B,
      ),
    );
    await waitFor(() =>
      expect(
        screen.queryByRole("heading", {
          name: "Replacement re-confirmation required",
        }),
      ).toBeNull(),
    );
    const afterReconfirm = base.associations();
    const confirmedReplacement = afterReconfirm.find(
      (item) => item.id === "assoc-new",
    );
    expect(confirmedReplacement?.playbackGate).toBe("confirmed_current");
    expect(confirmedReplacement?.replacesAssociationId).toBe("assoc-old");
    expect(confirmedReplacement?.manualProvenance?.action).toBe(
      "replacement_reconfirm",
    );
    expect(confirmedReplacement?.manualProvenance?.previousFingerprint).toBe(
      TEST_FINGERPRINT_A,
    );
    expect(confirmedReplacement?.manualProvenance?.replacementFingerprint).toBe(
      TEST_FINGERPRINT_B,
    );
    expect(
      afterReconfirm.find((item) => item.id === "assoc-old")?.replacement
        ?.reconfirmedByAssociationId,
    ).toBe("assoc-new");
  });

  it("re-confirms a double-replacement chain against terminal C from confirmed A", async () => {
    const fingerprintC = "c".repeat(64);
    const old = makeAssociation({
      id: "assoc-a",
      projectFileId: projectId,
      exportedAudioId: "audio-a",
      state: "confirmed",
      exportDisplayFilename: "Song.wav",
      fingerprint: TEST_FINGERPRINT_A,
      replacement: makeReplacement({
        replacementExportedAudioId: "audio-c",
        replacementDisplayFilename: "Song.wav",
        previousFingerprint: TEST_FINGERPRINT_A,
        replacementFingerprint: fingerprintC,
        replacementPresence: "present",
        replacementRetired: false,
        reconfirmedByAssociationId: null,
      }),
      playbackGate: "replacement_reconfirmation_required",
    });
    const suggestionC = makeAssociation({
      id: "assoc-c",
      projectFileId: projectId,
      exportedAudioId: "audio-c",
      exportDisplayFilename: "Song.wav",
      fingerprint: fingerprintC,
    });
    const base = createFakeExportAssociationsAdapter({
      projectDisplayFilename: "Song.flp",
      associations: [old, suggestionC],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    renderPanel(adapter);
    expect(
      await screen.findByRole("heading", {
        name: "Replacement re-confirmation required",
      }),
    ).toBeTruthy();
    expect(screen.getByText(TEST_FINGERPRINT_A)).toBeTruthy();
    expect(screen.getByText(fingerprintC)).toBeTruthy();
    expect(
      screen.getByRole<HTMLButtonElement>("button", {
        name: "Re-confirm replacement Song.wav",
      }).disabled,
    ).toBe(false);

    await user.click(
      screen.getByRole("button", { name: "Confirm association Song.wav" }),
    );
    await waitFor(() =>
      expect(adapter.confirmAssociation).toHaveBeenCalledWith(
        "assoc-c",
        fingerprintC,
      ),
    );
    expect(
      await screen.findByText(
        "Confirmed - replacement requires re-confirmation before replay",
      ),
    ).toBeTruthy();
    expect(
      screen.getByRole("heading", {
        name: "Replacement re-confirmation required",
      }),
    ).toBeTruthy();
    expect(
      base.associations().find((item) => item.id === "assoc-c")?.playbackGate,
    ).toBe("replacement_reconfirmation_required");

    await user.click(
      screen.getByRole("button", {
        name: "Re-confirm replacement Song.wav",
      }),
    );
    await waitFor(() =>
      expect(adapter.reconfirmReplacedExport).toHaveBeenCalledWith(
        "assoc-a",
        TEST_FINGERPRINT_A,
        "audio-c",
        fingerprintC,
      ),
    );
    await waitFor(() =>
      expect(
        screen.queryByRole("heading", {
          name: "Replacement re-confirmation required",
        }),
      ).toBeNull(),
    );
    const reconfirmed = base
      .associations()
      .find((item) => item.id === "assoc-c");
    expect(reconfirmed?.playbackGate).toBe("confirmed_current");
    expect(reconfirmed?.replacesAssociationId).toBe("assoc-a");
    expect(reconfirmed?.manualProvenance?.previousFingerprint).toBe(
      TEST_FINGERPRINT_A,
    );
    expect(reconfirmed?.manualProvenance?.replacementFingerprint).toBe(
      fingerprintC,
    );
    expect(
      base.associations().find((item) => item.id === "assoc-a")?.replacement
        ?.reconfirmedByAssociationId,
    ).toBe("assoc-c");
  });

  it("does not show a dead re-confirmation card for a pending intermediate replacement", async () => {
    const fingerprintC = "c".repeat(64);
    const anchor = makeAssociation({
      id: "assoc-a",
      projectFileId: projectId,
      exportedAudioId: "audio-a",
      state: "confirmed",
      exportDisplayFilename: "Song.wav",
      fingerprint: TEST_FINGERPRINT_A,
      createdAtMs: 1_700_000_000_000,
      manualOverrideAtMs: 1_700_000_001_000,
      replacement: makeReplacement({
        replacementExportedAudioId: "audio-c",
        replacementDisplayFilename: "Song.wav",
        previousFingerprint: TEST_FINGERPRINT_A,
        replacementFingerprint: fingerprintC,
        replacementPresence: "present",
        replacementRetired: false,
        reconfirmedByAssociationId: null,
      }),
      playbackGate: "replacement_reconfirmation_required",
    });
    const pendingIntermediate = makeAssociation({
      id: "assoc-b",
      projectFileId: projectId,
      exportedAudioId: "audio-b",
      state: "confirmed",
      exportDisplayFilename: "Song.wav",
      fingerprint: TEST_FINGERPRINT_B,
      createdAtMs: 1_700_000_010_000,
      manualOverrideAtMs: 1_700_000_020_000,
      replacement: makeReplacement({
        replacementExportedAudioId: "audio-c",
        replacementDisplayFilename: "Song.wav",
        previousFingerprint: TEST_FINGERPRINT_B,
        replacementFingerprint: fingerprintC,
        replacementPresence: "present",
        replacementRetired: false,
        reconfirmedByAssociationId: null,
      }),
      playbackGate: "replacement_reconfirmation_required",
    });
    const suggestionC = makeAssociation({
      id: "assoc-c",
      projectFileId: projectId,
      exportedAudioId: "audio-c",
      exportDisplayFilename: "Song.wav",
      fingerprint: fingerprintC,
      createdAtMs: 1_700_000_030_000,
    });
    const base = createFakeExportAssociationsAdapter({
      projectDisplayFilename: "Song.flp",
      associations: [anchor, pendingIntermediate, suggestionC],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    renderPanel(adapter);

    const section = (
      await screen.findByRole("heading", {
        name: "Replacement re-confirmation required",
      })
    ).closest("section") as HTMLElement;
    const reconfirmButtons = within(section).getAllByRole("button", {
      name: "Re-confirm replacement Song.wav",
    });
    expect(reconfirmButtons).toHaveLength(1);
    expect(
      screen.getByRole("heading", {
        name: "Rejected and historical associations (1)",
      }),
    ).toBeTruthy();
    expect(adapter.reconfirmReplacedExport).not.toHaveBeenCalled();

    await user.click(reconfirmButtons[0] as HTMLElement);
    await waitFor(() =>
      expect(adapter.reconfirmReplacedExport).toHaveBeenCalledTimes(1),
    );
    expect(adapter.reconfirmReplacedExport).toHaveBeenCalledWith(
      "assoc-a",
      TEST_FINGERPRINT_A,
      "audio-c",
      fingerprintC,
    );
    expect(adapter.reconfirmReplacedExport).not.toHaveBeenCalledWith(
      "assoc-b",
      expect.anything(),
      expect.anything(),
      expect.anything(),
    );

    await waitFor(() =>
      expect(
        screen.queryByRole("heading", {
          name: "Replacement re-confirmation required",
        }),
      ).toBeNull(),
    );
    expect(
      screen.queryAllByRole("button", {
        name: "Re-confirm replacement Song.wav",
      }),
    ).toHaveLength(0);
    expect(adapter.reconfirmReplacedExport).toHaveBeenCalledTimes(1);
  });

  it("does not offer re-confirmation from a pending intermediate until the anchor loads on page 2", async () => {
    const fingerprintC = "c".repeat(64);
    const anchor = makeAssociation({
      id: "assoc-a",
      projectFileId: projectId,
      exportedAudioId: "audio-a",
      state: "confirmed",
      exportDisplayFilename: "Song.wav",
      fingerprint: TEST_FINGERPRINT_A,
      createdAtMs: 1_700_000_000_000,
      manualOverrideAtMs: 1_700_000_001_000,
      replacement: makeReplacement({
        replacementExportedAudioId: "audio-c",
        replacementDisplayFilename: "Song.wav",
        previousFingerprint: TEST_FINGERPRINT_A,
        replacementFingerprint: fingerprintC,
        replacementPresence: "present",
        replacementRetired: false,
        reconfirmedByAssociationId: null,
      }),
      playbackGate: "replacement_reconfirmation_required",
    });
    const pendingIntermediate = makeAssociation({
      id: "assoc-b",
      projectFileId: projectId,
      exportedAudioId: "audio-b",
      state: "confirmed",
      exportDisplayFilename: "Song.wav",
      fingerprint: TEST_FINGERPRINT_B,
      createdAtMs: 1_700_000_010_000,
      manualOverrideAtMs: 1_700_000_020_000,
      replacement: makeReplacement({
        replacementExportedAudioId: "audio-c",
        replacementDisplayFilename: "Song.wav",
        previousFingerprint: TEST_FINGERPRINT_B,
        replacementFingerprint: fingerprintC,
        replacementPresence: "present",
        replacementRetired: false,
        reconfirmedByAssociationId: null,
      }),
      playbackGate: "replacement_reconfirmation_required",
    });
    const suggestionC = makeAssociation({
      id: "assoc-c",
      projectFileId: projectId,
      exportedAudioId: "audio-c",
      exportDisplayFilename: "Song.wav",
      fingerprint: fingerprintC,
      createdAtMs: 1_700_000_030_000,
    });
    const base = createFakeExportAssociationsAdapter({
      projectDisplayFilename: "Song.flp",
      associations: [anchor, pendingIntermediate, suggestionC],
    });
    const adapter = spyAdapter(base);
    // Storage pages by ID, not lineage: B and C arrive on page 1, the
    // anchor A only via "Load more associations" on page 2.
    const pageOrder = ["assoc-b", "assoc-c", "assoc-a"];
    adapter.listProjectAssociations.mockImplementation(
      (_projectFileId, cursor) => {
        const byId = new Map(
          base.associations().map((item) => [item.id, item]),
        );
        const ordered = pageOrder.flatMap((id) => {
          const item = byId.get(id);
          return item === undefined ? [] : [item];
        });
        const offset = cursor === null ? 0 : Number(cursor.slice(3));
        const items = ordered.slice(offset, offset + 2);
        const nextOffset = offset + items.length;
        const hasMore = nextOffset < ordered.length;
        return Promise.resolve({
          items,
          nextCursor: hasMore ? `v1:${nextOffset}` : null,
          hasMore,
        });
      },
    );
    const user = userEvent.setup();
    renderPanel(adapter);

    // Page 1 only: B is loaded but its lineage (anchor A) is not, so no
    // re-confirmation may be offered from B.
    expect(
      await screen.findByRole("heading", {
        name: "Rejected and historical associations (1)",
      }),
    ).toBeTruthy();
    expect(screen.getByText(/2 associations loaded/)).toBeTruthy();
    expect(
      screen.queryAllByRole("button", {
        name: "Re-confirm replacement Song.wav",
      }),
    ).toHaveLength(0);
    expect(
      screen.queryByRole("heading", {
        name: "Replacement re-confirmation required",
      }),
    ).toBeNull();
    expect(adapter.reconfirmReplacedExport).not.toHaveBeenCalled();

    await user.click(
      screen.getByRole("button", { name: "Load more associations" }),
    );
    const section = (
      await screen.findByRole("heading", {
        name: "Replacement re-confirmation required",
      })
    ).closest("section") as HTMLElement;
    const reconfirmButtons = within(section).getAllByRole("button", {
      name: "Re-confirm replacement Song.wav",
    });
    expect(reconfirmButtons).toHaveLength(1);

    await user.click(reconfirmButtons[0] as HTMLElement);
    await waitFor(() =>
      expect(adapter.reconfirmReplacedExport).toHaveBeenCalledTimes(1),
    );
    expect(adapter.reconfirmReplacedExport).toHaveBeenCalledWith(
      "assoc-a",
      TEST_FINGERPRINT_A,
      "audio-c",
      fingerprintC,
    );
    expect(adapter.reconfirmReplacedExport).not.toHaveBeenCalledWith(
      "assoc-b",
      expect.anything(),
      expect.anything(),
      expect.anything(),
    );
    expect(
      await screen.findByText("Replacement for Song.wav re-confirmed."),
    ).toBeTruthy();
    // The post-action refresh reloads page 1 only, so the partial list
    // again offers no re-confirmation action.
    expect(
      screen.queryAllByRole("button", {
        name: "Re-confirm replacement Song.wav",
      }),
    ).toHaveLength(0);
    expect(adapter.reconfirmReplacedExport).toHaveBeenCalledTimes(1);
  });

  it("covers loading, empty, error, offline and picker states with fixed copy", async () => {
    let resolvePage!: (page: ExportAssociationPage) => void;
    const pending: ExportAssociationsAdapter = {
      ...createFakeExportAssociationsAdapter(),
      listProjectAssociations: vi.fn(
        () =>
          new Promise<ExportAssociationPage>((resolve) => {
            resolvePage = resolve;
          }),
      ),
    };
    const loadingView = renderPanel(pending);
    expect(screen.getByText("Loading export associations...")).toBeTruthy();
    expect(
      loadingView.container.querySelector('[aria-busy="true"]'),
    ).toBeTruthy();
    await waitFor(() => expect(typeof resolvePage).toBe("function"));
    resolvePage(makeAssociationPage([]));
    await screen.findByText("No export associations yet");
    loadingView.unmount();

    const emptyView = renderPanel(createFakeExportAssociationsAdapter());
    await screen.findByText("No export associations yet");
    await expectNoAxeViolations(emptyView.container);
    emptyView.unmount();

    let attempts = 0;
    const errorAdapter: ExportAssociationsAdapter = {
      ...createFakeExportAssociationsAdapter(),
      listProjectAssociations: vi.fn(() => {
        attempts += 1;
        if (attempts === 1) {
          return Promise.reject(
            new Error("raw path C:\\Private\\bounce.wav secret"),
          );
        }
        return Promise.resolve(makeAssociationPage([]));
      }),
    };
    const errorView = renderPanel(errorAdapter);
    expect(
      await screen.findByText(
        "Export associations could not be read. Try again.",
      ),
    ).toBeTruthy();
    expect(errorView.container.textContent).not.toContain("secret");
    expect(errorView.container.textContent).not.toContain("C:\\\\Private");
    await expectNoAxeViolations(errorView.container);
    const user = userEvent.setup();
    await user.click(screen.getByRole("button", { name: "Try again" }));
    await screen.findByText("No export associations yet");
    expect(attempts).toBe(2);
    errorView.unmount();

    const offlineView = renderPanel({
      ...createFakeExportAssociationsAdapter(),
      listProjectAssociations: vi.fn(() =>
        Promise.reject(new ExportAssociationsError("unavailable")),
      ),
    });
    expect(
      await screen.findByText(
        "Export associations are offline or unavailable in this build. Saved decisions were not changed.",
      ),
    ).toBeTruthy();
    expect(
      offlineView.container.querySelector('[data-association-state="offline"]'),
    ).toBeTruthy();
    await expectNoAxeViolations(offlineView.container);
    offlineView.unmount();

    const pickerPending = renderPanel({
      ...createFakeExportAssociationsAdapter(),
      listCandidates: vi.fn(
        () => new Promise<ExportCandidatePage>(() => undefined),
      ),
    });
    await screen.findByText("No export associations yet");
    await user.click(
      screen.getByRole("button", { name: "Associate an export manually" }),
    );
    expect(
      await screen.findByText("Loading export candidates..."),
    ).toBeTruthy();
    pickerPending.unmount();

    const pickerEmpty = renderPanel(
      createFakeExportAssociationsAdapter({ candidates: [] }),
    );
    await screen.findByText("No export associations yet");
    await user.click(
      screen.getByRole("button", { name: "Associate an export manually" }),
    );
    expect(
      await screen.findByText(
        /No export candidates were found in this project folder/,
      ),
    ).toBeTruthy();
    pickerEmpty.unmount();

    const pickerOffline = renderPanel({
      ...createFakeExportAssociationsAdapter(),
      listCandidates: vi.fn(() =>
        Promise.reject(new ExportAssociationsError("unavailable")),
      ),
    });
    await screen.findByText("No export associations yet");
    await user.click(
      screen.getByRole("button", { name: "Associate an export manually" }),
    );
    expect(
      await screen.findByText(
        "Export candidates are offline or unavailable in this build. Saved decisions were not changed.",
      ),
    ).toBeTruthy();
    pickerOffline.unmount();

    let candidateAttempts = 0;
    const pickerError = renderPanel({
      ...createFakeExportAssociationsAdapter({
        candidates: [
          makeCandidate({
            exportedAudioId: "audio-1",
            presence: "missing",
          }),
        ],
      }),
      listCandidates: vi.fn(() => {
        candidateAttempts += 1;
        if (candidateAttempts === 1) {
          return Promise.reject(new ExportAssociationsError("conflict"));
        }
        return Promise.resolve(
          makeCandidatePage([
            makeCandidate({ exportedAudioId: "audio-1", presence: "present" }),
          ]),
        );
      }),
    });
    await screen.findByText("No export associations yet");
    await user.click(
      screen.getByRole("button", { name: "Associate an export manually" }),
    );
    expect(
      await screen.findByText(
        "Export candidates could not be read. Try again.",
      ),
    ).toBeTruthy();
    await user.click(
      screen.getByRole("button", {
        name: "Try again loading export candidates",
      }),
    );
    expect(await screen.findByLabelText("Export candidate")).toBeTruthy();
    pickerError.unmount();
  });

  it("disables non-present candidates and keeps hostile metadata inert as bounded text", async () => {
    const hostile = makeAssociation({
      id: "assoc-hostile",
      projectFileId: projectId,
      exportedAudioId: "audio-1",
      projectDisplayFilename: "<b>Bad</b>.flp",
      exportDisplayFilename: "<img src=x onerror=alert(1)>.wav",
      suggestion: {
        score: 100,
        algorithmVersion: "export-match-v1",
        evidence: makeEvidence({
          candidateLabel: "<script>alert(1)</script>",
          projectLabel: "<b>Bad</b>.flp",
        }),
      },
    });
    const bidi = makeAssociation({
      id: "assoc-bidi",
      projectFileId: projectId,
      exportedAudioId: "audio-2",
      exportDisplayFilename: "Mix\u202e.wav",
      fingerprint: TEST_FINGERPRINT_B,
    });
    const base = createFakeExportAssociationsAdapter({
      associations: [hostile, bidi],
      candidates: [
        makeCandidate({
          exportedAudioId: "audio-missing",
          displayFilename: "Gone.wav",
          presence: "missing",
        }),
      ],
    });
    const user = userEvent.setup();
    const { container } = renderPanel(base);
    await screen.findAllByText("Likely match");
    expect(container.querySelector("img, script, b")).toBeNull();
    expect(container.textContent).toContain("<img src=x onerror=alert(1)>.wav");
    expect(container.textContent).toContain("Mix\\u202e.wav");
    expect(container.querySelector("a,[src]")).toBeNull();
    expect(container.textContent).not.toContain("alert(1)\n");

    await user.click(
      screen.getByRole("button", { name: "Associate an export manually" }),
    );
    const select = await screen.findByLabelText("Export candidate");
    await user.click(select);
    const option = screen.getByRole("option", {
      name: /Gone\.wav/,
    });
    expect(option.getAttribute("aria-disabled")).toBe("true");
    expect(
      screen.getByRole<HTMLButtonElement>("button", {
        name: "Associate selected export",
      }).disabled,
    ).toBe(true);
  });

  it("supports keyboard operation, accessible names and axe checks across populated states", async () => {
    const base = createFakeExportAssociationsAdapter({
      associations: [
        makeAssociation({
          id: "assoc-1",
          projectFileId: projectId,
          exportedAudioId: "audio-1",
        }),
      ],
      candidates: [
        makeCandidate({
          exportedAudioId: "audio-1",
          displayFilename: "Song.wav",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);
    const confirm = await screen.findByRole("button", {
      name: "Confirm association Song.wav",
    });
    expect(
      screen.getByRole("button", { name: "Reject association Song.wav" }),
    ).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "Find likely matches" }),
    ).toBeTruthy();
    await expectNoAxeViolations(container);

    confirm.focus();
    await user.keyboard("{Enter}");
    await waitFor(() =>
      expect(adapter.confirmAssociation).toHaveBeenCalledTimes(1),
    );
    await screen.findByText("Song.wav confirmed.");
    await expectNoAxeViolations(container);

    await user.click(
      screen.getByRole("button", { name: "Associate an export manually" }),
    );
    await screen.findByLabelText("Export candidate");
    await expectNoAxeViolations(container);
  });

  it("mints no playback capability or audio source before explicit Play, then stops cleanly", async () => {
    vi.spyOn(HTMLMediaElement.prototype, "play").mockImplementation(() =>
      Promise.resolve(),
    );
    vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(
      () => undefined,
    );
    const base = createFakeExportAssociationsAdapter({
      // The fake session expiry uses the adapter clock; playback tests use
      // the real wall clock the native session would report.
      nowMs: () => Date.now(),
      associations: [
        makeAssociation({
          id: "assoc-play",
          projectFileId: projectId,
          exportedAudioId: "audio-play",
          state: "confirmed",
          exportDisplayFilename: "Song.wav",
        }),
        makeAssociation({
          id: "assoc-suggested",
          projectFileId: projectId,
          exportedAudioId: "audio-suggested",
          state: "suggested",
          exportDisplayFilename: "Other.wav",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    const play = await screen.findByRole("button", {
      name: "Play export Song.wav",
    });
    // No capability minted and no media element attached before activation.
    expect(adapter.createPlaybackSession).not.toHaveBeenCalled();
    expect(container.querySelector("audio")).toBeNull();
    // The player target is displayed before playing.
    expect(screen.getByText(/Player target:/).textContent).toContain(
      "Song.wav",
    );
    expect(screen.getByText(/Player target:/).textContent).toContain(
      "Song.flp",
    );
    // Suggestions get no Play affordance.
    expect(
      screen.queryByRole("button", { name: "Play export Other.wav" }),
    ).toBeNull();

    await user.click(play);
    const audio = await waitFor(() => {
      const element = container.querySelector("audio");
      expect(element).not.toBeNull();
      return element as HTMLAudioElement;
    });
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
    expect(adapter.createPlaybackSession).toHaveBeenCalledWith(
      "assoc-play",
      expect.stringMatching(/^[0-9a-f]{64}$/),
    );
    expect(audio.preload).toBe("none");
    expect(audio.getAttribute("src")).toMatch(
      /fruitboard-media\.localhost\/play\?token=[0-9a-f]{64}$/,
    );
    // The token appears only in the media element source, never as text.
    expect(container.textContent).not.toMatch(/[0-9a-f]{64}/);
    const pause = await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });
    expect(pause).toBeTruthy();
    await expectNoAxeViolations(container);

    await user.click(
      screen.getByRole("button", { name: "Stop playback of Song.wav" }),
    );
    await waitFor(() => {
      expect(container.querySelector("audio")).toBeNull();
    });
    expect(adapter.stopPlaybackSession).toHaveBeenCalledTimes(1);
    expect(base.stoppedSessions()).toHaveLength(1);
    // Focus returns to the card's Play button after Stop.
    const playAgain = await screen.findByRole("button", {
      name: "Play export Song.wav",
    });
    await waitFor(() => expect(document.activeElement).toBe(playAgain));
  });

  function delayedPlayback() {
    let resolve!: (session: PlaybackSession) => void;
    const promise = new Promise<PlaybackSession>((done) => {
      resolve = done;
    });
    return { promise, resolve };
  }

  function lateSession(): PlaybackSession {
    return {
      sessionId: "session-late",
      mediaSrc:
        ["http", "fruitboard-media.localhost/play?token="].join("://") +
        "a".repeat(64),
      expiresAtMs: Date.now() + 60_000,
      format: "wav",
    };
  }

  it("cancels a pending playback from the keyboard and allows a fresh Play", async () => {
    const mediaPlay = stubMediaPlayback();
    const adapter = spyAdapter(
      createFakeExportAssociationsAdapter({
        nowMs: () => Date.now(),
        associations: [
          confirmedAssociation({
            id: "assoc-play",
            exportedAudioId: "audio-play",
            exportDisplayFilename: "Song.wav",
          }),
        ],
      }),
    );
    const delayed = delayedPlayback();
    adapter.createPlaybackSession.mockReturnValueOnce(delayed.promise);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);
    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    const preparing = screen.getByRole<HTMLButtonElement>("button", {
      name: "Play export Song.wav",
    });
    expect(preparing.disabled).toBe(true);
    const cancel = await screen.findByRole("button", {
      name: "Cancel playback of Song.wav",
    });
    cancel.focus();
    await user.keyboard("{Enter}");
    const play = screen.getByRole<HTMLButtonElement>("button", {
      name: "Play export Song.wav",
    });
    await waitFor(() => expect(document.activeElement).toBe(play));
    expect(play.disabled).toBe(false);
    expect(screen.getByText("Playback cancelled.")).toBeTruthy();
    expect(container.querySelector("audio")).toBeNull();
    expect(mediaPlay).not.toHaveBeenCalled();

    await user.click(play);
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
    await act(async () => {
      delayed.resolve(lateSession());
      await delayed.promise;
    });
    await screen.findByRole("button", { name: "Pause playback of Song.wav" });
    expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-late");
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(2);
    expect(mediaPlay).toHaveBeenCalledTimes(1);
    expect(container.querySelector("audio")?.getAttribute("src")).not.toBe(
      lateSession().mediaSrc,
    );
  });

  it("does not mint a queued playback after it is cancelled", async () => {
    const mediaPlay = stubMediaPlayback();
    const adapter = spyAdapter(
      createFakeExportAssociationsAdapter({
        nowMs: () => Date.now(),
        associations: [
          confirmedAssociation({
            id: "assoc-play",
            exportedAudioId: "audio-play",
            exportDisplayFilename: "Song.wav",
          }),
        ],
      }),
    );
    const delayed = delayedPlayback();
    adapter.createPlaybackSession.mockReturnValueOnce(delayed.promise);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);
    const play = await screen.findByRole<HTMLButtonElement>("button", {
      name: "Play export Song.wav",
    });
    await user.click(play);
    const cancel = () =>
      screen.getByRole("button", { name: "Cancel playback of Song.wav" });
    await user.click(cancel());
    await user.click(play);
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
    await user.click(cancel());
    await act(async () => {
      delayed.resolve(lateSession());
      await delayed.promise;
    });
    await waitFor(() =>
      expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-late"),
    );
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
    expect(container.querySelector("audio")).toBeNull();
    expect(mediaPlay).not.toHaveBeenCalled();
    await user.click(play);
    await screen.findByRole("button", { name: "Pause playback of Song.wav" });
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(2);
    expect(mediaPlay).toHaveBeenCalledTimes(1);
  });

  it.each(["root", "project"] as const)(
    "revokes a pending activation after the %s changes without mounting media",
    async (context) => {
      const mediaPlay = stubMediaPlayback();
      const base = createFakeExportAssociationsAdapter({
        associations: [
          confirmedAssociation({
            id: "assoc-play",
            exportedAudioId: "audio-play",
            exportDisplayFilename: "Song.wav",
          }),
        ],
      });
      const adapter = spyAdapter(base);
      const delayed = delayedPlayback();
      adapter.createPlaybackSession.mockReturnValueOnce(delayed.promise);
      const user = userEvent.setup();
      const { container, rerender } = renderPanel(adapter);

      await user.click(
        await screen.findByRole("button", { name: "Play export Song.wav" }),
      );
      expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
      rerender(
        panel(
          adapter,
          context === "project" ? "project-2" : projectId,
          context === "root" ? "root-2" : rootId,
        ),
      );
      await act(async () => {
        delayed.resolve(lateSession());
        await delayed.promise;
      });

      await waitFor(() =>
        expect(adapter.stopPlaybackSession).toHaveBeenCalledWith(
          "session-late",
        ),
      );
      expect(container.querySelector("audio")).toBeNull();
      expect(mediaPlay).not.toHaveBeenCalled();
    },
  );

  it("waits for the old mint before starting a newer activation with another adapter", async () => {
    const mediaPlay = stubMediaPlayback();
    const association = confirmedAssociation({
      id: "assoc-play",
      exportedAudioId: "audio-play",
      exportDisplayFilename: "Song.wav",
    });
    const oldAdapter = spyAdapter(
      createFakeExportAssociationsAdapter({
        nowMs: () => Date.now(),
        associations: [association],
      }),
    );
    const nextAdapter = spyAdapter(
      createFakeExportAssociationsAdapter({
        nowMs: () => Date.now(),
        associations: [association],
      }),
    );
    const delayed = delayedPlayback();
    oldAdapter.createPlaybackSession.mockReturnValueOnce(delayed.promise);
    const user = userEvent.setup();
    const { container, rerender } = renderPanel(oldAdapter);
    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    rerender(panel(nextAdapter));
    const play = await screen.findByRole<HTMLButtonElement>("button", {
      name: "Play export Song.wav",
    });
    await waitFor(() => expect(play.disabled).toBe(false));
    await user.click(play);
    expect(nextAdapter.createPlaybackSession).not.toHaveBeenCalled();
    expect(container.querySelector("audio")).toBeNull();

    await act(async () => {
      delayed.resolve(lateSession());
      await delayed.promise;
    });
    await waitFor(() =>
      expect(oldAdapter.stopPlaybackSession).toHaveBeenCalledWith(
        "session-late",
      ),
    );
    await screen.findByRole("button", { name: "Pause playback of Song.wav" });
    expect(nextAdapter.stopPlaybackSession).not.toHaveBeenCalled();
    expect(container.querySelector("audio")).not.toBeNull();
    expect(mediaPlay).toHaveBeenCalledTimes(1);
    expect(
      screen.getByRole("button", { name: "Pause playback of Song.wav" }),
    ).toBeTruthy();
  });

  it("ends a pending activation when refresh replaces its target before minting finishes", async () => {
    const mediaPlay = stubMediaPlayback();
    const original = confirmedAssociation({
      id: "assoc-play",
      exportedAudioId: "audio-play",
      exportDisplayFilename: "Song.wav",
    });
    const changed = {
      ...original,
      fingerprint: TEST_FINGERPRINT_B,
      exportDisplayFilename: "Replacement.wav",
      updatedAtMs: original.updatedAtMs + 1,
    };
    const adapter = spyAdapter(
      createFakeExportAssociationsAdapter({ associations: [original] }),
    );
    adapter.listProjectAssociations
      .mockResolvedValueOnce(makeAssociationPage([original]))
      .mockResolvedValue(makeAssociationPage([changed]));
    const delayed = delayedPlayback();
    adapter.createPlaybackSession.mockReturnValueOnce(delayed.promise);
    adapter.createPlaybackSession.mockResolvedValueOnce({
      ...lateSession(),
      sessionId: "session-new",
      mediaSrc:
        ["http", "fruitboard-media.localhost/play?token="].join("://") +
        "b".repeat(64),
    });
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);
    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await user.click(
      screen.getByRole("button", { name: "Find likely matches" }),
    );
    const replacement = await screen.findByRole<HTMLButtonElement>("button", {
      name: "Play export Replacement.wav",
    });
    await waitFor(() => expect(replacement.disabled).toBe(false));
    await user.click(replacement);
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
    expect(container.querySelector("audio")).toBeNull();

    await act(async () => {
      delayed.resolve(lateSession());
      await delayed.promise;
    });
    await waitFor(() =>
      expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-late"),
    );
    await screen.findByRole("button", {
      name: "Pause playback of Replacement.wav",
    });
    expect(container.querySelector("audio")).not.toBeNull();
    expect(mediaPlay).toHaveBeenCalledTimes(1);
    expect(adapter.stopPlaybackSession).not.toHaveBeenCalledWith("session-new");
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(2);
  });

  it("revokes the active session through its original adapter when context changes", async () => {
    const mediaPlay = stubMediaPlayback();
    const association = confirmedAssociation({
      id: "assoc-play",
      exportedAudioId: "audio-play",
      exportDisplayFilename: "Song.wav",
    });
    const oldAdapter = spyAdapter(
      createFakeExportAssociationsAdapter({
        nowMs: () => Date.now(),
        associations: [association],
      }),
    );
    const nextAdapter = spyAdapter(
      createFakeExportAssociationsAdapter({
        nowMs: () => Date.now(),
        associations: [association],
      }),
    );
    const user = userEvent.setup();
    const { container, rerender } = renderPanel(oldAdapter);
    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await screen.findByRole("button", { name: "Pause playback of Song.wav" });
    expect(mediaPlay).toHaveBeenCalledTimes(1);

    rerender(panel(nextAdapter, projectId, "root-2"));
    await screen.findByRole("button", { name: "Play export Song.wav" });
    expect(oldAdapter.stopPlaybackSession).toHaveBeenCalledWith("session-1");
    expect(nextAdapter.stopPlaybackSession).not.toHaveBeenCalled();
    expect(nextAdapter.createPlaybackSession).not.toHaveBeenCalled();
    expect(container.querySelector("audio")).toBeNull();
    expect(mediaPlay).toHaveBeenCalledTimes(1);
  });

  it("serializes native mints across unmount and remount of the same adapter", async () => {
    const mediaPlay = stubMediaPlayback();
    const adapter = spyAdapter(
      createFakeExportAssociationsAdapter({
        nowMs: () => Date.now(),
        associations: [
          confirmedAssociation({
            id: "assoc-play",
            exportedAudioId: "audio-play",
            exportDisplayFilename: "Song.wav",
          }),
        ],
      }),
    );
    const delayed = delayedPlayback();
    adapter.createPlaybackSession.mockReturnValueOnce(delayed.promise);
    const user = userEvent.setup();
    const first = renderPanel(adapter);
    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    first.unmount();

    const second = renderPanel(adapter);
    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
    expect(second.container.querySelector("audio")).toBeNull();

    await act(async () => {
      delayed.resolve(lateSession());
      await delayed.promise;
    });
    await screen.findByRole("button", { name: "Pause playback of Song.wav" });
    expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-late");
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(2);
    expect(mediaPlay).toHaveBeenCalledTimes(1);
    expect(
      second.container.querySelector("audio")?.getAttribute("src"),
    ).not.toBe(lateSession().mediaSrc);
  });

  it("ends a pending activation that resolves after unmount without mounting the player", async () => {
    const base = createFakeExportAssociationsAdapter({
      associations: [
        makeAssociation({
          id: "assoc-play",
          projectFileId: projectId,
          exportedAudioId: "audio-play",
          state: "confirmed",
          exportDisplayFilename: "Song.wav",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    let resolveCreate!: (session: {
      readonly sessionId: string;
      readonly mediaSrc: string;
      readonly expiresAtMs: number;
      readonly format: "wav";
    }) => void;
    adapter.createPlaybackSession.mockImplementation(
      () =>
        new Promise((resolve) => {
          resolveCreate = resolve;
        }),
    );
    const user = userEvent.setup();
    const { container, unmount } = renderPanel(adapter);

    const play = await screen.findByRole("button", {
      name: "Play export Song.wav",
    });
    await user.click(play);
    // Activation is still pending: no player mounted yet.
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
    expect(container.querySelector("audio")).toBeNull();

    unmount();
    const prefix = ["http", "fruitboard-media.localhost/play?token="].join(
      "://",
    );
    act(() => {
      resolveCreate({
        sessionId: "session-late",
        mediaSrc: `${prefix}${"a".repeat(64)}`,
        expiresAtMs: 1_700_001_000_000,
        format: "wav",
      });
    });

    // The late-returned session is ended by ID; nothing mounts afterwards.
    await waitFor(() =>
      expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-late"),
    );
    expect(container.querySelector("audio")).toBeNull();
  });

  function stubMediaPlayback() {
    const mediaPlay = vi
      .spyOn(HTMLMediaElement.prototype, "play")
      .mockImplementation(() => Promise.resolve());
    vi.spyOn(HTMLMediaElement.prototype, "pause").mockImplementation(
      () => undefined,
    );
    return mediaPlay;
  }

  function confirmedAssociation(overrides: {
    readonly id: string;
    readonly exportedAudioId: string;
    readonly exportDisplayFilename: string;
    readonly fingerprint?: string;
  }) {
    return makeAssociation({
      id: overrides.id,
      projectFileId: projectId,
      exportedAudioId: overrides.exportedAudioId,
      state: "confirmed",
      exportDisplayFilename: overrides.exportDisplayFilename,
      ...(overrides.fingerprint === undefined
        ? {}
        : { fingerprint: overrides.fingerprint }),
    });
  }

  it("stops and revokes playback when a refresh changes the playing fingerprint", async () => {
    stubMediaPlayback();
    const original = confirmedAssociation({
      id: "assoc-play",
      exportedAudioId: "audio-play",
      exportDisplayFilename: "Song.wav",
    });
    const changed = {
      ...original,
      fingerprint: TEST_FINGERPRINT_B,
      updatedAtMs: 1_700_000_002_000,
    };
    const base = createFakeExportAssociationsAdapter({
      nowMs: () => Date.now(),
      associations: [original],
    });
    const adapter = spyAdapter(base);
    let listCalls = 0;
    adapter.listProjectAssociations.mockImplementation((id, cursor) => {
      listCalls += 1;
      return Promise.resolve(
        makeAssociationPage(listCalls === 1 ? [original] : [changed]),
      ).then((page) => {
        void id;
        void cursor;
        return page;
      });
    });
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);

    const recomputeButton = screen.getByRole("button", {
      name: "Find likely matches",
    });
    await user.click(recomputeButton);

    await waitFor(() => {
      expect(container.querySelector("audio")).toBeNull();
    });
    expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-1");
    expect(
      screen.getByText(/This export changed or became unavailable/),
    ).toBeTruthy();
    // No automatic remint or replay, and focus was not yanked from the
    // recompute control that triggered the refresh.
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
    expect(document.activeElement).toBe(recomputeButton);
  });

  it("stops playback before removing the playing association", async () => {
    stubMediaPlayback();
    const base = createFakeExportAssociationsAdapter({
      nowMs: () => Date.now(),
      associations: [
        confirmedAssociation({
          id: "assoc-play",
          exportedAudioId: "audio-play",
          exportDisplayFilename: "Song.wav",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });

    await user.click(
      screen.getByRole("button", { name: "Remove association Song.wav" }),
    );
    await screen.findByText(
      "Association for Song.wav removed. The audio file was not changed.",
    );
    await waitFor(() => {
      expect(container.querySelector("audio")).toBeNull();
    });
    expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-1");
    expect(
      screen.queryByRole("button", { name: "Play export Song.wav" }),
    ).toBeNull();
  });

  it("revokes a late session when its association is being removed", async () => {
    const mediaPlay = stubMediaPlayback();
    const base = createFakeExportAssociationsAdapter({
      nowMs: () => Date.now(),
      associations: [
        confirmedAssociation({
          id: "assoc-play",
          exportedAudioId: "audio-play",
          exportDisplayFilename: "Song.wav",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const delayed = delayedPlayback();
    adapter.createPlaybackSession.mockReturnValueOnce(delayed.promise);
    let finishRemoval!: () => void;
    const removal = new Promise<void>((resolve) => {
      finishRemoval = resolve;
    });
    adapter.removeAssociation.mockImplementationOnce(
      async (id, fingerprint) => {
        await removal;
        return base.removeAssociation(id, fingerprint);
      },
    );
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await user.click(
      screen.getByRole("button", { name: "Remove association Song.wav" }),
    );
    expect(adapter.removeAssociation).toHaveBeenCalledWith(
      "assoc-play",
      TEST_FINGERPRINT_A,
    );
    const heading = document.getElementById(headingId)!;
    heading.focus();
    await act(async () => {
      delayed.resolve(lateSession());
      await delayed.promise;
    });
    await waitFor(() =>
      expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-late"),
    );
    expect(container.querySelector("audio")).toBeNull();
    expect(mediaPlay).not.toHaveBeenCalled();
    expect(document.activeElement).toBe(heading);

    await act(async () => {
      finishRemoval();
      await removal;
    });
    await screen.findByText(
      "Association for Song.wav removed. The audio file was not changed.",
    );
    expect(
      screen.queryByRole("button", { name: "Play export Song.wav" }),
    ).toBeNull();
  });

  it("ignores a late mint failure during removal and allows retry after removal fails", async () => {
    const mediaPlay = stubMediaPlayback();
    const base = createFakeExportAssociationsAdapter({
      nowMs: () => Date.now(),
      associations: [
        confirmedAssociation({
          id: "assoc-play",
          exportedAudioId: "audio-play",
          exportDisplayFilename: "Song.wav",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    let rejectMint!: (error: Error) => void;
    const pendingMint = new Promise<PlaybackSession>((_, reject) => {
      rejectMint = reject;
    });
    adapter.createPlaybackSession.mockReturnValueOnce(pendingMint);
    let rejectRemoval!: (error: Error) => void;
    const pendingRemoval = new Promise<string>((_, reject) => {
      rejectRemoval = reject;
    });
    adapter.removeAssociation.mockReturnValueOnce(pendingRemoval);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await user.click(
      screen.getByRole("button", { name: "Remove association Song.wav" }),
    );
    await act(async () => {
      rejectMint(new ExportAssociationsError("access_denied"));
      await pendingMint.catch(() => undefined);
    });
    expect(container.querySelector("audio")).toBeNull();
    expect(mediaPlay).not.toHaveBeenCalled();
    expect(screen.queryByText(/Playback is unavailable/)).toBeNull();

    await act(async () => {
      rejectRemoval(new Error("offline"));
      await pendingRemoval.catch(() => undefined);
    });
    await screen.findByText("The association could not be removed. Try again.");
    await user.click(
      screen.getByRole("button", { name: "Play export Song.wav" }),
    );
    await screen.findByRole("button", { name: "Pause playback of Song.wav" });
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(2);
    expect(mediaPlay).toHaveBeenCalledTimes(1);
    await user.click(
      screen.getByRole("button", { name: "Remove association Song.wav" }),
    );
    await screen.findByText(
      "Association for Song.wav removed. The audio file was not changed.",
    );
    expect(adapter.removeAssociation).toHaveBeenCalledTimes(2);
    expect(container.querySelector("audio")).toBeNull();
  });

  it("revokes the session on pagehide and clears the player", async () => {
    stubMediaPlayback();
    const base = createFakeExportAssociationsAdapter({
      nowMs: () => Date.now(),
      associations: [
        confirmedAssociation({
          id: "assoc-play",
          exportedAudioId: "audio-play",
          exportDisplayFilename: "Song.wav",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });

    act(() => {
      window.dispatchEvent(new Event("pagehide"));
    });
    await waitFor(() => {
      expect(container.querySelector("audio")).toBeNull();
    });
    expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-1");
    expect(base.stoppedSessions()).toContain("session-1");
  });

  it("shows fixed unavailable copy and does not retry when minting fails", async () => {
    stubMediaPlayback();
    const base = createFakeExportAssociationsAdapter({
      nowMs: () => Date.now(),
      associations: [
        confirmedAssociation({
          id: "assoc-play",
          exportedAudioId: "audio-play",
          exportDisplayFilename: "Song.wav",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    adapter.createPlaybackSession.mockRejectedValueOnce(
      new ExportAssociationsError("unavailable"),
    );
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    const playButton = await screen.findByRole("button", {
      name: "Play export Song.wav",
    });
    const mountedAlerts = new Set(screen.getAllByRole("alert"));
    await user.click(playButton);
    expect(
      await screen.findByText(/Playback is unavailable right now/),
    ).toBeTruthy();
    const noticeAlert = screen.getByText(/Playback is unavailable right now/);
    expect(noticeAlert.getAttribute("role")).toBe("alert");
    expect(mountedAlerts.has(noticeAlert)).toBe(true);
    // Single announcement: the visible alert speaks the outcome; the
    // visually hidden polite region must not repeat it with the label.
    expect(screen.queryByText(/Song\.wav playback is unavailable/)).toBeNull();
    expect(container.querySelector("audio")).toBeNull();
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
    const playAgain = await screen.findByRole("button", {
      name: "Play export Song.wav",
    });
    expect(playAgain).toHaveProperty("disabled", false);
    await waitFor(() => expect(document.activeElement).toBe(playAgain));
  });

  it("ends cleanly on media ended and restores focus to Play", async () => {
    stubMediaPlayback();
    const base = createFakeExportAssociationsAdapter({
      nowMs: () => Date.now(),
      associations: [
        confirmedAssociation({
          id: "assoc-play",
          exportedAudioId: "audio-play",
          exportDisplayFilename: "Song.wav",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    const playButton = await screen.findByRole("button", {
      name: "Play export Song.wav",
    });
    const mountedStatuses = new Set(screen.getAllByRole("status"));
    await user.click(playButton);
    const audio = await waitFor(() => {
      const element = container.querySelector("audio");
      expect(element).not.toBeNull();
      return element as HTMLAudioElement;
    });
    const pause = await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });
    pause.focus();

    fireEvent.ended(audio);
    const finishedNotice = await screen.findByText("Playback finished.");
    expect(finishedNotice).toBeTruthy();
    expect(mountedStatuses.has(finishedNotice)).toBe(true);
    // Single announcement: the notice status speaks the outcome; the
    // visually hidden polite region must not repeat it with the label.
    expect(screen.queryByText(/Song\.wav playback finished/)).toBeNull();
    await waitFor(() => {
      expect(container.querySelector("audio")).toBeNull();
    });
    expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-1");
    const playAgain = await screen.findByRole("button", {
      name: "Play export Song.wav",
    });
    await waitFor(() => expect(document.activeElement).toBe(playAgain));
  });

  it("shows fixed error copy on a media error and keeps the panel usable", async () => {
    stubMediaPlayback();
    const base = createFakeExportAssociationsAdapter({
      nowMs: () => Date.now(),
      associations: [
        confirmedAssociation({
          id: "assoc-play",
          exportedAudioId: "audio-play",
          exportDisplayFilename: "Song.wav",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    const audio = await waitFor(() => {
      const element = container.querySelector("audio");
      expect(element).not.toBeNull();
      return element as HTMLAudioElement;
    });
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });

    fireEvent.error(audio);
    expect(
      await screen.findByText(/Playback could not start or continue/),
    ).toBeTruthy();
    // Single announcement: the visible alert speaks the outcome; the
    // visually hidden polite region must not repeat it with the label.
    expect(
      screen.queryByText(/Song\.wav playback could not start or continue/),
    ).toBeNull();
    await waitFor(() => {
      expect(container.querySelector("audio")).toBeNull();
    });
    expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-1");
    expect(
      screen.getByRole("button", { name: "Remove association Song.wav" }),
    ).toBeTruthy();
  });

  it("explicitly revokes the previous session when another export is played", async () => {
    stubMediaPlayback();
    const base = createFakeExportAssociationsAdapter({
      nowMs: () => Date.now(),
      associations: [
        confirmedAssociation({
          id: "assoc-song",
          exportedAudioId: "audio-song",
          exportDisplayFilename: "Song.wav",
        }),
        confirmedAssociation({
          id: "assoc-mix",
          exportedAudioId: "audio-mix",
          exportDisplayFilename: "Mix.flac",
          fingerprint: TEST_FINGERPRINT_B,
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });

    await user.click(
      screen.getByRole("button", { name: "Play export Mix.flac" }),
    );
    await screen.findByRole("button", {
      name: "Pause playback of Mix.flac",
    });
    expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-1");
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(2);
    expect(
      screen.getByRole("button", { name: "Play export Song.wav" }),
    ).toBeTruthy();
    const audio = container.querySelector("audio") as HTMLAudioElement;
    expect(audio.getAttribute("src")).toMatch(/token=0+2$/);
  });

  it("does not let an older Play click replace a newer one while the previous teardown is pending", async () => {
    stubMediaPlayback();
    const fingerprintC = "c".repeat(64);
    const base = createFakeExportAssociationsAdapter({
      nowMs: () => Date.now(),
      associations: [
        confirmedAssociation({
          id: "assoc-song",
          exportedAudioId: "audio-song",
          exportDisplayFilename: "Song.wav",
        }),
        confirmedAssociation({
          id: "assoc-mix",
          exportedAudioId: "audio-mix",
          exportDisplayFilename: "Mix.flac",
          fingerprint: TEST_FINGERPRINT_B,
        }),
        confirmedAssociation({
          id: "assoc-beat",
          exportedAudioId: "audio-beat",
          exportDisplayFilename: "Beat.mp3",
          fingerprint: fingerprintC,
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);

    // Dots 7758244589 race: B is clicked while A plays, but A's teardown
    // stays pending. A click on C in that interval is the newer click and
    // must win by click order, not by which async response resolves last.
    let resolveTeardown!: () => void;
    adapter.stopPlaybackSession.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveTeardown = () =>
            resolve({ sessionId: "session-1", revoked: true });
        }),
    );

    await user.click(
      screen.getByRole("button", { name: "Play export Mix.flac" }),
    );
    // B has claimed the previous session but cannot mint until teardown
    // resolves; nothing is playing in that interval.
    expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-1");
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
    expect(container.querySelector("audio")).toBeNull();

    await user.click(
      screen.getByRole("button", { name: "Play export Beat.mp3" }),
    );
    await screen.findByRole("button", {
      name: "Pause playback of Beat.mp3",
    });
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(2);
    expect(adapter.createPlaybackSession).toHaveBeenLastCalledWith(
      "assoc-beat",
      fingerprintC,
    );

    // Now the older B activation resumes. It must be fenced out by the
    // sequence reserved at its click time: no mint for B, no replacement
    // of C, and no clearing of C's working/player state.
    await act(async () => {
      resolveTeardown();
      await new Promise((resolve) => {
        setTimeout(resolve, 0);
      });
    });

    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(2);
    expect(adapter.createPlaybackSession).not.toHaveBeenCalledWith(
      "assoc-mix",
      expect.anything(),
    );
    expect(
      screen.getByRole("button", { name: "Pause playback of Beat.mp3" }),
    ).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "Play export Mix.flac" }),
    ).toBeTruthy();
    const audio = container.querySelector("audio") as HTMLAudioElement;
    expect(audio.getAttribute("src")).toMatch(/token=0+2$/);
    expect(document.getElementById("export-player-toggle-assoc-beat")).toBe(
      document.activeElement,
    );
  });

  it("does not restore playback after unmount and remount", async () => {
    stubMediaPlayback();
    const base = createFakeExportAssociationsAdapter({
      nowMs: () => Date.now(),
      associations: [
        confirmedAssociation({
          id: "assoc-play",
          exportedAudioId: "audio-play",
          exportDisplayFilename: "Song.wav",
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const first = renderPanel(adapter);
    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });
    first.unmount();
    expect(adapter.stopPlaybackSession).toHaveBeenCalledWith("session-1");

    const second = renderPanel(adapter);
    await screen.findByRole("button", { name: "Play export Song.wav" });
    expect(second.container.querySelector("audio")).toBeNull();
    // Still exactly one mint: remount alone never resumes playback.
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
  });

  it("confirmed missing export shows presence since, keeps its decision, and recovers via Check again", async () => {
    const base = createFakeExportAssociationsAdapter({
      associations: [
        makeAssociation({
          id: "assoc-1",
          projectFileId: projectId,
          exportedAudioId: "audio-1",
          state: "confirmed",
          presence: "missing",
          presenceSinceAtMs: 1_700_000_100_000,
        }),
      ],
      presenceAfterEnumerate: { "audio-1": "present" },
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    const check = await screen.findByRole("button", {
      name: "Check again for Song.wav in this folder",
    });
    expect(screen.getByText(/Missing since .*UTC/)).toBeTruthy();
    expect(
      screen.getByText(/This export is missing\. Your confirmed association/),
    ).toBeTruthy();
    expect(
      screen.queryByRole("button", { name: "Play export Song.wav" }),
    ).toBeNull();
    expect(adapter.enumerateExports).not.toHaveBeenCalled();
    expect(base.enumerateCalls()).toBe(0);

    await user.click(check);
    expect(
      await screen.findByText(
        "Song.wav is present again. Your association is unchanged.",
      ),
    ).toBeTruthy();
    expect(adapter.enumerateExports).toHaveBeenCalledTimes(1);
    expect(adapter.enumerateExports).toHaveBeenCalledWith(rootId);
    expect(base.enumerateCalls()).toBe(1);
    expect(base.associations()[0]?.state).toBe("confirmed");
    expect(base.associations()[0]?.presence).toBe("present");

    expect(
      screen.queryByRole("button", {
        name: "Check again for Song.wav in this folder",
      }),
    ).toBeNull();
    expect(screen.getByText("Present")).toBeTruthy();
    expect(
      screen.getByRole("button", { name: "Play export Song.wav" }),
    ).toBeTruthy();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", {
          name: "Remove association Song.wav",
        }),
      ),
    );
    await expectNoAxeViolations(container);
  });

  it("still-offline confirmed export announces fixed copy and restores focus to Check again", async () => {
    const base = createFakeExportAssociationsAdapter({
      associations: [
        makeAssociation({
          id: "assoc-1",
          projectFileId: projectId,
          exportedAudioId: "audio-1",
          state: "confirmed",
          presence: "offline",
          presenceSinceAtMs: 1_700_000_200_000,
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    const check = await screen.findByRole("button", {
      name: "Check again for Song.wav in this folder",
    });
    expect(screen.getByText(/Offline since .*UTC/)).toBeTruthy();
    expect(
      screen.getByText(
        /This export is offline or unavailable right now\. Your confirmed association and decision are kept\./,
      ),
    ).toBeTruthy();

    await user.click(check);
    expect(
      await screen.findByText(
        "Song.wav is still offline. Your association and decision are kept.",
      ),
    ).toBeTruthy();
    expect(base.associations()[0]?.state).toBe("confirmed");
    expect(base.associations()[0]?.presence).toBe("offline");
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", {
          name: "Check again for Song.wav in this folder",
        }),
      ),
    );
    await expectNoAxeViolations(container);
  });

  it("access-denied confirmed export shows distinct copy and still-inaccessible announcement", async () => {
    const base = createFakeExportAssociationsAdapter({
      associations: [
        makeAssociation({
          id: "assoc-1",
          projectFileId: projectId,
          exportedAudioId: "audio-1",
          state: "confirmed",
          presence: "permission_denied",
          presenceSinceAtMs: 1_700_000_300_000,
        }),
      ],
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    renderPanel(adapter);

    const check = await screen.findByRole("button", {
      name: "Check again for Song.wav in this folder",
    });
    expect(screen.getByText(/Access denied since .*UTC/)).toBeTruthy();
    expect(
      screen.getByText(
        /Access to this export was denied at the last check\. Your confirmed association and decision are kept\. Check the folder access in Preferences, then use Check again\./,
      ),
    ).toBeTruthy();

    await user.click(check);
    expect(
      await screen.findByText(
        "Song.wav is still inaccessible. Your association and decision are kept.",
      ),
    ).toBeTruthy();
    expect(base.associations()[0]?.presence).toBe("permission_denied");
    expect(adapter.createPlaybackSession).not.toHaveBeenCalled();
  });

  it("unavailable replacement offers Check again and re-enables explicit re-confirmation after recovery", async () => {
    const base = createFakeExportAssociationsAdapter({
      associations: [
        makeAssociation({
          id: "assoc-1",
          projectFileId: projectId,
          exportedAudioId: "audio-old",
          state: "confirmed",
          replacement: makeReplacement({
            replacementExportedAudioId: "audio-new",
            replacementPresence: "missing",
          }),
        }),
      ],
      presenceAfterEnumerate: { "audio-new": "present" },
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    const reconfirm = await screen.findByRole<HTMLButtonElement>("button", {
      name: "Re-confirm replacement Song.wav",
    });
    expect(reconfirm.disabled).toBe(true);
    expect(
      screen.getByText(
        /The replacement file is unavailable, so it cannot be re-confirmed/,
      ),
    ).toBeTruthy();
    const check = screen.getByRole("button", {
      name: "Check again for Song.wav in this folder",
    });
    expect(adapter.enumerateExports).not.toHaveBeenCalled();

    await user.click(check);
    expect(
      await screen.findByText(
        "Song.wav replacement is present again. Use Re-confirm replacement when you are ready.",
      ),
    ).toBeTruthy();
    const reconfirmAfterRecovery = screen.getByRole<HTMLButtonElement>(
      "button",
      {
        name: "Re-confirm replacement Song.wav",
      },
    );
    expect(reconfirmAfterRecovery.disabled).toBe(false);
    expect(
      screen.queryByRole("button", {
        name: "Check again for Song.wav in this folder",
      }),
    ).toBeNull();
    // Recovery alone never re-confirms or plays the replacement.
    expect(adapter.reconfirmReplacedExport).not.toHaveBeenCalled();
    expect(adapter.createPlaybackSession).not.toHaveBeenCalled();
    await waitFor(() =>
      expect(document.activeElement).toBe(
        screen.getByRole("button", {
          name: "Re-confirm replacement Song.wav",
        }),
      ),
    );
    await expectNoAxeViolations(container);
  });

  it("offline suggestion shows distinct copy, recovers via Check again, and is never auto-confirmed", async () => {
    const base = createFakeExportAssociationsAdapter({
      associations: [
        makeAssociation({
          id: "assoc-1",
          projectFileId: projectId,
          exportedAudioId: "audio-1",
          presence: "offline",
          presenceSinceAtMs: 1_700_000_400_000,
        }),
      ],
      presenceAfterEnumerate: { "audio-1": "present" },
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    const confirm = await screen.findByRole<HTMLButtonElement>("button", {
      name: "Confirm association Song.wav",
    });
    expect(confirm.disabled).toBe(true);
    expect(
      screen.getByText(
        /This suggested file is offline right now\. It stays in history/,
      ),
    ).toBeTruthy();

    await user.click(
      screen.getByRole("button", {
        name: "Check again for Song.wav in this folder",
      }),
    );
    expect(
      await screen.findByText(
        "Song.wav is present again. Your association is unchanged.",
      ),
    ).toBeTruthy();
    expect(confirm.disabled).toBe(false);
    expect(base.associations()[0]?.state).toBe("suggested");
    expect(adapter.confirmAssociation).not.toHaveBeenCalled();
    await expectNoAxeViolations(container);
  });

  it("failed Check again keeps decisions and shows fixed action copy", async () => {
    const base = createFakeExportAssociationsAdapter({
      associations: [
        makeAssociation({
          id: "assoc-1",
          projectFileId: projectId,
          exportedAudioId: "audio-1",
          state: "confirmed",
          presence: "missing",
          presenceSinceAtMs: 1_700_000_100_000,
        }),
      ],
    });
    const adapter: ExportAssociationsAdapter = {
      ...spyAdapter(base),
      enumerateExports: () =>
        Promise.reject(new ExportAssociationsError("conflict")),
    };
    const user = userEvent.setup();
    renderPanel(adapter);

    const check = await screen.findByRole("button", {
      name: "Check again for Song.wav in this folder",
    });
    await user.click(check);
    expect(
      await screen.findByText(
        /The association or file changed\. Refresh the section/,
      ),
    ).toBeTruthy();
    expect(base.associations()[0]?.state).toBe("confirmed");
    expect(base.associations()[0]?.presence).toBe("missing");
    await waitFor(() => expect(document.activeElement).toBe(check));
  });

  it("regression: page-2 missing export recovered by Check again announces recovery and keeps its card", async () => {
    // Dots audit 7758400274: the post-check refresh used to re-read only
    // page one, so a card loaded via Load more vanished and the panel
    // announced the stale pre-check presence ("still missing") even
    // though enumeration had restored the file to present.
    const fillers = Array.from({ length: 50 }, (_, index) =>
      makeAssociation({
        id: `assoc-fill-${index + 1}`,
        projectFileId: projectId,
        exportedAudioId: `audio-fill-${index + 1}`,
        exportDisplayFilename: `Filler ${index + 1}.wav`,
        state: "confirmed",
      }),
    );
    const base = createFakeExportAssociationsAdapter({
      associations: [
        ...fillers,
        makeAssociation({
          id: "assoc-late",
          projectFileId: projectId,
          exportedAudioId: "audio-late",
          exportDisplayFilename: "Late.wav",
          state: "confirmed",
          presence: "missing",
          presenceSinceAtMs: 1_700_000_100_000,
        }),
      ],
      presenceAfterEnumerate: { "audio-late": "present" },
    });
    const adapter = spyAdapter(base);
    const user = userEvent.setup();
    const { container } = renderPanel(adapter);

    await user.click(
      await screen.findByRole("button", { name: "Load more associations" }),
    );
    const check = await screen.findByRole("button", {
      name: "Check again for Late.wav in this folder",
    });
    expect(screen.getByText(/Missing since .*UTC/)).toBeTruthy();
    expect(adapter.enumerateExports).not.toHaveBeenCalled();

    await user.click(check);
    expect(
      await screen.findByText(
        "Late.wav is present again. Your association is unchanged.",
      ),
    ).toBeTruthy();
    expect(base.enumerateCalls()).toBe(1);
    expect(base.associations()[50]?.presence).toBe("present");
    // The card the user just checked is still in the list. Match the card
    // name specifically: the #507 player also renders its target label.
    expect(
      screen.getByText("Late.wav", {
        selector: ".export-associations__name",
      }),
    ).toBeTruthy();
    expect(
      screen.queryByRole("button", {
        name: "Check again for Late.wav in this folder",
      }),
    ).toBeNull();
    await expectNoAxeViolations(container);
  });
});

describe("audio playback permission guidance", () => {
  const hint =
    "Check Allow audio playback in Preferences for the folder containing the exported audio.";
  const promptName = "Enable audio playback";
  const health: AppHealth = {
    status: "ok",
    runtime: "desktop",
    version: "test",
    mediaPlaybackAvailable: true,
  };

  function root(overrides: Partial<ScanRoot> = {}): ScanRoot {
    return {
      id: rootId,
      displayName: "Synthetic folder",
      canonicalPath: "SYNTHETIC_PRIVATE_LOCATION",
      mode: "localNtfs",
      enabled: true,
      availability: "available",
      lastErrorCode: null,
      mediaReadGranted: false,
      mediaReadGrantedAtMs: null,
      ...overrides,
    };
  }

  function access(
    roots: readonly ScanRoot[] = [root()],
    appHealth: AppHealth = health,
  ) {
    return {
      getAppHealth: vi.fn(() => Promise.resolve(appHealth)),
      listScanRoots: vi.fn(() => Promise.resolve(roots)),
      grantScanRootMediaRead: vi.fn(),
      revokeScanRootMediaRead: vi.fn(),
    };
  }

  function deniedAdapter() {
    const adapter = spyAdapter(
      createFakeExportAssociationsAdapter({
        associations: [
          makeAssociation({
            id: "assoc-play",
            projectFileId: projectId,
            exportedAudioId: "audio-play",
            state: "confirmed",
          }),
        ],
      }),
    );
    adapter.createPlaybackSession.mockRejectedValue(
      new ExportAssociationsError("access_denied"),
    );
    return adapter;
  }

  it("offers guidance only after Play, restores focus on dismissal, and never grants or retries", async () => {
    const adapter = deniedAdapter();
    const playbackAccess = access();
    const open = vi.fn();
    const user = userEvent.setup();
    const { container } = render(
      panel(adapter, projectId, rootId, playbackAccess, open),
    );
    const play = await screen.findByRole("button", {
      name: "Play export Song.wav",
    });
    play.focus();
    expect(screen.queryByRole("region", { name: promptName })).toBeNull();
    expect(adapter.createPlaybackSession).not.toHaveBeenCalled();
    expect(open).not.toHaveBeenCalled();

    await user.click(play);
    const prompt = await screen.findByRole("region", { name: promptName });
    const heading = within(prompt).getByRole("heading", { name: promptName });
    await waitFor(() => expect(document.activeElement).toBe(heading));
    expect(prompt.textContent).toContain(
      "Export associations and history are kept.",
    );
    expect(container.textContent).not.toContain("SYNTHETIC_PRIVATE_LOCATION");
    expect(container.querySelector("audio")).toBeNull();
    expect(open).not.toHaveBeenCalled();

    await user.click(within(prompt).getByRole("button", { name: "Not now" }));
    await waitFor(() => expect(document.activeElement).toBe(play));
    expect(screen.queryByRole("region", { name: promptName })).toBeNull();
    expect(await screen.findByText(hint)).toBeTruthy();
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);

    await user.click(play);
    await waitFor(() =>
      expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(2),
    );
    expect(await screen.findByText(hint)).toBeTruthy();
    expect(screen.queryByRole("region", { name: promptName })).toBeNull();
    expect(playbackAccess.grantScanRootMediaRead).not.toHaveBeenCalled();
    expect(playbackAccess.revokeScanRootMediaRead).not.toHaveBeenCalled();
    expect(open).not.toHaveBeenCalled();
  });

  it("opens Preferences only on request and remembers each root across remounts", async () => {
    const adapter = deniedAdapter();
    const playbackAccess = access([root(), root({ id: "root-2" })]);
    const open = vi.fn();
    const user = userEvent.setup();
    const first = render(
      panel(adapter, projectId, rootId, playbackAccess, open),
    );
    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    const prompt = await screen.findByRole("region", { name: promptName });
    await user.click(
      within(prompt).getByRole("button", { name: "Open preferences" }),
    );
    expect(open).toHaveBeenCalledTimes(1);
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(1);
    expect(screen.queryByRole("region", { name: promptName })).toBeNull();
    first.unmount();

    const second = render(
      panel(adapter, projectId, rootId, playbackAccess, open),
    );
    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    expect(await screen.findByText(hint)).toBeTruthy();
    expect(screen.queryByRole("region", { name: promptName })).toBeNull();
    second.rerender(panel(adapter, projectId, "root-2", playbackAccess, open));
    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    expect(
      await screen.findByRole("region", { name: promptName }),
    ).toBeTruthy();
    expect(open).toHaveBeenCalledTimes(1);
    expect(playbackAccess.grantScanRootMediaRead).not.toHaveBeenCalled();
  });

  it("protects an open manual association draft from navigation", async () => {
    const adapter = deniedAdapter();
    const open = vi.fn();
    const user = userEvent.setup();
    render(panel(adapter, projectId, rootId, access(), open));
    await user.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    const prompt = await screen.findByRole("region", { name: promptName });
    await user.click(
      screen.getByRole("button", { name: "Associate an export manually" }),
    );
    const openButton = within(prompt).getByRole<HTMLButtonElement>("button", {
      name: "Open preferences",
    });
    expect(openButton.disabled).toBe(true);
    expect(
      within(prompt).getByText(
        "Finish or close the manual association before opening Preferences.",
      ),
    ).toBeTruthy();
    await user.click(openButton);
    expect(open).not.toHaveBeenCalled();
    await user.click(
      screen.getByRole("button", { name: "Close manual association" }),
    );
    expect(openButton.disabled).toBe(false);
    await user.click(openButton);
    expect(open).toHaveBeenCalledTimes(1);
  });

  const ineligible: readonly {
    name: string;
    roots?: readonly ScanRoot[];
    appHealth?: AppHealth;
    fail?: "health" | "roots";
  }[] = [
    {
      name: "playback disabled",
      appHealth: { ...health, mediaPlaybackAvailable: false },
    },
    {
      name: "unknown playback support",
      appHealth: { ...health, mediaPlaybackAvailable: null },
    },
    { name: "web runtime", appHealth: { ...health, runtime: "web" } },
    { name: "no matching root", roots: [root({ id: "root-2" })] },
    { name: "ambiguous root", roots: [root(), root()] },
    { name: "disabled root", roots: [root({ enabled: false })] },
    {
      name: "unavailable root",
      roots: [root({ availability: "unavailable" })],
    },
    {
      name: "unknown root availability",
      roots: [root({ availability: "unknown" })],
    },
    { name: "virtual root", roots: [root({ mode: "driveVirtual" })] },
    { name: "already granted", roots: [root({ mediaReadGranted: true })] },
    {
      name: "inconsistent grant state",
      roots: [root({ mediaReadGrantedAtMs: 1 })],
    },
    { name: "health failure", fail: "health" },
    { name: "root lookup failure", fail: "roots" },
  ];

  it.each(ineligible)("does not prompt for $name", async (scenario) => {
    const playbackAccess = access(scenario.roots, scenario.appHealth);
    if (scenario.fail === "health")
      playbackAccess.getAppHealth.mockRejectedValue(new Error("lookup failed"));
    if (scenario.fail === "roots")
      playbackAccess.listScanRoots.mockRejectedValue(
        new Error("lookup failed"),
      );
    const adapter = deniedAdapter();
    const open = vi.fn();
    render(panel(adapter, projectId, rootId, playbackAccess, open));
    fireEvent.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    expect(
      await screen.findByText(/Playback is unavailable right now/),
    ).toBeTruthy();
    await act(async () => {
      await Promise.resolve();
    });
    expect(screen.queryByRole("region", { name: promptName })).toBeNull();
    expect(screen.queryByText(hint)).toBeNull();
    expect(open).not.toHaveBeenCalled();
    expect(playbackAccess.grantScanRootMediaRead).not.toHaveBeenCalled();
  });

  it("keeps unrelated playback errors generic", async () => {
    const adapter = deniedAdapter();
    adapter.createPlaybackSession.mockRejectedValue(
      new ExportAssociationsError("internal"),
    );
    const playbackAccess = access();
    render(panel(adapter, projectId, rootId, playbackAccess, vi.fn()));
    fireEvent.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    expect(
      await screen.findByText(/Playback could not start or continue/),
    ).toBeTruthy();
    expect(screen.queryByRole("region", { name: promptName })).toBeNull();
    expect(playbackAccess.listScanRoots).not.toHaveBeenCalled();
  });

  it("ignores a late permission lookup after the project context changes", async () => {
    const adapter = deniedAdapter();
    const playbackAccess = access([root(), root({ id: "root-2" })]);
    let resolveRoots!: (roots: readonly ScanRoot[]) => void;
    const pending = new Promise<readonly ScanRoot[]>((resolve) => {
      resolveRoots = resolve;
    });
    playbackAccess.listScanRoots.mockReturnValueOnce(pending);
    const open = vi.fn();
    const { rerender } = render(
      panel(adapter, projectId, rootId, playbackAccess, open),
    );
    fireEvent.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await waitFor(() =>
      expect(playbackAccess.listScanRoots).toHaveBeenCalled(),
    );
    rerender(panel(adapter, "project-2", "root-2", playbackAccess, open));
    const heading = screen.getByRole("heading", { name: "Exports" });
    heading.focus();
    await act(async () => {
      resolveRoots([root()]);
      await pending;
    });
    expect(screen.queryByRole("region", { name: promptName })).toBeNull();
    expect(screen.queryByText(hint)).toBeNull();
    expect(document.activeElement).toBe(heading);
    expect(open).not.toHaveBeenCalled();
  });

  it("cancels a pending permission lookup without consuming the first-use prompt", async () => {
    const adapter = deniedAdapter();
    const playbackAccess = access();
    let resolveRoots!: (roots: readonly ScanRoot[]) => void;
    const pending = new Promise<readonly ScanRoot[]>((resolve) => {
      resolveRoots = resolve;
    });
    playbackAccess.listScanRoots.mockReturnValueOnce(pending);
    const open = vi.fn();
    const user = userEvent.setup();
    const { container } = render(
      panel(adapter, projectId, rootId, playbackAccess, open),
    );
    const play = await screen.findByRole<HTMLButtonElement>("button", {
      name: "Play export Song.wav",
    });
    await user.click(play);
    await waitFor(() =>
      expect(playbackAccess.listScanRoots).toHaveBeenCalled(),
    );
    await user.click(
      screen.getByRole("button", { name: "Cancel playback of Song.wav" }),
    );
    await act(async () => {
      resolveRoots([root()]);
      await pending;
    });
    expect(screen.queryByRole("region", { name: promptName })).toBeNull();
    expect(screen.queryByText(hint)).toBeNull();
    expect(screen.queryByText(/Playback is unavailable right now/)).toBeNull();
    expect(screen.getByText("Playback cancelled.")).toBeTruthy();
    expect(container.querySelector("audio")).toBeNull();
    expect(open).not.toHaveBeenCalled();
    await user.click(play);
    expect(
      await screen.findByRole("region", { name: promptName }),
    ).toBeTruthy();
    expect(adapter.createPlaybackSession).toHaveBeenCalledTimes(2);
    expect(playbackAccess.grantScanRootMediaRead).not.toHaveBeenCalled();
  });

  it("does not look up permissions for a denial from an old context", async () => {
    const adapter = deniedAdapter();
    let reject!: (error: Error) => void;
    const pending = new Promise<PlaybackSession>((_resolve, fail) => {
      reject = fail;
    });
    adapter.createPlaybackSession.mockReturnValueOnce(pending);
    const playbackAccess = access([root(), root({ id: "root-2" })]);
    const open = vi.fn();
    const { rerender } = render(
      panel(adapter, projectId, rootId, playbackAccess, open),
    );
    fireEvent.click(
      await screen.findByRole("button", { name: "Play export Song.wav" }),
    );
    await waitFor(() =>
      expect(adapter.createPlaybackSession).toHaveBeenCalled(),
    );
    rerender(panel(adapter, "project-2", "root-2", playbackAccess, open));
    await act(async () => {
      reject(new ExportAssociationsError("access_denied"));
      await pending.catch(() => undefined);
    });
    expect(playbackAccess.listScanRoots).not.toHaveBeenCalled();
    expect(screen.queryByRole("region", { name: promptName })).toBeNull();
    expect(open).not.toHaveBeenCalled();
  });
});
