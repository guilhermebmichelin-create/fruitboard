import { Choice } from "../app/Choice";
import { ReadingGuide } from "../app/ReadingGuide";
import {
  useCallback,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
  type MutableRefObject,
} from "react";
import { useFocusAfterCommit } from "../app/useFocusAfterCommit";
import { channelLabel } from "../library/projectDetails";
import type { PlatformPort } from "../platform/contracts";
import {
  ExportPlaybackPlayer,
  type ExportPlayerStatus,
  type ExportPlayerTerminalKind,
} from "./ExportPlaybackPlayer";
import {
  ExportAssociationsError,
  type ExportAssociationPage,
  type ExportAssociationSummary,
  type ExportAssociationsAdapter,
  type ExportAssociationsErrorCode,
  type ExportCandidatePage,
  type ExportCandidateSummary,
  type ExportMatchEvidence,
  type ExportMatchEvidenceCode,
  type ManualDecisionProvenance,
  type PlaybackSession,
} from "./contracts";

type PanelState =
  | { readonly kind: "loading" }
  | { readonly kind: "offline" }
  | { readonly kind: "error" }
  | {
      readonly kind: "ready";
      readonly page: ExportAssociationPage;
      readonly refreshing: boolean;
      readonly refreshError: boolean;
    };

type PickerState =
  | { readonly kind: "closed" }
  | { readonly kind: "loading" }
  | { readonly kind: "offline" }
  | { readonly kind: "error" }
  | {
      readonly kind: "ready";
      readonly page: ExportCandidatePage;
      readonly loadingMore: boolean;
      readonly loadMoreError: boolean;
    };

type RowAction =
  | "confirm"
  | "reject"
  | "remove"
  | "reconfirm"
  | "manual"
  | "recompute"
  | "check";

type ActionState =
  | { readonly kind: "idle" }
  | {
      readonly kind: "working";
      readonly associationId: string | null;
      readonly action: RowAction;
      readonly message: string;
    };

const EVIDENCE_LABELS: Readonly<Record<ExportMatchEvidenceCode, string>> = {
  normalized_stem_exact: "Normalized filename stem exactly matches",
  normalized_stem_exact_with_export_suffix:
    "Normalized stem matches after an export suffix",
  normalized_stem_token_overlap: "Filename tokens overlap",
  export_version_suffix: "Export version suffix differs",
  same_folder: "Same folder",
  nested_export_folder: "Nested export folder",
  nearby_folder: "Nearby folder",
  distant_folder: "Distant folder",
  different_root: "Different project folder",
  modified_after_project: "Exported after the project was modified",
  modified_before_project: "Exported before the project was modified",
  tiny_file: "File is unusually small",
  stem_or_sample_like_name_unreviewed:
    "Name looks like a stem or sample (unreviewed heuristic)",
  ambiguous_hardlink_unreviewed: "Multiple hard links flagged (unreviewed)",
  ambiguous_candidate_for_project:
    "Several candidate exports match this project",
  ambiguous_project_for_candidate: "This export matches several projects",
};

function formatUtc(timestampMs: number): string {
  const date = new Date(timestampMs);
  if (Number.isNaN(date.valueOf())) return "Unavailable";
  return `${new Intl.DateTimeFormat("en-US", {
    dateStyle: "medium",
    timeStyle: "short",
    timeZone: "UTC",
  }).format(date)} UTC`;
}

function formatBytes(bytes: number): string {
  return `${bytes.toLocaleString("en-US")} bytes`;
}

function originLabel(origin: ExportAssociationSummary["origin"]): string {
  switch (origin) {
    case "suggestion":
      return "Suggested";
    case "manual_association":
      return "Manual association";
    case "replacement_reconfirmation":
      return "Replacement re-confirmation";
  }
}

function actionLabel(action: ManualDecisionProvenance["action"]): string {
  switch (action) {
    case "confirm":
      return "Manual confirm";
    case "reject":
      return "Manual reject";
    case "manual_associate":
      return "Manual association";
    case "replacement_reconfirm":
      return "Replacement re-confirmation";
  }
}

function presenceLabel(presence: ExportAssociationSummary["presence"]): string {
  switch (presence) {
    case "present":
      return "Present";
    case "missing":
      return "Missing";
    case "offline":
      return "Offline";
    case "permission_denied":
      return "Access denied";
  }
}

/** Presence meta line; non-present states carry when they began (issue #508). */
function presenceMetaText(item: ExportAssociationSummary): string {
  const label = presenceLabel(item.presence);
  return item.presence === "present"
    ? label
    : `${label} since ${formatUtc(item.presenceSinceAtMs)}`;
}

function stillPresenceWord(
  presence: ExportAssociationSummary["presence"],
): string {
  switch (presence) {
    case "missing":
      return "missing";
    case "offline":
      return "offline";
    case "permission_denied":
      return "inaccessible";
    case "present":
      return "present";
  }
}

function confirmedPresenceNote(
  presence: ExportAssociationSummary["presence"],
): string | null {
  switch (presence) {
    case "present":
      return null;
    case "missing":
      return "This export is missing. Your confirmed association and decision are kept. Fruitboard does not search for it elsewhere. Use Check again after the file is back in this folder.";
    case "offline":
      return "This export is offline or unavailable right now. Your confirmed association and decision are kept.";
    case "permission_denied":
      return "Access to this export was denied at the last check. Your confirmed association and decision are kept. Check the folder access in Preferences, then use Check again.";
  }
}

function suggestionPresenceNote(item: ExportAssociationSummary): string | null {
  if (item.retired || item.presence === "missing") {
    return "This suggested file is no longer present. It stays in history and cannot be confirmed until it is available again.";
  }
  if (item.presence === "offline") {
    return "This suggested file is offline right now. It stays in history and cannot be confirmed until it is available again.";
  }
  if (item.presence === "permission_denied") {
    return "Access to this suggested file was denied at the last check. It stays in history and cannot be confirmed until it is available again.";
  }
  return null;
}

function formatLabel(format: ExportCandidateSummary["format"]): string {
  return format.toUpperCase();
}

function evidenceSummary(evidence: ExportMatchEvidence): string {
  return evidence.clauses
    .map(
      (clause) =>
        `${EVIDENCE_LABELS[clause.code]} (${clause.weight > 0 ? "+" : ""}${clause.weight})`,
    )
    .join("; ");
}

function isOfflineError(error: unknown): boolean {
  return (
    error instanceof ExportAssociationsError && error.code === "unavailable"
  );
}

function errorCode(error: unknown): ExportAssociationsErrorCode {
  return error instanceof ExportAssociationsError ? error.code : "internal";
}

function actionErrorCopy(action: RowAction, error: unknown): string {
  const code = errorCode(error);
  if (code === "unavailable") {
    return "Export associations are offline or unavailable. Saved decisions were not changed.";
  }
  if (code === "conflict") {
    return "The association or file changed. Refresh the section and review the latest state before trying again.";
  }
  if (code === "not_found") {
    return "That association is no longer available. Refresh the section to see the latest decisions.";
  }
  if (code === "access_denied") {
    return "This project folder is not enabled for export associations.";
  }
  if (code === "invalid_request") {
    return "The request was not valid. No association was changed.";
  }
  switch (action) {
    case "confirm":
      return "The association could not be confirmed. Try again.";
    case "reject":
      return "The association could not be rejected. Try again.";
    case "remove":
      return "The association could not be removed. Try again.";
    case "reconfirm":
      return "The replacement could not be re-confirmed. Try again.";
    case "manual":
      return "The export could not be associated. Try again.";
    case "recompute":
      return "Likely matches could not be checked. Try again.";
    case "check":
      return "This folder could not be checked again. Your associations were not changed.";
  }
}

type PlaybackNoticeKind = ExportPlayerTerminalKind | "unavailable";

interface PlaybackNotice {
  readonly associationId: string;
  readonly kind: PlaybackNoticeKind;
}

type PlaybackAccess = Pick<PlatformPort, "getAppHealth" | "listScanRoots">;

interface PlaybackAccessNotice {
  readonly target: ExportAssociationSummary;
  readonly kind: "prompt" | "hint";
}

// Per app session and port. No paths, tokens or permission decisions are
// stored. The opaque root ID only distinguishes first-use explanations.
const explainedPlaybackRoots = new WeakMap<PlaybackAccess, Set<string>>();
const PLAYBACK_ACCESS_HINT =
  "Check Allow audio playback in Preferences for the folder containing the exported audio.";

function isRootArray(value: unknown): boolean {
  return Array.isArray(value);
}

async function hasUnexplainedPlaybackAccess(
  access: PlaybackAccess,
  rootId: string,
): Promise<boolean> {
  try {
    const [health, roots] = await Promise.all([
      access.getAppHealth(),
      access.listScanRoots(),
    ]);
    if (
      health.status !== "ok" ||
      health.runtime !== "desktop" ||
      health.mediaPlaybackAvailable !== true ||
      !isRootArray(roots)
    ) {
      return false;
    }
    const matches = roots.filter((root) => root.id === rootId);
    const root = matches[0];
    return (
      matches.length === 1 &&
      root !== undefined &&
      root.enabled === true &&
      root.availability === "available" &&
      root.mode === "localNtfs" &&
      root.mediaReadGranted === false &&
      root.mediaReadGrantedAtMs === null
    );
  } catch {
    return false;
  }
}

