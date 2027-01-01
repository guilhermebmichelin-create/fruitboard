import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import axe from "axe-core";
import { StrictMode } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";
import type { PlaybackSession } from "./contracts";
import { makeAssociation } from "./fake";
import {
  ExportPlaybackPlayer,
  type ExportPlayerStatus,
  type ExportPlayerTerminalKind,
} from "./ExportPlaybackPlayer";

const TOKEN = "a".repeat(64);
const MEDIA_PREFIX = ["http", "fruitboard-media.localhost/play?token="].join(
  "://",
);

function makeSession(
  overrides: Partial<PlaybackSession> = {},
): PlaybackSession {
  return {
    sessionId: "session-1",
    mediaSrc: `${MEDIA_PREFIX}${TOKEN}`,
    expiresAtMs: Date.now() + 600_000,
    format: "wav",
    ...overrides,
  };
}

function stubMedia() {
  const play = vi
    .spyOn(HTMLMediaElement.prototype, "play")
    .mockImplementation(() => Promise.resolve());
  const pause = vi
    .spyOn(HTMLMediaElement.prototype, "pause")
    .mockImplementation(() => undefined);
  return { play, pause };
}

function renderPlayer(
  options: {
    readonly exportDisplayFilename?: string;
    readonly projectDisplayFilename?: string;
    readonly session?: PlaybackSession;
    readonly strict?: boolean;
  } = {},
) {
  const target = makeAssociation({
    id: "assoc-1",
    projectFileId: "project-1",
    exportedAudioId: "audio-1",
    state: "confirmed",
    exportDisplayFilename: options.exportDisplayFilename ?? "Song.wav",
    projectDisplayFilename: options.projectDisplayFilename ?? "Song.flp",
  });
  const onStopPlayback = vi.fn<(sessionId: string) => void>();
  const onTerminalPlayback =
    vi.fn<(sessionId: string, kind: ExportPlayerTerminalKind) => void>();
  const onPlayerStatus =
    vi.fn<(status: Exclude<ExportPlayerStatus, "starting">) => void>();
  const player = (
    <ExportPlaybackPlayer
      onPlayerStatus={onPlayerStatus}
      onStopPlayback={onStopPlayback}
      onTerminalPlayback={onTerminalPlayback}
      session={options.session ?? makeSession()}
      target={target}
    />
  );
  const view = render(
    options.strict ? <StrictMode>{player}</StrictMode> : player,
  );
  return { ...view, onStopPlayback, onTerminalPlayback, onPlayerStatus };
}

