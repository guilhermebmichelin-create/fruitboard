import { useCallback, useEffect, useRef, useState } from "react";
import { channelLabel } from "../library/projectDetails";
import type { ExportAssociationSummary, PlaybackSession } from "./contracts";

/**
 * Terminal outcomes the panel owns (session revocation, fixed notice copy,
 * focus restoration). The player never touches the adapter or storage.
 */
export type ExportPlayerTerminalKind =
  "finished" | "changed" | "error" | "expired";

export type ExportPlayerStatus = "starting" | "ready" | "playing" | "paused";

export interface ExportPlaybackPlayerProps {
  /** Snapshot of the confirmed association at explicit activation. */
  readonly target: ExportAssociationSummary;
  /** Ephemeral native session; `mediaSrc` is the sole token transport (A6). */
  readonly session: PlaybackSession;
  /** User pressed Stop: the panel revokes the session and clears state. */
  readonly onStopPlayback: (sessionId: string) => void;
  /** Media ended, errored, or the session expired. */
  readonly onTerminalPlayback: (
    sessionId: string,
    kind: ExportPlayerTerminalKind,
  ) => void;
  /** Polite announcements for non-terminal status changes. */
  readonly onPlayerStatus: (
    status: Exclude<ExportPlayerStatus, "starting">,
  ) => void;
}

const STATUS_COPY: Readonly<Record<ExportPlayerStatus, string>> = {
  starting: "Preparing playback...",
  ready: "Ready to play",
  playing: "Playing",
  paused: "Paused",
};

function formatMediaClock(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "0:00";
  const total = Math.floor(seconds);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor((total % 3600) / 60);
  const remainder = total % 60;
  const secondsText = String(remainder).padStart(2, "0");
  if (hours > 0) {
    return `${hours}:${String(minutes).padStart(2, "0")}:${secondsText}`;
  }
  return `${minutes}:${secondsText}`;
}

function PlayIcon() {
  return (
    <svg
      aria-hidden="true"
      focusable="false"
      height="16"
      viewBox="0 0 16 16"
      width="16"
    >
      <path d="M4 2.5v11l9-5.5z" fill="currentColor" />
    </svg>
  );
}

function PauseIcon() {
  return (
    <svg
      aria-hidden="true"
      focusable="false"
      height="16"
      viewBox="0 0 16 16"
      width="16"
    >
      <path d="M3.5 2.5h3v11h-3zM9.5 2.5h3v11h-3z" fill="currentColor" />
    </svg>
  );
}

function StopIcon() {
  return (
    <svg
      aria-hidden="true"
      focusable="false"
      height="16"
      viewBox="0 0 16 16"
      width="16"
    >
      <rect fill="currentColor" height="9" rx="1" width="9" x="3.5" y="3.5" />
    </svg>
  );
}

function VolumeIcon() {
  return (
    <svg
      aria-hidden="true"
      fill="none"
      focusable="false"
      height="16"
      viewBox="0 0 16 16"
      width="16"
    >
      <path d="M2 6v4h3l4 3.5v-11L5 6H2z" fill="currentColor" />
      <path
        d="M11 5.5a3.5 3.5 0 0 1 0 5M12.8 4a6 6 0 0 1 0 8"
        stroke="currentColor"
        strokeLinecap="round"
        strokeWidth="1.4"
      />
    </svg>
  );
}

/**
 * Accessible desktop player for one explicitly activated, confirmed export
 * (#507). A session exists only because the panel minted it inside the Play
 * click handler (A8): this component mounts with that session, attaches its
 * sole approved `mediaSrc` transport to the single media element, and starts
 * playback once as the continuation of that explicit activation. Render,
 * navigation, selection, focus, and refresh can never mount it.
 */