function markPlaybackExplanation(
  access: PlaybackAccess,
  rootId: string,
): boolean {
  const roots = explainedPlaybackRoots.get(access) ?? new Set<string>();
  if (roots.has(rootId)) return false;
  roots.add(rootId);
  explainedPlaybackRoots.set(access, roots);
  return true;
}

/**
 * Fixed terminal copy (#507): no error text, path, token, or media metadata
 * may alter these strings.
 */
const PLAYBACK_NOTICE_COPY: Readonly<Record<PlaybackNoticeKind, string>> = {
  finished: "Playback finished.",
  changed:
    "This export changed or became unavailable, so playback stopped. Review the latest state and re-confirm the changed file before playing again. Nothing was modified.",
  unavailable:
    "Playback is unavailable right now. Nothing was changed. Try again later.",
  error:
    "Playback could not start or continue. The export may have changed or become unavailable. Nothing was modified.",
  expired:
    "The playback session expired, so playback stopped. Press Play to start a fresh session.",
};

function mintFailureNoticeKind(error: unknown): PlaybackNoticeKind {
  const code = errorCode(error);
  if (code === "conflict") return "changed";
  if (
    code === "unavailable" ||
    code === "not_found" ||
    code === "access_denied"
  ) {
    return "unavailable";
  }
  return "error";
}

function isPlayableTarget(
  items: readonly ExportAssociationSummary[],
  target: ExportAssociationSummary,
): boolean {
  const current = items.find((item) => item.id === target.id);
  return (
    current !== undefined &&
    current.projectFileId === target.projectFileId &&
    current.exportedAudioId === target.exportedAudioId &&
    current.fingerprint === target.fingerprint &&
    current.state === "confirmed" &&
    current.playbackGate === "confirmed_current" &&
    current.presence === "present" &&
    current.replacement === null
  );
}

function gateCopy(item: ExportAssociationSummary): string {
  if (item.state === "suggested") return "Likely match - not confirmed";
  if (item.state === "rejected") return "Rejected - not suggested again";
  switch (item.playbackGate) {
    case "confirmed_current":
      return "Confirmed";
    case "replacement_reconfirmation_required":
      return "Confirmed - replacement requires re-confirmation before replay";
    case "subject_unavailable":
      return "Confirmed - file unavailable";
    case "refused_ambiguous_hardlink":
      return "Confirmed - multiple hard links flagged for playback review";
    case "not_confirmed":
      return "Not confirmed";
  }
}

function provenanceText(item: ExportAssociationSummary): string | null {
  const provenance = item.manualProvenance;
  if (provenance === null || item.manualOverrideAtMs === null) return null;
  return `${actionLabel(provenance.action)} at ${formatUtc(item.manualOverrideAtMs)}`;
}

function isValidReconfirmationOf(
  candidate: ExportAssociationSummary,
  anchor: ExportAssociationSummary,
): boolean {
  const provenance = candidate.manualProvenance;
  return (
    candidate.state === "confirmed" &&
    provenance?.action === "replacement_reconfirm" &&
    candidate.replacesAssociationId === anchor.id &&
    provenance.replacesAssociationId === anchor.id &&
    provenance.previousFingerprint === anchor.fingerprint &&
    provenance.replacementFingerprint === candidate.fingerprint
  );
}

function replacementChainOrder(
  left: ExportAssociationSummary,
  right: ExportAssociationSummary,
): number {
  return (
    left.createdAtMs - right.createdAtMs ||
    (left.manualOverrideAtMs ?? Number.MAX_SAFE_INTEGER) -
      (right.manualOverrideAtMs ?? Number.MAX_SAFE_INTEGER) ||
    left.updatedAtMs - right.updatedAtMs ||
    left.id.localeCompare(right.id)
  );
}

/**
 * Storage only accepts re-confirmation from the last valid confirmed
 * ancestor for a replacement target. Pending intermediate confirmations
 * share that target but are not valid anchors, so only the resolved anchor
 * (and only while it is still pending) gets an actionable card; other
 * predecessors fall through to the historical group. Successor associations
 * are created after their asset exists, so creation order follows the
 * replacement chain. The association list is paged by ID, not by lineage, so
 * a partial list may omit the anchor entirely: only resolve an anchor when
 * every association for the project is loaded, and never offer
 * re-confirmation from a partial list.
 */
function actionableReconfirmationIds(
  items: readonly ExportAssociationSummary[],
  lineageComplete: boolean,
): ReadonlySet<string> {
  const actionable = new Set<string>();
  if (!lineageComplete) return actionable;
  const predecessorsByTarget = new Map<string, ExportAssociationSummary[]>();
  for (const item of items) {
    if (item.state !== "confirmed" || item.replacement === null) continue;
    const targetId = item.replacement.replacementExportedAudioId;
    const group = predecessorsByTarget.get(targetId) ?? [];
    group.push(item);
    predecessorsByTarget.set(targetId, group);
  }
  for (const predecessors of predecessorsByTarget.values()) {
    const ordered = [...predecessors].sort(replacementChainOrder);
    let anchor: ExportAssociationSummary | undefined;
    for (const candidate of ordered) {
      if (anchor === undefined || isValidReconfirmationOf(candidate, anchor)) {
        anchor = candidate;
      }
    }
    if (
      anchor !== undefined &&
      anchor.replacement?.reconfirmedByAssociationId === null
    ) {
      actionable.add(anchor.id);
    }
  }
  return actionable;
}

interface ExportAssociationsPanelProps {
  readonly adapter: ExportAssociationsAdapter | undefined;
  readonly projectFileId: string;
  readonly projectDisplayFilename: string;
  readonly rootId: string;
  readonly headingId?: string;
  readonly playbackAccess?: PlaybackAccess | undefined;
  readonly onOpenPlaybackPreferences?: (() => void) | undefined;
}

// The native service has one stream. Wait for each mint to finish before
// issuing another, including across panel unmounts. The barrier retains no
// session token or adapter.
let pendingMint: Promise<void> | null = null;

async function mintPlaybackSession(
  adapter: ExportAssociationsAdapter,
  target: ExportAssociationSummary,
  isCurrent: () => boolean,
): Promise<PlaybackSession | null> {
  const previous = pendingMint;
  let release!: () => void;
  const turn = new Promise<void>((resolve) => {
    release = resolve;
  });
  pendingMint = turn;
  try {
    if (previous !== null) await previous;
    if (!isCurrent()) return null;
    return await adapter.createPlaybackSession(target.id, target.fingerprint);
  } finally {
    release();
    if (pendingMint === turn) pendingMint = null;
  }
}

export function ExportAssociationsPanel(props: ExportAssociationsPanelProps) {
  const { adapter, projectFileId, rootId, playbackAccess } = props;
  const canOpenPreferences = props.onOpenPlaybackPreferences !== undefined;
  const [scope, setScope] = useState({
    adapter,
    projectFileId,
    rootId,
    playbackAccess,
    canOpenPreferences,
    revision: 0,
  });
  if (
    scope.adapter !== adapter ||
    scope.projectFileId !== projectFileId ||
    scope.rootId !== rootId ||
    scope.playbackAccess !== playbackAccess ||
    scope.canOpenPreferences !== canOpenPreferences
  ) {
    setScope({
      adapter,
      projectFileId,
      rootId,
      playbackAccess,
      canOpenPreferences,
      revision: scope.revision + 1,
    });
  }
  return <ExportAssociationsPanelContent key={scope.revision} {...props} />;
}