function setDuration(audio: HTMLAudioElement, duration: number) {
  Object.defineProperty(audio, "duration", {
    configurable: true,
    value: duration,
  });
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

afterEach(() => {
  vi.restoreAllMocks();
  vi.useRealTimers();
});

describe("ExportPlaybackPlayer", () => {
  it("shows the target, then plays, pauses, and resumes from the keyboard", async () => {
    const { play, pause } = stubMedia();
    const { container, onPlayerStatus } = renderPlayer();
    const user = userEvent.setup();

    expect(screen.getByText(/Player target:/).textContent).toContain(
      "Song.wav",
    );
    expect(screen.getByText(/Player target:/).textContent).toContain(
      "Song.flp",
    );
    // Freshness and ephemerality disclosure is visible while a session lives.
    expect(screen.getByText(/bounded freshness checks/)).toBeTruthy();
    expect(screen.getByText(/does not resume after a restart/)).toBeTruthy();
    // The token is only the element source, never rendered text.
    expect(container.textContent).not.toContain(TOKEN);

    const pauseButton = await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });
    expect(play).toHaveBeenCalledTimes(1);
    expect(screen.getByText("Status: Playing")).toBeTruthy();
    await expectNoAxeViolations(container);

    pauseButton.focus();
    await user.keyboard("{Enter}");
    expect(pause).toHaveBeenCalled();
    const resumeButton = await screen.findByRole("button", {
      name: "Resume playback of Song.wav",
    });
    expect(screen.getByText("Status: Paused")).toBeTruthy();

    await user.click(resumeButton);
    expect(play).toHaveBeenCalledTimes(2);
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });
    expect(onPlayerStatus).toHaveBeenCalledWith("playing");
    expect(onPlayerStatus).toHaveBeenCalledWith("paused");
  });

  it("waits in the ready state when activation play is refused, without retrying", async () => {
    const { play } = stubMedia();
    play.mockRejectedValueOnce(new Error("NotAllowedError"));
    renderPlayer();

    const toggle = await screen.findByRole("button", {
      name: "Play export Song.wav",
    });
    expect(screen.getByText("Status: Ready to play")).toBeTruthy();
    expect(play).toHaveBeenCalledTimes(1);

    const user = userEvent.setup();
    await user.click(toggle);
    expect(play).toHaveBeenCalledTimes(2);
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });
  });

  it("exposes seek and volume values and keeps keyboard focus order", async () => {
    stubMedia();
    const { container } = renderPlayer();
    const user = userEvent.setup();
    const audio = container.querySelector("audio") as HTMLAudioElement;
    const pauseButton = await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });

    const seek = screen.getByLabelText(/Seek in Song\.wav/);
    expect(seek).toHaveProperty("disabled", true);

    setDuration(audio, 120);
    Object.defineProperty(audio, "currentTime", {
      configurable: true,
      value: 30,
      writable: true,
    });
    fireEvent(audio, new Event("loadedmetadata"));
    expect(screen.getByText("0:30 / 2:00")).toBeTruthy();
    expect(seek.getAttribute("aria-valuetext")).toBe("0:30 of 2:00");

    fireEvent.change(seek, { target: { value: "500" } });
    expect(audio.currentTime).toBe(60);

    const volume = screen.getByLabelText(/Volume for Song\.wav/);
    fireEvent.change(volume, { target: { value: "25" } });
    expect(audio.volume).toBe(0.25);
    expect(volume.getAttribute("aria-valuetext")).toBe("25 percent");

    // Tab order: toggle -> Stop -> seek -> volume.
    pauseButton.focus();
    await user.tab();
    expect(document.activeElement).toBe(
      screen.getByRole("button", { name: "Stop playback of Song.wav" }),
    );
    await user.tab();
    expect(document.activeElement).toBe(seek);
    await user.tab();
    expect(document.activeElement).toBe(volume);
  });

  it("reports ended once and fences late media events", async () => {
    const { pause } = stubMedia();
    const { container, onTerminalPlayback } = renderPlayer();
    const audio = container.querySelector("audio") as HTMLAudioElement;
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });

    fireEvent.ended(audio);
    expect(onTerminalPlayback).toHaveBeenCalledTimes(1);
    expect(onTerminalPlayback).toHaveBeenCalledWith("session-1", "finished");
    expect(pause).toHaveBeenCalled();

    fireEvent.ended(audio);
    fireEvent.error(audio);
    expect(onTerminalPlayback).toHaveBeenCalledTimes(1);
    expect(audio.getAttribute("src")).toBeNull();
  });

  it("reports a media error once with a terminal callback", async () => {
    stubMedia();
    const { container, onTerminalPlayback } = renderPlayer();
    const audio = container.querySelector("audio") as HTMLAudioElement;
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });

    fireEvent.error(audio);
    expect(onTerminalPlayback).toHaveBeenCalledTimes(1);
    expect(onTerminalPlayback).toHaveBeenCalledWith("session-1", "error");

    fireEvent.error(audio);
    expect(onTerminalPlayback).toHaveBeenCalledTimes(1);
  });

  it("expires an already-expired session instead of playing it", async () => {
    stubMedia();
    const { onTerminalPlayback } = renderPlayer({
      session: makeSession({ expiresAtMs: Date.now() - 1 }),
    });
    await waitFor(() =>
      expect(onTerminalPlayback).toHaveBeenCalledWith("session-1", "expired"),
    );
    expect(onTerminalPlayback).toHaveBeenCalledTimes(1);
  });

  it("expires the session when its timer reaches the native expiry", () => {
    stubMedia();
    vi.useFakeTimers();
    const { onTerminalPlayback } = renderPlayer({
      session: makeSession({ expiresAtMs: Date.now() + 60_000 }),
    });
    act(() => {
      vi.advanceTimersByTime(61_000);
    });
    expect(onTerminalPlayback).toHaveBeenCalledTimes(1);
    expect(onTerminalPlayback).toHaveBeenCalledWith("session-1", "expired");
  });

  it("stop clears the source and reports once", async () => {
    stubMedia();
    const { container, onStopPlayback } = renderPlayer();
    const user = userEvent.setup();
    const audio = container.querySelector("audio") as HTMLAudioElement;
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });

    const stop = screen.getByRole("button", {
      name: "Stop playback of Song.wav",
    });
    await user.click(stop);
    expect(onStopPlayback).toHaveBeenCalledTimes(1);
    expect(onStopPlayback).toHaveBeenCalledWith("session-1");
    expect(audio.getAttribute("src")).toBeNull();

    await user.click(stop);
    expect(onStopPlayback).toHaveBeenCalledTimes(1);
  });

  it("clears the departing element and ignores a late activation after unmount", async () => {
    const { play, pause } = stubMedia();
    let finish!: () => void;
    const pending = new Promise<void>((resolve) => {
      finish = resolve;
    });
    play.mockReturnValueOnce(pending);
    const { container, unmount, onPlayerStatus, onTerminalPlayback } =
      renderPlayer();
    const audio = container.querySelector("audio") as HTMLAudioElement;
    expect(audio.getAttribute("src")).not.toBeNull();
    unmount();
    expect(audio.isConnected).toBe(false);
    expect(audio.getAttribute("src")).toBeNull();
    expect(pause.mock.contexts).toContain(audio);

    await act(async () => {
      finish();
      await pending;
    });
    expect(onPlayerStatus).not.toHaveBeenCalled();
    expect(onTerminalPlayback).not.toHaveBeenCalled();
  });

  it("keeps the active source through StrictMode effect replay", async () => {
    const { pause } = stubMedia();
    const session = makeSession();
    const { container, unmount, onPlayerStatus } = renderPlayer({
      session,
      strict: true,
    });
    const audio = container.querySelector("audio") as HTMLAudioElement;
    await screen.findByRole("button", {
      name: "Pause playback of Song.wav",
    });
    expect(audio.getAttribute("src")).toBe(session.mediaSrc);
    expect(pause).not.toHaveBeenCalled();
    expect(onPlayerStatus).toHaveBeenCalledTimes(1);
    unmount();
    expect(audio.getAttribute("src")).toBeNull();
    expect(pause.mock.contexts).toContain(audio);
  });

  it("renders injection filenames as bounded text, never elements", async () => {
    stubMedia();
    const { container } = renderPlayer({
      exportDisplayFilename: "<img src=x onerror=alert(1)>.wav",
      projectDisplayFilename: "<b>Bad</b>.flp",
    });
    await screen.findByRole("button", {
      name: "Pause playback of <img src=x onerror=alert(1)>.wav",
    });
    expect(container.querySelector("img")).toBeNull();
    expect(container.querySelector("script")).toBeNull();
    expect(container.textContent).toContain("<img src=x onerror=alert(1)>.wav");
    expect(container.textContent).toContain("<b>Bad</b>.flp");
  });

  it("escapes bidi controls in names and announcements", async () => {
    stubMedia();
    const { container, onPlayerStatus } = renderPlayer({
      exportDisplayFilename: "Mix\u202e.wav",
    });
    await screen.findByRole("button", {
      name: "Pause playback of Mix\\u202e.wav",
    });
    expect(container.textContent).toContain("Mix\\u202e.wav");
    expect(container.textContent).not.toContain("\u202e");
    expect(onPlayerStatus).toHaveBeenCalledWith("playing");
  });
});
