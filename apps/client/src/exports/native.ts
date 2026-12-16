import { NATIVE_COMMAND_SCHEMA_VERSION } from "../platform/contracts";
import {
  EXPORT_ASSOCIATION_PAGE_SIZE,
  EXPORT_CANDIDATE_PAGE_SIZE,
  ExportAssociationsError,
  parseEnumerateExportsResult,
  parseExportAssociationApplySummary,
  parseExportAssociationResponse,
  parseListAssociationsResponse,
  parseListCandidatesResponse,
  parsePlaybackSessionResponse,
  parsePlaybackSessionStopResponse,
  parseRemovedExportAssociationResponse,
  unwrapExportEnvelope,
  type EnumerateExportsResult,
  type ExportAssociationApplySummary,
  type ExportAssociationPage,
  type ExportAssociationSummary,
  type ExportAssociationsAdapter,
  type ExportCandidatePage,
  type PlaybackSession,
  type PlaybackSessionStop,
} from "./contracts";

export const ENUMERATE_EXPORTS_COMMAND = "enumerate_exports";
export const LIST_EXPORT_ASSOCIATIONS_COMMAND = "list_export_associations";
export const LIST_EXPORT_CANDIDATES_COMMAND = "list_export_candidates";
export const RECOMPUTE_EXPORT_ASSOCIATIONS_COMMAND =
  "recompute_export_associations";
export const CONFIRM_EXPORT_ASSOCIATION_COMMAND = "confirm_export_association";
export const REJECT_EXPORT_ASSOCIATION_COMMAND = "reject_export_association";
export const ASSOCIATE_EXPORT_MANUALLY_COMMAND = "associate_export_manually";
export const RECONFIRM_REPLACED_EXPORT_COMMAND = "reconfirm_replaced_export";
export const REMOVE_EXPORT_ASSOCIATION_COMMAND = "remove_export_association";
export const CREATE_EXPORT_PLAYBACK_SESSION_COMMAND =
  "create_export_playback_session";
export const STOP_EXPORT_PLAYBACK_SESSION_COMMAND =
  "stop_export_playback_session";

export type ExportInvoke = (
  command: string,
  arguments_: Record<string, unknown>,
) => Promise<unknown>;

const fingerprintPattern = /^[0-9a-f]{64}$/;
const opaqueIdPattern = /^[A-Za-z0-9_-]{1,128}$/;

function requireOpaqueId(value: string): string {
  if (!opaqueIdPattern.test(value)) {
    throw new ExportAssociationsError("invalid_request");
  }
  return value;
}

function requireFingerprint(value: string): string {
  if (!fingerprintPattern.test(value)) {
    throw new ExportAssociationsError("invalid_request");
  }
  return value;
}

export const createEnumerateExportsArguments = (rootId: string) =>
  Object.freeze({
    request: Object.freeze({
      schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
      rootId: requireOpaqueId(rootId),
    }),
  });

export const createListExportAssociationsArguments = (
  projectFileId: string,
  cursor: string | null,
  pageSize: number = EXPORT_ASSOCIATION_PAGE_SIZE,
) =>
  Object.freeze({
    request: Object.freeze({
      schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
      projectFileId: requireOpaqueId(projectFileId),
      pageSize,
      ...(cursor === null ? {} : { cursor }),
    }),
  });

export const createListExportCandidatesArguments = (
  rootId: string,
  cursor: string | null,
  pageSize: number = EXPORT_CANDIDATE_PAGE_SIZE,
) =>
  Object.freeze({
    request: Object.freeze({
      schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
      rootId: requireOpaqueId(rootId),
      pageSize,
      ...(cursor === null ? {} : { cursor }),
    }),
  });

export const createRecomputeExportAssociationsArguments = () =>
  Object.freeze({
    request: Object.freeze({ schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION }),
  });

export const createExportAssociationDecisionArguments = (
  associationId: string,
  expectedFingerprint: string,
) =>
  Object.freeze({
    request: Object.freeze({
      schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
      associationId: requireOpaqueId(associationId),
      expectedFingerprint: requireFingerprint(expectedFingerprint),
    }),
  });

export const createAssociateExportManuallyArguments = (
  projectFileId: string,
  exportedAudioId: string,
  expectedFingerprint: string,
) =>
  Object.freeze({
    request: Object.freeze({
      schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
      projectFileId: requireOpaqueId(projectFileId),
      exportedAudioId: requireOpaqueId(exportedAudioId),
      expectedFingerprint: requireFingerprint(expectedFingerprint),
    }),
  });

export const createReconfirmReplacedExportArguments = (
  associationId: string,
  expectedAssociationFingerprint: string,
  replacementExportedAudioId: string,
  expectedReplacementFingerprint: string,
) =>
  Object.freeze({
    request: Object.freeze({
      schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
      associationId: requireOpaqueId(associationId),
      expectedAssociationFingerprint: requireFingerprint(
        expectedAssociationFingerprint,
      ),
      replacementExportedAudioId: requireOpaqueId(replacementExportedAudioId),
      expectedReplacementFingerprint: requireFingerprint(
        expectedReplacementFingerprint,
      ),
    }),
  });