function ExportAssociationsPanelContent({
  adapter,
  projectFileId,
  projectDisplayFilename,
  rootId,
  playbackAccess,
  onOpenPlaybackPreferences,
  headingId = "project-detail-exports-title",
}: ExportAssociationsPanelProps) {
  const pickerId = useId();
  const candidateSelectId = useId();
  const manualTitleId = useId();
  const permissionTitleId = useId();
  const permissionDraftHintId = useId();
  const permissionHeading = useRef<HTMLHeadingElement>(null);
  const [state, setState] = useState<PanelState>({ kind: "loading" });
  const [announcement, setAnnouncement] = useState("");
  const [actionState, setActionState] = useState<ActionState>({
    kind: "idle",
  });
  const [actionError, setActionError] = useState<string | null>(null);
  const [pickerOpen, setPickerOpen] = useState(false);
  const [pickerState, setPickerState] = useState<PickerState>({
    kind: "closed",
  });
  const [selectedCandidateId, setSelectedCandidateId] = useState("");
  const [playback, setPlayback] = useState<{
    readonly associationId: string;
    readonly session: PlaybackSession;
    readonly target: ExportAssociationSummary;
    readonly projectFileId: string;
    readonly rootId: string;
  } | null>(null);
  const [playbackWorkingId, setPlaybackWorkingId] = useState<string | null>(
    null,
  );
  const [playbackNotice, setPlaybackNotice] = useState<PlaybackNotice | null>(
    null,
  );
  const [accessNotice, setAccessNotice] = useState<PlaybackAccessNotice | null>(
    null,
  );
  const mounted = useRef(true);
  const requestSequence = useRef(0);
  const actionSequence = useRef(0);
  const pickerSequence = useRef(0);
  const playbackSequence = useRef(0);
  const pendingPlayback = useRef<ExportAssociationSummary | null>(null);
  const activeSessionId = useRef<string | null>(null);
  const buttonRefs = useRef(new Map<string, HTMLButtonElement>());
  const latestItemsRef = useRef<readonly ExportAssociationSummary[]>([]);
  const selectRef = useRef<HTMLButtonElement | null>(null);
  const { prepareFocus, cancelPendingFocus } = useFocusAfterCommit();

  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
      requestSequence.current += 1;
      actionSequence.current += 1;
      pickerSequence.current += 1;
      playbackSequence.current += 1;
      cancelPendingFocus();
    };
  }, [cancelPendingFocus]);

  // The keyed panel is unmounted when its context changes. Cleanup retains
  // the adapter that owns the previous session.
  useLayoutEffect(
    () => () => {
      playbackSequence.current += 1;
      requestSequence.current += 1;
      pendingPlayback.current = null;
      latestItemsRef.current = [];
      const sessionId = activeSessionId.current;
      activeSessionId.current = null;
      if (sessionId !== null && adapter !== undefined) {
        void adapter.stopPlaybackSession(sessionId).catch(() => undefined);
      }
    },
    [adapter],
  );

  // Window destruction / renderer teardown (A8): revoke best-effort on
  // pagehide and fence any late response. The native session expiry is the
  // backstop when this cannot run.
  useEffect(() => {
    const onPageHide = () => {
      playbackSequence.current += 1;
      pendingPlayback.current = null;
      setAccessNotice(null);
      const sessionId = activeSessionId.current;
      activeSessionId.current = null;
      setPlayback(null);
      setPlaybackWorkingId(null);
      if (sessionId !== null && adapter !== undefined) {
        void adapter.stopPlaybackSession(sessionId).catch(() => undefined);
      }
    };
    window.addEventListener("pagehide", onPageHide);
    return () => window.removeEventListener("pagehide", onPageHide);
  }, [adapter]);

  const focusHeading = useCallback((): HTMLElement | null => {
    return document.getElementById(headingId);
  }, [headingId]);

  const loadAssociations = useCallback(
    async (preserve: boolean): Promise<boolean> => {
      if (adapter === undefined) {
        setState({ kind: "offline" });
        return false;
      }
      const sequence = ++requestSequence.current;
      if (!preserve) {
        setAccessNotice(null);
        setState({ kind: "loading" });
      } else {
        setState((current) =>
          current.kind === "ready"
            ? { ...current, refreshing: true, refreshError: false }
            : current,
        );
      }
      try {
        let page = await adapter.listProjectAssociations(projectFileId, null);
        if (!mounted.current || sequence !== requestSequence.current) {
          return false;
        }
        // Preserve-refresh keeps every page the user already loaded:
        // re-fetching only page one would silently drop cards loaded via
        // Load more, and post-action announcements could no longer read
        // their updated state. Bounded by the previously loaded count.
        const targetCount = preserve ? latestItemsRef.current.length : 0;
        while (
          preserve &&
          page.items.length < targetCount &&
          page.hasMore &&
          page.nextCursor !== null
        ) {
          const next = await adapter.listProjectAssociations(
            projectFileId,
            page.nextCursor,
          );
          if (!mounted.current || sequence !== requestSequence.current) {
            return false;
          }
          const merged = [...page.items, ...next.items];
          page = {
            items: merged,
            nextCursor: next.nextCursor,
            hasMore: next.hasMore,
          };
          if (merged.length === 0 || next.items.length === 0) break;
        }
        latestItemsRef.current = page.items;
        const items = page.items;
        setAccessNotice((notice) =>
          notice !== null && !isPlayableTarget(items, notice.target)
            ? null
            : notice,
        );
        setState({
          kind: "ready",
          page,
          refreshing: false,
          refreshError: false,
        });
        return true;
      } catch (error) {
        if (!mounted.current || sequence !== requestSequence.current) {
          return false;
        }
        const offline = isOfflineError(error);
        setState((current) =>
          preserve && current.kind === "ready"
            ? { ...current, refreshing: false, refreshError: true }
            : offline
              ? { kind: "offline" }
              : { kind: "error" },
        );
        return false;
      }
    },
    [adapter, projectFileId],
  );

  useEffect(() => {
    const timer = window.setTimeout(() => {
      void loadAssociations(false);
    }, 0);
    return () => window.clearTimeout(timer);
  }, [loadAssociations, rootId]);

  // A refresh can invalidate a target while its native session is still
  // being created. Release the UI immediately so a new explicit Play can
  // proceed. The old response is revoked by its original adapter below.
  useLayoutEffect(() => {
    const target = pendingPlayback.current;
    if (
      target === null ||
      state.kind !== "ready" ||
      isPlayableTarget(state.page.items, target)
    ) {
      return;
    }
    playbackSequence.current += 1;
    pendingPlayback.current = null;
    setPlaybackWorkingId(null);
    setPlaybackNotice({ associationId: target.id, kind: "changed" });
  }, [state]);

  const loadMoreAssociations = async () => {
    if (
      adapter === undefined ||
      state.kind !== "ready" ||
      state.page.nextCursor === null
    ) {
      return;
    }
    const cursor = state.page.nextCursor;
    const sequence = ++requestSequence.current;
    setState({ ...state, refreshing: true, refreshError: false });
    try {
      const next = await adapter.listProjectAssociations(projectFileId, cursor);
      if (!mounted.current || sequence !== requestSequence.current) return;
      latestItemsRef.current = [...state.page.items, ...next.items];
      setState((current) =>
        current.kind === "ready"
          ? {
              kind: "ready",
              page: {
                items: [...current.page.items, ...next.items],
                nextCursor: next.nextCursor,
                hasMore: next.hasMore,
              },
              refreshing: false,
              refreshError: false,
            }
          : current,
      );
    } catch {
      if (!mounted.current || sequence !== requestSequence.current) return;
      setState((current) =>
        current.kind === "ready"
          ? { ...current, refreshing: false, refreshError: true }
          : { kind: "error" },
      );
    }
  };

  const stopPlayback = useCallback(
    async (sessionId: string, notice: PlaybackNotice | null = null) => {
      // A late callback from an older player may revoke only its own
      // session. It must leave any newer activation and focus alone.
      if (activeSessionId.current !== sessionId) {
        if (adapter !== undefined) {
          await adapter.stopPlaybackSession(sessionId).catch(() => undefined);
        }
        return;
      }
      playbackSequence.current += 1;
      activeSessionId.current = null;
      pendingPlayback.current = null;
      // Only clear the mounted player when it is still this session; a
      // newer explicit activation must never be overwritten by a late stop.
      setPlayback((current) =>
        current?.session.sessionId === sessionId ? null : current,
      );
      setPlaybackWorkingId(null);
      setPlaybackNotice(notice);
      if (adapter !== undefined) {
        try {
          await adapter.stopPlaybackSession(sessionId);
        } catch {
          // The native session also expires on its own; clearing the
          // player above is the user-visible outcome either way.
        }
      }
    },
    [adapter],
  );

  /**
   * Focus is restored to the card's Play button only when it was inside the
   * ending player (or already lost to the document body). State updates
   * triggered from elsewhere never move focus (see the #507 UI definition).
   */
  const focusWasInPlayer = useCallback((associationId: string): boolean => {
    const active = document.activeElement;
    if (
      active === null ||
      active === document.body ||
      active === document.documentElement
    ) {
      return true;
    }
    const region = document.getElementById(`export-player-${associationId}`);
    return region !== null && region.contains(active);
  }, []);

  const endPlaybackSession = useCallback(
    (
      sessionId: string,
      associationId: string,
      notice: PlaybackNotice | null,
      announcementText: string | null,
    ) => {
      const restoreFocus = focusWasInPlayer(associationId);
      const request = restoreFocus ? prepareFocus() : null;
      if (announcementText !== null) setAnnouncement(announcementText);
      void stopPlayback(sessionId, notice).then(() => {
        request?.(
          () =>
            buttonRefs.current.get(`${associationId}:play`) ?? focusHeading(),
          () => mounted.current,
        );
      });
    },
    [focusHeading, focusWasInPlayer, prepareFocus, stopPlayback],
  );

  const handlePlayerStop = useCallback(
    (sessionId: string) => {
      if (
        playback?.session.sessionId !== sessionId ||
        activeSessionId.current !== sessionId
      ) {
        void stopPlayback(sessionId);
        return;
      }
      endPlaybackSession(
        sessionId,
        playback.associationId,
        null,
        "Playback stopped.",
      );
    },
    [endPlaybackSession, playback, stopPlayback],
  );

  const handlePlayerTerminal = useCallback(
    (sessionId: string, kind: ExportPlayerTerminalKind) => {
      if (
        playback?.session.sessionId !== sessionId ||
        activeSessionId.current !== sessionId
      ) {
        return;
      }
      // The notice text announces the outcome once (status/alert); the
      // polite announcement region must not repeat it with the label.
      endPlaybackSession(
        sessionId,
        playback.associationId,
        { associationId: playback.associationId, kind },
        null,
      );
    },
    [endPlaybackSession, playback],
  );

  const handlePlayerStatus = useCallback(
    (status: Exclude<ExportPlayerStatus, "starting">) => {
      if (playback === null) return;
      const label = channelLabel(playback.target.exportDisplayFilename);
      setAnnouncement(
        status === "playing"
          ? `${label} is playing.`
          : status === "paused"
            ? `${label} paused.`
            : `${label} is ready to play.`,
      );
    },
    [playback],
  );

  // Changed/unavailable fence (A3/A8): a refresh, removal, or project/root
  // prop change that invalidates the playing target stops playback with
  // fixed changed copy. This effect only ever stops; it never mints,
  // confirms, or plays.
  useEffect(() => {
    if (playback === null) return;
    let invalid =
      playback.projectFileId !== projectFileId || playback.rootId !== rootId;
    if (!invalid && state.kind === "ready") {
      invalid = !isPlayableTarget(state.page.items, playback.target);
    } else if (!invalid) {
      invalid = true;
    }
    if (!invalid) return;
    // Deferred one tick: the fence reacts to a committed render, and the
    // session guard in the terminal handler rejects stale firings.
    const timer = window.setTimeout(() => {
      handlePlayerTerminal(playback.session.sessionId, "changed");
    }, 0);
    return () => window.clearTimeout(timer);
  }, [handlePlayerTerminal, playback, projectFileId, rootId, state]);

  // Cancel only the current intent. A late native response still goes through
  // the existing session cleanup, and a later Play keeps its own sequence.
  const cancelPendingPlayback = (
    associationId: string,
    button: HTMLButtonElement,
  ) => {
    if (pendingPlayback.current?.id !== associationId) return;
    const active = document.activeElement;
    const request =
      active === button ||
      active === document.body ||
      active === document.documentElement
        ? prepareFocus()
        : null;
    const sequence = ++playbackSequence.current;
    pendingPlayback.current = null;
    setPlaybackWorkingId(null);
    setAnnouncement("Playback cancelled.");
    request?.(
      () => {
        const play = buttonRefs.current.get(`${associationId}:play`);
        return play && !play.disabled ? play : focusHeading();
      },
      () => mounted.current && sequence === playbackSequence.current,
    );
  };

  // Explicit playback activation only (A8): no session exists and no
  // media source is attached before this click handler runs.
  const playExport = async (item: ExportAssociationSummary) => {
    if (
      adapter === undefined ||
      item.projectFileId !== projectFileId ||
      !isPlayableTarget(latestItemsRef.current, item)
    ) {
      return;
    }
    setAnnouncement((current) =>
      current === "Playback cancelled." ? "" : current,
    );
    // Reserve click order before the first await (Dots 7758244589): a
    // newer Play click that lands while this click's teardown of the
    // previous session is still pending gets a newer sequence, and this
    // older click is fenced out when its teardown resolves instead of
    // replacing the newer player by response order.
    const sequence = ++playbackSequence.current;
    pendingPlayback.current = item;
    setAccessNotice(null);
    // Replacement: explicitly end any previous player's session first.
    const previousSessionId = activeSessionId.current;
    if (previousSessionId !== null) {
      activeSessionId.current = null;
      setPlayback(null);
      try {
        await adapter.stopPlaybackSession(previousSessionId);
      } catch {
        // The native side also revokes the superseded session on mint.
      }
      if (!mounted.current || sequence !== playbackSequence.current) {
        return;
      }
    }
    // Recheck after the previous session's teardown, before minting.
    if (!isPlayableTarget(latestItemsRef.current, item)) {
      pendingPlayback.current = null;
      setPlaybackWorkingId(null);
      setPlaybackNotice({ associationId: item.id, kind: "changed" });
      return;
    }
    const request = prepareFocus();
    setPlaybackNotice((current) =>
      current?.associationId === item.id ? null : current,
    );
    setPlaybackWorkingId(item.id);
    try {
      const session = await mintPlaybackSession(
        adapter,
        item,
        () =>
          mounted.current &&
          sequence === playbackSequence.current &&
          isPlayableTarget(latestItemsRef.current, item),
      );
      const superseded =
        !mounted.current || sequence !== playbackSequence.current;
      if (
        session === null ||
        superseded ||
        !isPlayableTarget(latestItemsRef.current, item)
      ) {
        // Activation finished after unmount/stop/replacement: the backend
        // already minted this session, so end it by its returned ID
        // instead of dropping the response (a superseded ID is a safe
        // no-op natively). Without this, no player exists to clean up.
        if (!superseded) {
          pendingPlayback.current = null;
          setPlaybackWorkingId(null);
          setPlaybackNotice({ associationId: item.id, kind: "changed" });
        }
        if (session !== null) {
          try {
            await adapter.stopPlaybackSession(session.sessionId);
          } catch {
            // The native session also expires on its own.
          }
        }
        return;
      }
      pendingPlayback.current = null;
      activeSessionId.current = session.sessionId;
      setPlayback({
        associationId: item.id,
        session,
        target: item,
        projectFileId,
        rootId,
      });
      setPlaybackWorkingId(null);
      request(
        () => document.getElementById(`export-player-toggle-${item.id}`),
        () => mounted.current && sequence === playbackSequence.current,
      );
    } catch (error) {
      if (!mounted.current || sequence !== playbackSequence.current) return;
      // A denial is deliberately generic. Explain the preference only when
      // the desktop build and the selected root independently support it.
      // No read or permission request occurs until the user presses Play.
      const explain =
        errorCode(error) === "access_denied" &&
        playbackAccess !== undefined &&
        onOpenPlaybackPreferences !== undefined &&
        (await hasUnexplainedPlaybackAccess(playbackAccess, rootId));
      if (!mounted.current || sequence !== playbackSequence.current) return;
      pendingPlayback.current = null;
      setPlaybackWorkingId(null);
      if (!isPlayableTarget(latestItemsRef.current, item)) {
        setPlaybackNotice({ associationId: item.id, kind: "changed" });
        return;
      }
      if (explain && playbackAccess !== undefined) {
        const first = markPlaybackExplanation(playbackAccess, rootId);
        setAccessNotice({ target: item, kind: first ? "prompt" : "hint" });
        request(
          first
            ? () => permissionHeading.current
            : () => buttonRefs.current.get(`${item.id}:play`) ?? focusHeading(),
          () =>
            mounted.current &&
            sequence === playbackSequence.current &&
            isPlayableTarget(latestItemsRef.current, item),
        );
        return;
      }
      const kind = mintFailureNoticeKind(error);
      // The notice text announces the outcome once (status/alert); the
      // polite announcement region must not repeat it with the label.
      setPlaybackNotice({ associationId: item.id, kind });
      request(
        () => buttonRefs.current.get(`${item.id}:play`) ?? focusHeading(),
        () => mounted.current && sequence === playbackSequence.current,
      );
    }
  };

  const loadCandidates = useCallback(
    async (cursor: string | null, append: boolean): Promise<void> => {
      if (adapter === undefined) {
        setPickerState({ kind: "offline" });
        return;
      }
      const sequence = ++pickerSequence.current;
      if (append) {
        setPickerState((current) =>
          current.kind === "ready"
            ? { ...current, loadingMore: true, loadMoreError: false }
            : current,
        );
      } else {
        setPickerState({ kind: "loading" });
      }
      try {
        const page = await adapter.listCandidates(rootId, cursor);
        if (!mounted.current || sequence !== pickerSequence.current) return;
        setPickerState((current) =>
          append && current.kind === "ready"
            ? {
                kind: "ready",
                page: {
                  items: [...current.page.items, ...page.items],
                  nextCursor: page.nextCursor,
                  hasMore: page.hasMore,
                },
                loadingMore: false,
                loadMoreError: false,
              }
            : {
                kind: "ready",
                page,
                loadingMore: false,
                loadMoreError: false,
              },
        );
      } catch (error) {
        if (!mounted.current || sequence !== pickerSequence.current) return;
        if (append && pickerState.kind === "ready") {
          setPickerState({
            ...pickerState,
            loadingMore: false,
            loadMoreError: true,
          });
        } else {
          setPickerState(
            isOfflineError(error) ? { kind: "offline" } : { kind: "error" },
          );
        }
      }
    },
    [adapter, pickerState, rootId],
  );

  const refreshAfterAction = useCallback(async (): Promise<boolean> => {
    return loadAssociations(true);
  }, [loadAssociations]);

  const recompute = async () => {
    if (adapter === undefined || actionState.kind === "working") return;
    const sequence = ++actionSequence.current;
    const request = prepareFocus();
    setActionError(null);
    setActionState({
      kind: "working",
      associationId: null,
      action: "recompute",
      message: "Checking likely matches...",
    });
    try {
      const summary = await adapter.recomputeAssociations();
      if (!mounted.current || actionSequence.current !== sequence) return;
      const refreshed = await refreshAfterAction();
      if (!mounted.current || actionSequence.current !== sequence) return;
      setActionState({ kind: "idle" });
      if (summary.outcome !== "complete" || !summary.authoritative) {
        setAnnouncement(
          "Likely matches could not complete safely. No association was confirmed automatically.",
        );
      } else if (refreshed) {
        setAnnouncement(
          `Likely matches updated: ${summary.created} new suggestion${summary.created === 1 ? "" : "s"}. Nothing was confirmed automatically.`,
        );
      } else {
        setAnnouncement(
          "Likely matches were checked, but the list could not be refreshed. Reopen the section to review.",
        );
      }
      request(
        () => buttonRefs.current.get("recompute") ?? focusHeading(),
        () => mounted.current && actionSequence.current === sequence,
      );
    } catch (error) {
      if (!mounted.current || actionSequence.current !== sequence) return;
      setActionState({ kind: "idle" });
      setActionError(actionErrorCopy("recompute", error));
      request(
        () => buttonRefs.current.get("recompute") ?? focusHeading(),
        () => mounted.current && actionSequence.current === sequence,
      );
    }
  };

  // Authorized re-observation only (issue #508, A1): re-enumerate exports
  // inside this project's already enabled root through the native service.
  // No filesystem search, no path argument, no association rewrite; the
  // refreshed read model alone decides recovered/still-unavailable copy.
  const checkAgain = async (
    item: ExportAssociationSummary,
    kind: "subject" | "replacement",
  ) => {
    if (adapter === undefined || actionState.kind === "working") return;
    const sequence = ++actionSequence.current;
    const request = prepareFocus();
    const filename = channelLabel(item.exportDisplayFilename);
    const beforeById = new Map(
      latestItemsRef.current.map((entry) => [entry.id, entry] as const),
    );
    setActionError(null);
    setActionState({
      kind: "working",
      associationId: item.id,
      action: "check",
      message: `Checking this folder again for ${filename}...`,
    });
    setAnnouncement(
      `Checking this folder again for ${filename}. Your associations are kept.`,
    );
    try {
      const result = await adapter.enumerateExports(rootId);
      if (!mounted.current || actionSequence.current !== sequence) return;
      const refreshed = await refreshAfterAction();
      if (!mounted.current || actionSequence.current !== sequence) return;
      setActionState({ kind: "idle" });
      const nowItem = latestItemsRef.current.find(
        (entry) => entry.id === item.id,
      );
      const focusAfterCheck = (): HTMLElement | null =>
        buttonRefs.current.get(`${item.id}:check`) ??
        (kind === "replacement"
          ? buttonRefs.current.get(`${item.id}:reconfirm`)
          : item.state === "suggested"
            ? buttonRefs.current.get(`${item.id}:confirm`)
            : buttonRefs.current.get(`${item.id}:remove`)) ??
        focusHeading();
      if (!refreshed) {
        setAnnouncement(
          "The folder was checked again, but the list could not be refreshed. Reopen the section to review the latest state.",
        );
      } else if (nowItem === undefined) {
        setAnnouncement(
          `${filename} could not be confirmed in the refreshed list. Refresh the section to review the latest state.`,
        );
      } else if (
        !result.authoritative &&
        result.outcome !== "denied" &&
        result.outcome !== "root_unavailable"
      ) {
        setAnnouncement(
          `The check could not complete. ${filename} is unchanged in the list. Your associations are kept.`,
        );
      } else if (kind === "replacement") {
        const replacementPresence =
          nowItem?.replacement?.replacementPresence ??
          item.replacement?.replacementPresence ??
          "missing";
        setAnnouncement(
          replacementPresence === "present"
            ? `${filename} replacement is present again. Use Re-confirm replacement when you are ready.`
            : `${filename} replacement is still ${stillPresenceWord(replacementPresence)}. Your associations are kept.`,
        );
      } else {
        const recovered = latestItemsRef.current.filter(
          (entry) =>
            entry.presence === "present" &&
            (beforeById.get(entry.id)?.presence ?? "present") !== "present",
        );
        const actedRecovered = nowItem?.presence === "present";
        const still = stillPresenceWord(nowItem?.presence ?? item.presence);
        const keptCopy =
          item.state === "suggested"
            ? "It stays a suggestion and nothing was confirmed automatically."
            : "Your association and decision are kept.";
        if (actedRecovered && recovered.length <= 1) {
          setAnnouncement(
            `${filename} is present again. Your association is unchanged.`,
          );
        } else if (actedRecovered) {
          const others = recovered.length - 1;
          setAnnouncement(
            `${filename} is present again, along with ${others} other ${others === 1 ? "export" : "exports"}. Your associations are unchanged.`,
          );
        } else if (recovered.length > 0) {
          setAnnouncement(
            `${filename} is still ${still}. ${recovered.length} other ${recovered.length === 1 ? "export is" : "exports are"} present again. ${keptCopy}`,
          );
        } else {
          setAnnouncement(`${filename} is still ${still}. ${keptCopy}`);
        }
      }
      request(
        focusAfterCheck,
        () => mounted.current && actionSequence.current === sequence,
      );
    } catch (error) {
      if (!mounted.current || actionSequence.current !== sequence) return;
      setActionState({ kind: "idle" });
      setActionError(actionErrorCopy("check", error));
      request(
        () => buttonRefs.current.get(`${item.id}:check`) ?? focusHeading(),
        () => mounted.current && actionSequence.current === sequence,
      );
    }
  };

  const runAssociationAction = async (
    item: ExportAssociationSummary,
    action: RowAction,
  ) => {
    if (adapter === undefined || actionState.kind === "working") return;
    const sequence = ++actionSequence.current;
    const request = prepareFocus();
    const filename = channelLabel(item.exportDisplayFilename);
    setActionError(null);
    const workingMessage =
      action === "confirm"
        ? `Confirming ${filename}...`
        : action === "reject"
          ? `Rejecting ${filename}...`
          : action === "remove"
            ? `Removing association for ${filename}...`
            : `Re-confirming replacement ${filename}...`;
    setActionState({
      kind: "working",
      associationId: item.id,
      action,
      message: workingMessage,
    });
    try {
      // Removal also ends an activation whose native session has not yet
      // returned. Its eventual response is revoked by the Play handler.
      if (action === "remove" && pendingPlayback.current?.id === item.id) {
        playbackSequence.current += 1;
        pendingPlayback.current = null;
        setPlaybackWorkingId(null);
      }
      // Removing the playing association ends its session first (A8); the
      // refresh fence below covers every other invalidation path.
      if (action === "remove" && playback?.associationId === item.id) {
        await stopPlayback(playback.session.sessionId);
        if (!mounted.current || actionSequence.current !== sequence) return;
      }
      if (action === "confirm") {
        await adapter.confirmAssociation(item.id, item.fingerprint);
      } else if (action === "reject") {
        await adapter.rejectAssociation(item.id, item.fingerprint);
      } else if (action === "remove") {
        await adapter.removeAssociation(item.id, item.fingerprint);
      } else if (action === "reconfirm") {
        if (item.replacement === null) {
          throw new ExportAssociationsError("conflict");
        }
        await adapter.reconfirmReplacedExport(
          item.id,
          item.fingerprint,
          item.replacement.replacementExportedAudioId,
          item.replacement.replacementFingerprint,
        );
      }
      if (!mounted.current || actionSequence.current !== sequence) return;
      const refreshed = await refreshAfterAction();
      if (!mounted.current || actionSequence.current !== sequence) return;
      setActionState({ kind: "idle" });
      if (!refreshed) {
        setAnnouncement(
          "The decision may have been saved, but the list could not be refreshed. Reopen the section to confirm.",
        );
      } else if (action === "confirm") {
        setAnnouncement(`${filename} confirmed.`);
      } else if (action === "reject") {
        setAnnouncement(
          `${filename} rejected. It will not be suggested again.`,
        );
      } else if (action === "remove") {
        setAnnouncement(
          `Association for ${filename} removed. The audio file was not changed.`,
        );
      } else {
        setAnnouncement(`Replacement for ${filename} re-confirmed.`);
      }
      const fallbackKey =
        action === "confirm" || action === "reject" ? `${item.id}:remove` : "";
      request(
        () =>
          (fallbackKey === "" ? null : buttonRefs.current.get(fallbackKey)) ??
          focusHeading(),
        () => mounted.current && actionSequence.current === sequence,
      );
    } catch (error) {
      if (!mounted.current || actionSequence.current !== sequence) return;
      setActionState({ kind: "idle" });
      setActionError(actionErrorCopy(action, error));
      request(
        () => buttonRefs.current.get(`${item.id}:${action}`) ?? focusHeading(),
        () => mounted.current && actionSequence.current === sequence,
      );
    }
  };

  const openPicker = () => {
    if (pickerOpen) {
      setPickerOpen(false);
      setPickerState({ kind: "closed" });
      setSelectedCandidateId("");
      return;
    }
    setPickerOpen(true);
    setSelectedCandidateId("");
    setActionError(null);
    void loadCandidates(null, false);
  };

  const associateSelected = async (candidate: ExportCandidateSummary) => {
    if (adapter === undefined || actionState.kind === "working") return;
    const sequence = ++actionSequence.current;
    const request = prepareFocus();
    setActionError(null);
    setActionState({
      kind: "working",
      associationId: null,
      action: "manual",
      message: `Associating ${channelLabel(candidate.displayFilename)}...`,
    });
    try {
      await adapter.associateManually(
        projectFileId,
        candidate.exportedAudioId,
        candidate.fingerprint,
      );
      if (!mounted.current || actionSequence.current !== sequence) return;
      setPickerOpen(false);
      setPickerState({ kind: "closed" });
      setSelectedCandidateId("");
      const refreshed = await refreshAfterAction();
      if (!mounted.current || actionSequence.current !== sequence) return;
      setActionState({ kind: "idle" });
      const filename = channelLabel(candidate.displayFilename);
      setAnnouncement(
        refreshed
          ? `${filename} associated manually. This did not play or change the audio file.`
          : "The manual association may have been saved, but the list could not be refreshed. Reopen the section to confirm.",
      );
      request(
        focusHeading,
        () => mounted.current && actionSequence.current === sequence,
      );
    } catch (error) {
      if (!mounted.current || actionSequence.current !== sequence) return;
      setActionState({ kind: "idle" });
      setActionError(actionErrorCopy("manual", error));
      request(
        () => buttonRefs.current.get("manual-associate") ?? focusHeading(),
        () => mounted.current && actionSequence.current === sequence,
      );
    }
  };

  const retry = () => {
    setActionError(null);
    void loadAssociations(false);
  };

  const disabled = actionState.kind === "working";
  const items = state.kind === "ready" ? state.page.items : [];
  const reconfirmationAnchors = actionableReconfirmationIds(
    items,
    state.kind === "ready" && !state.page.hasMore,
  );
  const needsReconfirmation = items.filter((item) =>
    reconfirmationAnchors.has(item.id),
  );
  const confirmed = items.filter(
    (item) => item.state === "confirmed" && item.replacement === null,
  );
  const suggestions = items.filter(
    (item) => item.state === "suggested" && item.replacement === null,
  );
  const historical = items.filter(
    (item) =>
      item.state === "rejected" ||
      (item.replacement !== null && !reconfirmationAnchors.has(item.id)),
  );
  const selectedCandidate =
    pickerState.kind === "ready"
      ? (pickerState.page.items.find(
          (candidate) => candidate.exportedAudioId === selectedCandidateId,
        ) ?? undefined)
      : undefined;
  const selectedCandidateEligible =
    selectedCandidate !== undefined &&
    selectedCandidate.presence === "present" &&
    !disabled;

  return (
    <div
      aria-busy={state.kind === "loading"}
      className="export-associations"
      data-association-state={state.kind === "ready" ? "populated" : state.kind}
    >
      <p aria-live="polite" className="library-visually-hidden" role="status">
        {announcement}
      </p>
      <ReadingGuide title="Local links · original audio unchanged">
        <p>
          Association records are saved locally for{" "}
          <bdi>{channelLabel(projectDisplayFilename)}</bdi>. Fruitboard never
          modifies, moves, renames, copies, or deletes audio files.
        </p>
        <p>
          You confirm each suggestion. Confirmed exports play only when you
          press Play.
        </p>
      </ReadingGuide>
      <p aria-atomic="true" aria-live="polite" role="status">
        {state.kind === "loading"
          ? "Loading export associations..."
          : state.kind === "offline"
            ? "Export associations are offline or unavailable in this build. Saved decisions were not changed."
            : actionState.kind === "working"
              ? actionState.message
              : ""}
      </p>
      <p aria-atomic="true" className="library-inline-error" role="alert">
        {actionError ??
          (state.kind === "error"
            ? "Export associations could not be read. Try again."
            : state.kind === "ready" && state.refreshError
              ? "The latest export association list could not be refreshed. Previously loaded decisions remain visible."
              : "")}
      </p>

      {state.kind === "offline" && (
        <div className="export-associations__state">
          <button
            className="library-button library-button--secondary"
            onClick={retry}
            type="button"
          >
            Try again
          </button>
        </div>
      )}

      {state.kind === "error" && (
        <div className="export-associations__state">
          <button
            className="library-button library-button--secondary"
            onClick={retry}
            type="button"
          >
            Try again
          </button>
        </div>
      )}

      {state.kind === "ready" && (
        <>
          <div className="export-associations__toolbar">
            <button
              aria-label="Find likely matches"
              className="library-button library-button--secondary"
              disabled={disabled}
              onClick={() => void recompute()}
              ref={(button) => {
                if (button === null) buttonRefs.current.delete("recompute");
                else buttonRefs.current.set("recompute", button);
              }}
              type="button"
            >
              Find likely matches
            </button>
            <span className="export-associations__count">
              {items.length}{" "}
              {items.length === 1 ? "association" : "associations"} loaded
            </span>
          </div>

          {/* Changed/unavailable notices also render here when the target
              card left the Confirmed group (re-confirmation, history). */}
          <PlaybackNoticeText
            notice={
              playbackNotice !== null &&
              !confirmed.some(
                (item) => item.id === playbackNotice.associationId,
              )
                ? playbackNotice
                : null
            }
          />

          {items.length === 0 && (
            <div
              className="export-associations__state"
              data-association-state="empty"
            >
              <p>No export associations yet</p>
              <p>
                Use Find likely matches to review suggestions, or associate an
                already-enumerated export manually.
              </p>
            </div>
          )}

          {needsReconfirmation.length > 0 && (
            <section
              aria-labelledby="export-reconfirmation-title"
              className="export-associations__group export-associations__group--warning"
            >
              <h3 id="export-reconfirmation-title">
                Replacement re-confirmation required
              </h3>
              <ul className="export-associations__list">
                {needsReconfirmation.map((item) => (
                  <ReconfirmationCard
                    buttonReferences={buttonRefs}
                    disabled={disabled}
                    item={item}
                    key={item.id}
                    onCheck={(entry) => void checkAgain(entry, "replacement")}
                    onReconfirm={(entry) =>
                      void runAssociationAction(entry, "reconfirm")
                    }
                  />
                ))}
              </ul>
            </section>
          )}

          {suggestions.length > 0 && (
            <section
              aria-labelledby="export-suggestions-title"
              className="export-associations__group"
            >
              <h3 id="export-suggestions-title">
                Likely matches ({suggestions.length})
              </h3>
              <ul className="export-associations__list">
                {suggestions.map((item) => (
                  <SuggestionCard
                    buttonReferences={buttonRefs}
                    disabled={disabled}
                    item={item}
                    key={item.id}
                    onCheck={(entry) => void checkAgain(entry, "subject")}
                    onConfirm={(entry) =>
                      void runAssociationAction(entry, "confirm")
                    }
                    onReject={(entry) =>
                      void runAssociationAction(entry, "reject")
                    }
                  />
                ))}
              </ul>
            </section>
          )}

          {confirmed.length > 0 && (
            <section
              aria-labelledby="export-confirmed-title"
              className="export-associations__group"
            >
              <h3 id="export-confirmed-title">
                Confirmed ({confirmed.length})
              </h3>
              <ul className="export-associations__list">
                {confirmed.map((item) => (
                  <li className="export-associations__card" key={item.id}>
                    <div className="export-associations__card-heading">
                      <bdi className="export-associations__name">
                        {channelLabel(item.exportDisplayFilename)}
                      </bdi>
                      <span className="export-associations__badge export-associations__badge--confirmed">
                        {gateCopy(item)}
                      </span>
                    </div>
                    <p className="export-associations__meta">
                      {provenanceText(item) ?? "Confirmed"} | Origin:{" "}
                      {originLabel(item.origin)}
                    </p>
                    <p className="export-associations__meta">
                      {presenceMetaText(item)}
                    </p>
                    {confirmedPresenceNote(item.presence) !== null && (
                      <p className="export-associations__note">
                        {confirmedPresenceNote(item.presence)}
                      </p>
                    )}
                    <p className="export-associations__note">
                      Removing this association deletes only the association
                      record. The audio file is not changed or deleted.
                    </p>
                    {item.playbackGate === "confirmed_current" &&
                      (playback?.associationId === item.id ? (
                        <ExportPlaybackPlayer
                          onPlayerStatus={handlePlayerStatus}
                          onStopPlayback={handlePlayerStop}
                          onTerminalPlayback={handlePlayerTerminal}
                          session={playback.session}
                          target={playback.target}
                        />
                      ) : (
                        <>
                          <p className="export-associations__meta">
                            Player target:{" "}
                            <bdi>
                              {channelLabel(item.exportDisplayFilename)}
                            </bdi>{" "}
                            for project{" "}
                            <bdi>
                              {channelLabel(item.projectDisplayFilename)}
                            </bdi>{" "}
                            | Confirmed
                          </p>
                          <button
                            aria-label={`Play export ${channelLabel(item.exportDisplayFilename)}`}
                            className="library-button library-button--secondary"
                            disabled={disabled || playbackWorkingId !== null}
                            onClick={() => void playExport(item)}
                            ref={(button) => {
                              const key = `${item.id}:play`;
                              if (button === null)
                                buttonRefs.current.delete(key);
                              else buttonRefs.current.set(key, button);
                            }}
                            type="button"
                          >
                            {playbackWorkingId === item.id
                              ? "Preparing playback..."
                              : "Play export"}
                          </button>
                          {playbackWorkingId === item.id && (
                            <button
                              aria-label={`Cancel playback of ${channelLabel(item.exportDisplayFilename)}`}
                              className="library-button library-button--secondary"
                              onClick={(event) =>
                                cancelPendingPlayback(
                                  item.id,
                                  event.currentTarget,
                                )
                              }
                              type="button"
                            >
                              Cancel playback
                            </button>
                          )}
                        </>
                      ))}
                    <PlaybackNoticeText
                      notice={
                        playbackNotice?.associationId === item.id
                          ? playbackNotice
                          : null
                      }
                    />
                    {accessNotice?.target.id === item.id &&
                      isPlayableTarget(items, accessNotice.target) &&
                      (accessNotice.kind === "prompt" ? (
                        <section
                          aria-labelledby={permissionTitleId}
                          className="export-associations__replacement"
                        >
                          <h4
                            id={permissionTitleId}
                            ref={permissionHeading}
                            tabIndex={-1}
                          >
                            Enable audio playback
                          </h4>
                          <p>
                            Playback was denied. Check Allow audio playback in
                            Preferences for the folder containing the exported
                            audio. Enabling it lets Fruitboard read audio files
                            in that folder for playback. You can turn it off in
                            Preferences at any time to stop playback. Export
                            associations and history are kept.
                          </p>
                          {pickerOpen && (
                            <p id={permissionDraftHintId}>
                              Finish or close the manual association before
                              opening Preferences.
                            </p>
                          )}
                          <div className="export-associations__actions">
                            <button
                              aria-describedby={
                                pickerOpen ? permissionDraftHintId : undefined
                              }
                              className="library-button library-button--secondary"
                              disabled={pickerOpen}
                              onClick={() => {
                                if (pickerOpen) return;
                                setAccessNotice(null);
                                onOpenPlaybackPreferences?.();
                              }}
                              type="button"
                            >
                              Open preferences
                            </button>
                            <button
                              className="library-button library-button--secondary"
                              onClick={() => {
                                const request = prepareFocus();
                                setAccessNotice({
                                  target: accessNotice.target,
                                  kind: "hint",
                                });
                                request(
                                  () =>
                                    buttonRefs.current.get(`${item.id}:play`) ??
                                    focusHeading(),
                                  () => mounted.current,
                                );
                              }}
                              type="button"
                            >
                              Not now
                            </button>
                          </div>
                        </section>
                      ) : (
                        <p className="export-associations__note" role="status">
                          {PLAYBACK_ACCESS_HINT}
                        </p>
                      ))}
                    {item.presence !== "present" && (
                      <button
                        aria-label={`Check again for ${channelLabel(item.exportDisplayFilename)} in this folder`}
                        className="library-button library-button--secondary"
                        disabled={disabled}
                        onClick={() => void checkAgain(item, "subject")}
                        ref={(button) => {
                          const key = `${item.id}:check`;
                          if (button === null) buttonRefs.current.delete(key);
                          else buttonRefs.current.set(key, button);
                        }}
                        type="button"
                      >
                        Check again
                      </button>
                    )}
                    <button
                      aria-label={`Remove association ${channelLabel(item.exportDisplayFilename)}`}
                      className="library-button library-button--secondary"
                      disabled={disabled}
                      onClick={() => void runAssociationAction(item, "remove")}
                      ref={(button) => {
                        const key = `${item.id}:remove`;
                        if (button === null) buttonRefs.current.delete(key);
                        else buttonRefs.current.set(key, button);
                      }}
                      type="button"
                    >
                      Remove association
                    </button>
                  </li>
                ))}
              </ul>
            </section>
          )}

          <section
            aria-labelledby={manualTitleId}
            className="export-associations__group"
          >
            <h3 id={manualTitleId}>Manual association</h3>
            <p className="export-associations__note">
              Associate an already-enumerated export candidate inside this
              project folder. There is no path entry, folder browser, directory
              search, or external-folder selection here.
            </p>
            <button
              aria-controls={pickerOpen ? pickerId : undefined}
              aria-expanded={pickerOpen}
              aria-label={
                pickerOpen
                  ? "Close manual association"
                  : "Associate an export manually"
              }
              className="library-button library-button--secondary"
              disabled={disabled}
              onClick={openPicker}
              type="button"
            >
              {pickerOpen
                ? "Close manual association"
                : "Associate an export manually"}
            </button>
            {pickerOpen && (
              <div
                className="export-associations__picker"
                data-candidate-state={pickerState.kind}
                id={pickerId}
              >
                <p aria-atomic="true" aria-live="polite" role="status">
                  {pickerState.kind === "loading"
                    ? "Loading export candidates..."
                    : pickerState.kind === "offline"
                      ? "Export candidates are offline or unavailable in this build. Saved decisions were not changed."
                      : pickerState.kind === "ready" && pickerState.loadingMore
                        ? "Loading more candidates..."
                        : ""}
                </p>
                <p
                  aria-atomic="true"
                  className="library-inline-error"
                  role="alert"
                >
                  {pickerState.kind === "error"
                    ? "Export candidates could not be read. Try again."
                    : pickerState.kind === "ready" && pickerState.loadMoreError
                      ? "More export candidates could not be loaded. Try again."
                      : ""}
                </p>
                {pickerState.kind === "offline" && (
                  <div>
                    <button
                      className="library-button library-button--secondary"
                      onClick={() => void loadCandidates(null, false)}
                      type="button"
                    >
                      Try again loading export candidates
                    </button>
                  </div>
                )}
                {pickerState.kind === "error" && (
                  <div>
                    <button
                      className="library-button library-button--secondary"
                      onClick={() => void loadCandidates(null, false)}
                      type="button"
                    >
                      Try again loading export candidates
                    </button>
                  </div>
                )}
                {pickerState.kind === "ready" &&
                  pickerState.page.items.length === 0 && (
                    <p>
                      No export candidates were found in this project folder.
                      Scan the folder to discover WAV, MP3, or FLAC exports
                      before associating one.
                    </p>
                  )}
                {pickerState.kind === "ready" &&
                  pickerState.page.items.length > 0 && (
                    <>
                      <label
                        className="export-associations__field"
                        htmlFor={candidateSelectId}
                      >
                        <span>Export candidate</span>
                        <Choice
                          id={candidateSelectId}
                          onValueChange={(choice) =>
                            setSelectedCandidateId(choice)
                          }
                          ref={selectRef}
                          value={selectedCandidateId}
                        >
                          <option value="">Choose an export...</option>
                          {pickerState.page.items.map((candidate) => (
                            <option
                              disabled={candidate.presence !== "present"}
                              key={candidate.exportedAudioId}
                              value={candidate.exportedAudioId}
                            >
                              {channelLabel(candidate.displayFilename)} |{" "}
                              {formatLabel(candidate.format)} |{" "}
                              {presenceLabel(candidate.presence)}
                              {candidate.ambiguousHardlink
                                ? " | multiple hard links flagged"
                                : ""}
                            </option>
                          ))}
                        </Choice>
                      </label>
                      {selectedCandidate !== undefined && (
                        <p className="export-associations__meta">
                          {formatLabel(selectedCandidate.format)} |{" "}
                          {formatBytes(selectedCandidate.byteSize)} |{" "}
                          {presenceLabel(selectedCandidate.presence)}
                          {selectedCandidate.ambiguousHardlink
                            ? " | Multiple hard links flagged; playback needs separate review."
                            : ""}
                        </p>
                      )}
                      <div className="export-associations__actions">
                        <button
                          aria-label="Associate selected export"
                          className="library-button library-button--primary"
                          disabled={!selectedCandidateEligible}
                          onClick={() => {
                            if (selectedCandidate !== undefined) {
                              void associateSelected(selectedCandidate);
                            }
                          }}
                          ref={(button) => {
                            if (button === null)
                              buttonRefs.current.delete("manual-associate");
                            else
                              buttonRefs.current.set(
                                "manual-associate",
                                button,
                              );
                          }}
                          type="button"
                        >
                          Associate selected export
                        </button>
                        <button
                          aria-label="Cancel manual association"
                          className="library-button library-button--secondary"
                          onClick={() => {
                            setPickerOpen(false);
                            setPickerState({ kind: "closed" });
                            setSelectedCandidateId("");
                          }}
                          type="button"
                        >
                          Cancel
                        </button>
                      </div>
                      {selectedCandidate !== undefined &&
                        selectedCandidate.presence !== "present" && (
                          <p className="export-associations__note">
                            Only present exports can be associated manually.
                          </p>
                        )}
                      {pickerState.page.hasMore && (
                        <button
                          className="library-button library-button--secondary"
                          disabled={pickerState.loadingMore || disabled}
                          onClick={() =>
                            void loadCandidates(
                              pickerState.page.nextCursor,
                              true,
                            )
                          }
                          type="button"
                        >
                          {pickerState.loadingMore
                            ? "Loading more candidates..."
                            : "Load more candidates"}
                        </button>
                      )}
                      <p className="export-associations__note">
                        Selecting and associating records your explicit manual
                        decision only. It does not play, move, rename, copy, or
                        delete the audio file. Names cannot reliably identify
                        stems or samples; review the file before associating.
                      </p>
                    </>
                  )}
              </div>
            )}
          </section>

          {historical.length > 0 && (
            <section
              aria-labelledby="export-history-title"
              className="export-associations__group export-associations__group--muted"
            >
              <h3 id="export-history-title">
                Rejected and historical associations ({historical.length})
              </h3>
              <ul className="export-associations__list">
                {historical.map((item) => (
                  <HistoricalCard
                    buttonReferences={buttonRefs}
                    disabled={disabled}
                    item={item}
                    key={item.id}
                    onRemove={(entry) =>
                      void runAssociationAction(entry, "remove")
                    }
                  />
                ))}
              </ul>
            </section>
          )}

          {state.page.hasMore && (
            <button
              className="library-button library-button--secondary"
              disabled={state.refreshing || disabled}
              onClick={() => void loadMoreAssociations()}
              type="button"
            >
              {state.refreshing
                ? "Loading more associations..."
                : "Load more associations"}
            </button>
          )}
        </>
      )}
    </div>
  );
}