export function ExportPlaybackPlayer({
  target,
  session,
  onStopPlayback,
  onTerminalPlayback,
  onPlayerStatus,
}: ExportPlaybackPlayerProps) {
  const audioRef = useRef<HTMLAudioElement | null>(null);
  const terminatedRef = useRef(false);
  const [status, setStatus] = useState<ExportPlayerStatus>("starting");
  const [duration, setDuration] = useState<number | null>(null);
  const [currentTime, setCurrentTime] = useState(0);
  const [seekValue, setSeekValue] = useState<number | null>(null);
  const [volume, setVolumeState] = useState(1);

  // Latest callbacks without re-running the per-session activation effect.
  const statusCallbackRef = useRef(onPlayerStatus);
  const terminalCallbackRef = useRef(onTerminalPlayback);
  const stopCallbackRef = useRef(onStopPlayback);
  useEffect(() => {
    statusCallbackRef.current = onPlayerStatus;
  }, [onPlayerStatus]);
  useEffect(() => {
    terminalCallbackRef.current = onTerminalPlayback;
  }, [onTerminalPlayback]);
  useEffect(() => {
    stopCallbackRef.current = onStopPlayback;
  }, [onStopPlayback]);

  const exportLabel = channelLabel(target.exportDisplayFilename);
  const projectLabel = channelLabel(target.projectDisplayFilename);
  const formatLabelText = session.format.toUpperCase();

  const announceStatus = useCallback(
    (next: Exclude<ExportPlayerStatus, "starting">) => {
      if (terminatedRef.current) return;
      setStatus(next);
      statusCallbackRef.current(next);
    },
    [],
  );

  const clearAudioElement = useCallback(() => {
    const element = audioRef.current;
    if (element === null) return;
    try {
      element.pause();
    } catch {
      // Clearing must never throw into a lifecycle handler.
    }
    try {
      element.removeAttribute("src");
    } catch {
      // The panel unmounts this element immediately after termination.
    }
  }, []);

  const terminate = useCallback(
    (kind: ExportPlayerTerminalKind) => {
      if (terminatedRef.current) return;
      terminatedRef.current = true;
      clearAudioElement();
      terminalCallbackRef.current(session.sessionId, kind);
    },
    [clearAudioElement, session.sessionId],
  );

  // Per-session generation fence: on unmount (navigation, replacement,
  // panel teardown) this player can never emit late events or announcements.
  useEffect(() => {
    terminatedRef.current = false;
    return () => {
      terminatedRef.current = true;
      clearAudioElement();
    };
  }, [session.sessionId, clearAudioElement]);

  // Explicit-activation continuation (A8): runs once for the session the
  // Play click minted. A refused start (lost transient activation) lands in
  // the ready state and waits for an explicit Play press; nothing retries.
  useEffect(() => {
    const element = audioRef.current;
    if (element === null) return;
    let cancelled = false;
    void (async () => {
      try {
        await element.play();
      } catch {
        if (!cancelled && !terminatedRef.current) {
          announceStatus("ready");
        }
        return;
      }
      if (!cancelled && !terminatedRef.current) {
        announceStatus("playing");
      }
    })();
    return () => {
      cancelled = true;
    };
  }, [session.sessionId, announceStatus]);

  // Session expiry (A8): the native side also refuses after this instant;
  // the timer turns it into a fixed UI state instead of a media error.
  useEffect(() => {
    const delay = session.expiresAtMs - Date.now();
    if (delay <= 0) {
      terminate("expired");
      return;
    }
    const timer = window.setTimeout(() => {
      terminate("expired");
    }, delay);
    return () => window.clearTimeout(timer);
  }, [session.expiresAtMs, terminate]);

  const togglePlayback = useCallback(async () => {
    const element = audioRef.current;
    if (element === null || terminatedRef.current) return;
    if (status === "playing") {
      try {
        element.pause();
      } catch {
        return;
      }
      announceStatus("paused");
      return;
    }
    if (status === "starting") return;
    try {
      await element.play();
    } catch {
      // Stay in ready/paused; the user may press the toggle again.
      return;
    }
    if (terminatedRef.current) return;
    announceStatus("playing");
  }, [announceStatus, status]);

  const stopPlayback = useCallback(() => {
    if (terminatedRef.current) return;
    terminatedRef.current = true;
    clearAudioElement();
    stopCallbackRef.current(session.sessionId);
  }, [clearAudioElement, session.sessionId]);

  const handleLoadedMetadata = useCallback(() => {
    const element = audioRef.current;
    if (element === null || terminatedRef.current) return;
    const nextDuration = element.duration;
    setDuration(
      Number.isFinite(nextDuration) && nextDuration > 0 ? nextDuration : null,
    );
    if (Number.isFinite(element.currentTime)) {
      setCurrentTime(element.currentTime);
    }
  }, []);

  const handleTimeUpdate = useCallback(() => {
    const element = audioRef.current;
    if (element === null || terminatedRef.current) return;
    if (Number.isFinite(element.currentTime)) {
      setCurrentTime(element.currentTime);
    }
  }, []);

  const shownTime = seekValue ?? currentTime;
  const seekPermille =
    duration !== null
      ? Math.min(1000, Math.max(0, Math.round((shownTime / duration) * 1000)))
      : 0;
  const seekDisabled = duration === null || status === "starting";

  const toggleLabel =
    status === "playing"
      ? `Pause playback of ${exportLabel}`
      : status === "paused"
        ? `Resume playback of ${exportLabel}`
        : `Play export ${exportLabel}`;
  const toggleText =
    status === "playing"
      ? "Pause playback"
      : status === "paused"
        ? "Resume playback"
        : "Play export";

  return (
    <div
      aria-label={`Player for ${exportLabel}`}
      className="export-player"
      data-export-player={target.id}
      id={`export-player-${target.id}`}
      role="group"
    >
      <p className="export-player__target">
        Player target: <bdi className="export-player__name">{exportLabel}</bdi>{" "}
        for project <bdi className="export-player__name">{projectLabel}</bdi> |{" "}
        {formatLabelText}
      </p>
      <p className="export-player__status" data-player-status={status}>
        Status: {STATUS_COPY[status]}
      </p>
      <div className="export-player__controls">
        <button
          aria-label={toggleLabel}
          className="library-button library-button--primary export-player__toggle"
          disabled={status === "starting"}
          id={`export-player-toggle-${target.id}`}
          onClick={() => void togglePlayback()}
          type="button"
        >
          {status === "playing" ? <PauseIcon /> : <PlayIcon />}
          <span>{toggleText}</span>
        </button>
        <button
          aria-label={`Stop playback of ${exportLabel}`}
          className="library-button library-button--secondary export-player__stop"
          onClick={stopPlayback}
          type="button"
        >
          <StopIcon />
          <span>Stop playback</span>
        </button>
      </div>
      <div className="export-player__scrub">
        <label
          className="export-player__field"
          htmlFor={`export-player-seek-${target.id}`}
        >
          <span>
            Seek in <bdi>{exportLabel}</bdi>
          </span>
          <input
            aria-valuetext={`${formatMediaClock(shownTime)} of ${duration === null ? "unknown duration" : formatMediaClock(duration)}`}
            disabled={seekDisabled}
            id={`export-player-seek-${target.id}`}
            max={1000}
            min={0}
            onChange={(event) => {
              const element = audioRef.current;
              const permille = Number(event.target.value);
              if (
                element === null ||
                terminatedRef.current ||
                duration === null
              ) {
                setSeekValue(null);
                return;
              }
              const nextTime = (permille / 1000) * duration;
              try {
                element.currentTime = nextTime;
              } catch {
                setSeekValue(null);
                return;
              }
              setCurrentTime(nextTime);
              setSeekValue(null);
            }}
            onInput={(event) => {
              if (duration === null) return;
              setSeekValue(
                (Number(event.currentTarget.value) / 1000) * duration,
              );
            }}
            type="range"
            value={seekPermille}
          />
        </label>
        <span className="export-player__clock" aria-hidden="true">
          {formatMediaClock(shownTime)} /{" "}
          {duration === null ? "unknown" : formatMediaClock(duration)}
        </span>
      </div>
      <div className="export-player__volume">
        <VolumeIcon />
        <label
          className="export-player__field"
          htmlFor={`export-player-volume-${target.id}`}
        >
          <span>
            Volume for <bdi>{exportLabel}</bdi>
          </span>
          <input
            aria-valuetext={`${Math.round(volume * 100)} percent`}
            id={`export-player-volume-${target.id}`}
            max={100}
            min={0}
            onChange={(event) => {
              const element = audioRef.current;
              const next = Number(event.target.value) / 100;
              setVolumeState(next);
              if (element !== null && !terminatedRef.current) {
                try {
                  element.volume = next;
                } catch {
                  // Volume is cosmetic; the session stays usable.
                }
              }
            }}
            type="range"
            value={Math.round(volume * 100)}
          />
        </label>
      </div>
      <p className="export-player__note">
        Playback uses bounded freshness checks, not an immutable snapshot. Audio
        already buffered may finish briefly after a change is detected;
        Fruitboard then stops playback and revokes the session. Playback is not
        saved and does not resume after a restart.
      </p>
      <audio
        aria-label={`Playback for ${exportLabel}`}
        className="library-visually-hidden"
        onEnded={() => terminate("finished")}
        onError={() => terminate("error")}
        onLoadedMetadata={handleLoadedMetadata}
        onPause={() => {
          if (!terminatedRef.current) announceStatus("paused");
        }}
        onPlay={() => {
          if (!terminatedRef.current) announceStatus("playing");
        }}
        onTimeUpdate={handleTimeUpdate}
        preload="none"
        ref={audioRef}
        src={session.mediaSrc}
      />
    </div>
  );
}