export const createStopExportPlaybackSessionArguments = (sessionId: string) =>
  Object.freeze({
    request: Object.freeze({
      schemaVersion: NATIVE_COMMAND_SCHEMA_VERSION,
      sessionId: requireOpaqueId(sessionId),
    }),
  });

export function createNativeExportAssociationsAdapter(
  invokeCommand: ExportInvoke,
): ExportAssociationsAdapter {
  const execute = async <Result>(
    command: string,
    arguments_: Record<string, unknown>,
    parseData: (data: unknown) => Result,
  ): Promise<Result> => {
    try {
      return unwrapExportEnvelope(
        await invokeCommand(command, arguments_),
        parseData,
      );
    } catch (error) {
      if (error instanceof ExportAssociationsError) throw error;
      throw new ExportAssociationsError("unavailable");
    }
  };

  return {
    async enumerateExports(rootId: string): Promise<EnumerateExportsResult> {
      return execute(
        ENUMERATE_EXPORTS_COMMAND,
        createEnumerateExportsArguments(rootId),
        (data) => parseEnumerateExportsResult(rootId, data),
      );
    },
    async listProjectAssociations(
      projectFileId,
      cursor,
    ): Promise<ExportAssociationPage> {
      return execute(
        LIST_EXPORT_ASSOCIATIONS_COMMAND,
        createListExportAssociationsArguments(projectFileId, cursor),
        parseListAssociationsResponse,
      );
    },
    async listCandidates(rootId, cursor): Promise<ExportCandidatePage> {
      return execute(
        LIST_EXPORT_CANDIDATES_COMMAND,
        createListExportCandidatesArguments(rootId, cursor),
        (data) => parseListCandidatesResponse(rootId, data),
      );
    },
    async recomputeAssociations(): Promise<ExportAssociationApplySummary> {
      return execute(
        RECOMPUTE_EXPORT_ASSOCIATIONS_COMMAND,
        createRecomputeExportAssociationsArguments(),
        parseExportAssociationApplySummary,
      );
    },
    async confirmAssociation(
      associationId,
      expectedFingerprint,
    ): Promise<ExportAssociationSummary> {
      return execute(
        CONFIRM_EXPORT_ASSOCIATION_COMMAND,
        createExportAssociationDecisionArguments(
          associationId,
          expectedFingerprint,
        ),
        parseExportAssociationResponse,
      );
    },
    async rejectAssociation(
      associationId,
      expectedFingerprint,
    ): Promise<ExportAssociationSummary> {
      return execute(
        REJECT_EXPORT_ASSOCIATION_COMMAND,
        createExportAssociationDecisionArguments(
          associationId,
          expectedFingerprint,
        ),
        parseExportAssociationResponse,
      );
    },
    async associateManually(
      projectFileId,
      exportedAudioId,
      expectedFingerprint,
    ): Promise<ExportAssociationSummary> {
      return execute(
        ASSOCIATE_EXPORT_MANUALLY_COMMAND,
        createAssociateExportManuallyArguments(
          projectFileId,
          exportedAudioId,
          expectedFingerprint,
        ),
        parseExportAssociationResponse,
      );
    },
    async reconfirmReplacedExport(
      associationId,
      expectedAssociationFingerprint,
      replacementExportedAudioId,
      expectedReplacementFingerprint,
    ): Promise<ExportAssociationSummary> {
      return execute(
        RECONFIRM_REPLACED_EXPORT_COMMAND,
        createReconfirmReplacedExportArguments(
          associationId,
          expectedAssociationFingerprint,
          replacementExportedAudioId,
          expectedReplacementFingerprint,
        ),
        parseExportAssociationResponse,
      );
    },
    async removeAssociation(
      associationId,
      expectedFingerprint,
    ): Promise<string> {
      return execute(
        REMOVE_EXPORT_ASSOCIATION_COMMAND,
        createExportAssociationDecisionArguments(
          associationId,
          expectedFingerprint,
        ),
        (data) => parseRemovedExportAssociationResponse(associationId, data),
      );
    },
    async createPlaybackSession(
      associationId,
      expectedFingerprint,
    ): Promise<PlaybackSession> {
      return execute(
        CREATE_EXPORT_PLAYBACK_SESSION_COMMAND,
        createExportAssociationDecisionArguments(
          associationId,
          expectedFingerprint,
        ),
        parsePlaybackSessionResponse,
      );
    },
    async stopPlaybackSession(sessionId: string): Promise<PlaybackSessionStop> {
      return execute(
        STOP_EXPORT_PLAYBACK_SESSION_COMMAND,
        createStopExportPlaybackSessionArguments(sessionId),
        (data) => parsePlaybackSessionStopResponse(sessionId, data),
      );
    },
  };
}