function PlaybackNoticeText({
  notice,
}: {
  readonly notice: PlaybackNotice | null;
}) {
  return (
    <>
      <p aria-atomic="true" role="status">
        {notice?.kind === "finished" ? PLAYBACK_NOTICE_COPY.finished : ""}
      </p>
      <p aria-atomic="true" className="library-inline-error" role="alert">
        {notice !== null && notice.kind !== "finished"
          ? PLAYBACK_NOTICE_COPY[notice.kind]
          : ""}
      </p>
    </>
  );
}

function EvidenceBlock({ item }: { readonly item: ExportAssociationSummary }) {
  const suggestion = item.suggestion;
  if (suggestion === null) return null;
  const evidence = suggestion.evidence;
  const clauses = evidence.clauses.map((clause) => (
    <li key={`${clause.code}:${clause.weight}`}>
      {EVIDENCE_LABELS[clause.code]} ({clause.weight > 0 ? "+" : ""}
      {clause.weight})
    </li>
  ));
  return (
    <div className="export-associations__evidence">
      <p className="export-associations__meta">
        Rule version: <bdi>{channelLabel(evidence.ruleVersion)}</bdi> |{" "}
        {gateCopy(item)}
      </p>
      <ul aria-label="Suggestion evidence">{clauses}</ul>
      {evidence.nameClassification ===
        "stem_or_sample_like_name_heuristic_unreviewed" && (
        <p className="export-associations__note">
          Name heuristic: looks like a stem or sample, but names cannot reliably
          classify files. Review before confirming.
        </p>
      )}
      {evidence.ambiguity !== "unique" && (
        <p className="export-associations__note">
          Ambiguous match: several candidates or projects share similar
          evidence.
        </p>
      )}
      <p className="export-associations__meta">
        Evidence summary: {evidenceSummary(evidence)}
      </p>
    </div>
  );
}

function SuggestionCard({
  item,
  disabled,
  onCheck,
  onConfirm,
  onReject,
  buttonReferences,
}: {
  readonly item: ExportAssociationSummary;
  readonly disabled: boolean;
  readonly onCheck: (item: ExportAssociationSummary) => void;
  readonly onConfirm: (item: ExportAssociationSummary) => void;
  readonly onReject: (item: ExportAssociationSummary) => void;
  readonly buttonReferences: MutableRefObject<Map<string, HTMLButtonElement>>;
}) {
  const filename = channelLabel(item.exportDisplayFilename);
  return (
    <li className="export-associations__card">
      <div className="export-associations__card-heading">
        <bdi className="export-associations__name">{filename}</bdi>
        <span className="export-associations__badge export-associations__badge--likely">
          Likely match
        </span>
      </div>
      <p className="export-associations__meta">
        Project: <bdi>{channelLabel(item.projectDisplayFilename)}</bdi> |{" "}
        {presenceLabel(item.presence)}
        {item.retired ? " | historical file" : ""}
      </p>
      <EvidenceBlock item={item} />
      <div className="export-associations__actions">
        {item.presence !== "present" && !item.retired && (
          <button
            aria-label={`Check again for ${filename} in this folder`}
            className="library-button library-button--secondary"
            disabled={disabled}
            onClick={() => onCheck(item)}
            ref={(button) => {
              const key = `${item.id}:check`;
              if (button === null) buttonReferences.current.delete(key);
              else buttonReferences.current.set(key, button);
            }}
            type="button"
          >
            Check again
          </button>
        )}
        <button
          aria-label={`Confirm association ${filename}`}
          className="library-button library-button--primary"
          disabled={disabled || item.retired || item.presence !== "present"}
          onClick={() => onConfirm(item)}
          ref={(button) => {
            const key = `${item.id}:confirm`;
            if (button === null) buttonReferences.current.delete(key);
            else buttonReferences.current.set(key, button);
          }}
          type="button"
        >
          Confirm association
        </button>
        <button
          aria-label={`Reject association ${filename}`}
          className="library-button library-button--secondary"
          disabled={disabled}
          onClick={() => onReject(item)}
          ref={(button) => {
            const key = `${item.id}:reject`;
            if (button === null) buttonReferences.current.delete(key);
            else buttonReferences.current.set(key, button);
          }}
          type="button"
        >
          Reject association
        </button>
      </div>
      {suggestionPresenceNote(item) !== null && (
        <p className="export-associations__note">
          {suggestionPresenceNote(item)}
        </p>
      )}
    </li>
  );
}

function ReplacementDetails({
  item,
}: {
  readonly item: ExportAssociationSummary;
}) {
  const replacement = item.replacement;
  if (replacement === null) return null;
  return (
    <div className="export-associations__replacement">
      <p className="export-associations__meta">
        {replacement.identityChanged
          ? "File identity changed"
          : "File fingerprint changed (same file identity)"}{" "}
        at {formatUtc(replacement.detectedAtMs)}.
      </p>
      <dl className="export-associations__fingerprints">
        <div>
          <dt>Previous fingerprint</dt>
          <dd>
            <code>{replacement.previousFingerprint}</code>
          </dd>
        </div>
        <div>
          <dt>Replacement fingerprint</dt>
          <dd>
            <code>{replacement.replacementFingerprint}</code>
          </dd>
        </div>
      </dl>
      <p className="export-associations__meta">
        Replacement file:{" "}
        <bdi>{channelLabel(replacement.replacementDisplayFilename)}</bdi> |{" "}
        {formatLabel(replacement.replacementFormat)} |{" "}
        {presenceLabel(replacement.replacementPresence)}
        {replacement.replacementRetired ? " | later replaced again" : ""}
        {replacement.replacementAmbiguousHardlink
          ? " | multiple hard links flagged"
          : ""}
      </p>
    </div>
  );
}

function ReconfirmationCard({
  item,
  disabled,
  onCheck,
  onReconfirm,
  buttonReferences,
}: {
  readonly item: ExportAssociationSummary;
  readonly disabled: boolean;
  readonly onCheck: (item: ExportAssociationSummary) => void;
  readonly onReconfirm: (item: ExportAssociationSummary) => void;
  readonly buttonReferences: MutableRefObject<Map<string, HTMLButtonElement>>;
}) {
  const replacement = item.replacement;
  if (replacement === null) return null;
  const filename = channelLabel(item.exportDisplayFilename);
  const canReconfirm =
    !disabled &&
    replacement.replacementPresence === "present" &&
    !replacement.replacementRetired &&
    replacement.reconfirmedByAssociationId === null;
  return (
    <li className="export-associations__card export-associations__card--warning">
      <div className="export-associations__card-heading">
        <bdi className="export-associations__name">{filename}</bdi>
        <span className="export-associations__badge export-associations__badge--warning">
          Re-confirmation required
        </span>
      </div>
      <p className="export-associations__meta">
        {provenanceText(item) ?? "Confirmed historical association"} | Origin:{" "}
        {originLabel(item.origin)}
      </p>
      <ReplacementDetails item={item} />
      <p className="export-associations__note">
        The old association and manual decision stay in history. Replay is not
        authorized for the replacement until you explicitly re-confirm its
        changed identity/fingerprint.
      </p>
      {replacement.reconfirmedByAssociationId === null &&
        replacement.replacementPresence !== "present" && (
          <button
            aria-label={`Check again for ${filename} in this folder`}
            className="library-button library-button--secondary"
            disabled={disabled}
            onClick={() => onCheck(item)}
            ref={(button) => {
              const key = `${item.id}:check`;
              if (button === null) buttonReferences.current.delete(key);
              else buttonReferences.current.set(key, button);
            }}
            type="button"
          >
            Check again
          </button>
        )}
      {replacement.reconfirmedByAssociationId === null ? (
        <button
          aria-label={`Re-confirm replacement ${filename}`}
          className="library-button library-button--primary"
          disabled={!canReconfirm}
          onClick={() => onReconfirm(item)}
          ref={(button) => {
            const key = `${item.id}:reconfirm`;
            if (button === null) buttonReferences.current.delete(key);
            else buttonReferences.current.set(key, button);
          }}
          type="button"
        >
          Re-confirm replacement
        </button>
      ) : (
        <p className="export-associations__note">
          Replacement was already re-confirmed in a newer association. This
          historical decision is kept.
        </p>
      )}
      {!canReconfirm && replacement.reconfirmedByAssociationId === null && (
        <p className="export-associations__note">
          The replacement file is unavailable, so it cannot be re-confirmed
          right now.
        </p>
      )}
    </li>
  );
}

function HistoricalCard({
  item,
  disabled,
  onRemove,
  buttonReferences,
}: {
  readonly item: ExportAssociationSummary;
  readonly disabled: boolean;
  readonly onRemove: (item: ExportAssociationSummary) => void;
  readonly buttonReferences: MutableRefObject<Map<string, HTMLButtonElement>>;
}) {
  const filename = channelLabel(item.exportDisplayFilename);
  const replacement = item.replacement;
  return (
    <li className="export-associations__card export-associations__card--muted">
      <div className="export-associations__card-heading">
        <bdi className="export-associations__name">{filename}</bdi>
        <span className="export-associations__badge">
          {item.state === "rejected"
            ? "Rejected - not suggested again"
            : item.state === "confirmed"
              ? "Historical confirmed association"
              : "Historical suggested association"}
        </span>
      </div>
      <p className="export-associations__meta">
        {provenanceText(item) ?? "No manual decision"} | Origin:{" "}
        {originLabel(item.origin)}
        {item.replacesAssociationId === null
          ? ""
          : ` | Replaces association ${item.replacesAssociationId}`}
      </p>
      {replacement !== null && (
        <>
          <ReplacementDetails item={item} />
          {replacement.reconfirmedByAssociationId !== null && (
            <p className="export-associations__note">
              Replacement re-confirmed in association{" "}
              {replacement.reconfirmedByAssociationId}. Historical rows are
              kept.
            </p>
          )}
        </>
      )}
      <p className="export-associations__note">
        Removing this row deletes only the association record. The audio file is
        not changed or deleted.
      </p>
      <button
        aria-label={`Remove association ${filename}`}
        className="library-button library-button--secondary"
        disabled={disabled}
        onClick={() => onRemove(item)}
        ref={(button) => {
          const key = `${item.id}:remove`;
          if (button === null) buttonReferences.current.delete(key);
          else buttonReferences.current.set(key, button);
        }}
        type="button"
      >
        Remove association
      </button>
    </li>
  );
}
