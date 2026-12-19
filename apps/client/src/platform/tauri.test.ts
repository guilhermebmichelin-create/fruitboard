import { describe, expect, it, vi } from "vitest";
import {
  CREATE_BACKUP_NOW_ARGUMENTS,
  CREATE_BACKUP_NOW_COMMAND,
  createSetStartupViewArguments,
  createTauriPlatform,
  GET_APP_HEALTH_ARGUMENTS,
  GET_APP_HEALTH_COMMAND,
  GET_STARTUP_VIEW_ARGUMENTS,
  GET_STARTUP_VIEW_COMMAND,
  SET_STARTUP_VIEW_COMMAND,
} from "./tauri";

const correlationId = "correlation_00000000000000000000000000000001";

describe("createTauriPlatform", () => {
  it("invokes only the typed health command", async () => {
    const invokeCommand = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: {
        status: "ok",
        runtime: "desktop",
        version: "0.1.0",
      },
    });
    const platform = createTauriPlatform(invokeCommand);

    await expect(platform.getAppHealth()).resolves.toEqual({
      status: "ok",
      runtime: "desktop",
      version: "0.1.0",
      mediaPlaybackAvailable: null,
    });
    expect(invokeCommand).toHaveBeenCalledExactlyOnceWith(
      GET_APP_HEALTH_COMMAND,
      GET_APP_HEALTH_ARGUMENTS,
    );
  });

  it("reads playback availability and rejects malformed capability values", async () => {
    const invokeCommand = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: {
        status: "ok",
        runtime: "desktop",
        version: "test",
        mediaPlaybackAvailable: false,
      },
    });
    const platform = createTauriPlatform(invokeCommand);
    expect((await platform.getAppHealth()).mediaPlaybackAvailable).toBe(false);
    invokeCommand.mockResolvedValueOnce({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: {
        status: "ok",
        runtime: "desktop",
        version: "test",
        mediaPlaybackAvailable: "false",
      },
    });
    await expect(platform.getAppHealth()).rejects.toMatchObject({
      code: "internal",
    });
  });

  it("reads and saves the startup view with exact typed arguments", async () => {
    const invokeCommand = vi
      .fn()
      .mockResolvedValueOnce({
        status: "ok",
        schemaVersion: 1,
        correlationId,
        data: { startupView: "home" },
      })
      .mockResolvedValueOnce({
        status: "ok",
        schemaVersion: 1,
        correlationId,
        data: { startupView: "library" },
      });
    const platform = createTauriPlatform(invokeCommand);

    await expect(platform.getStartupView()).resolves.toEqual({
      startupView: "home",
    });
    await expect(platform.setStartupView("library")).resolves.toEqual({
      startupView: "library",
    });
    expect(invokeCommand).toHaveBeenNthCalledWith(
      1,
      GET_STARTUP_VIEW_COMMAND,
      GET_STARTUP_VIEW_ARGUMENTS,
    );
    expect(invokeCommand).toHaveBeenNthCalledWith(
      2,
      SET_STARTUP_VIEW_COMMAND,
      createSetStartupViewArguments("library"),
    );
  });

  it("creates a backup with exact typed arguments and returns only the file name", async () => {
    const invokeCommand = vi.fn().mockResolvedValue({
      status: "ok",
      schemaVersion: 1,
      correlationId,
      data: {
        backupFileName: "00000000-0000-7000-8000-000000000001.backup.db",
      },
    });
    const platform = createTauriPlatform(invokeCommand);

    await expect(platform.createBackupNow()).resolves.toEqual({
      backupFileName: "00000000-0000-7000-8000-000000000001.backup.db",
    });
    expect(invokeCommand).toHaveBeenCalledExactlyOnceWith(
      CREATE_BACKUP_NOW_COMMAND,
      CREATE_BACKUP_NOW_ARGUMENTS,
    );
    expect(CREATE_BACKUP_NOW_COMMAND).toBe("create_backup_now");
  });

  it("rejects malformed backup results, including path-bearing ones", async () => {
    for (const data of [
      {
        backupFileName: "00000000-0000-7000-8000-000000000001.backup.db",
        extra: true,
      },
      { backupFileName: "C:\\Users\\producer\\storage\\x.backup.db" },
      { backupFileName: "storage/backups/x.backup.db" },
      { backupFileName: "x.pending.db" },
      { backupFileName: 42 },
      {},
    ]) {
      const platform = createTauriPlatform(
        vi.fn().mockResolvedValue({
          status: "ok",
          schemaVersion: 1,
          correlationId,
          data,
        }),
      );

      await expect(platform.createBackupNow()).rejects.toMatchObject({
        code: "internal",
        message: "Fruitboard could not complete the request.",
      });
    }
  });

  it("rejects invalid startup-view input before invoking native code", async () => {
    const invokeCommand = vi.fn();
    const platform = createTauriPlatform(invokeCommand);

    await expect(
      platform.setStartupView("private/path.flp" as "home"),
    ).rejects.toMatchObject({
      code: "invalid_request",
      correlationId: null,
      message: "The request was not valid.",
    });
    expect(invokeCommand).not.toHaveBeenCalled();
  });

  it("rejects malformed or inconsistent startup-view responses", async () => {
    for (const data of [
      { startupView: "library", extra: true },
      { startupView: "private/path.flp" },
      { startup_view: "library" },
      {},
    ]) {
      const platform = createTauriPlatform(
        vi.fn().mockResolvedValue({
          status: "ok",
          schemaVersion: 1,
          correlationId,
          data,
        }),
      );

      await expect(platform.getStartupView()).rejects.toMatchObject({
        code: "internal",
        message: "Fruitboard could not complete the request.",
      });
    }

    const platform = createTauriPlatform(
      vi.fn().mockResolvedValue({
        status: "ok",
        schemaVersion: 1,
        correlationId,
        data: { startupView: "home" },
      }),
    );
    await expect(platform.setStartupView("board")).rejects.toMatchObject({
      code: "internal",
      message: "Fruitboard could not complete the request.",
    });
  });

  it("preserves stable user-safe native errors", async () => {
    const platform = createTauriPlatform(
      vi.fn().mockResolvedValue({
        status: "error",
        schemaVersion: 1,
        correlationId,
        error: {
          code: "invalid_request",
          message: "The request was not valid.",
          retryable: false,
        },
      }),
    );

    await expect(platform.getAppHealth()).rejects.toMatchObject({
      code: "invalid_request",
      correlationId,
      message: "The request was not valid.",
      retryable: false,
    });
  });

  it("maps malformed and unknown native errors to an internal error", async () => {
    for (const response of [
      {
        status: "ok",
        correlationId,
        data: { status: "ok", runtime: "desktop", version: "0.1.0" },
      },
      {
        status: "ok",
        schemaVersion: 2,
        correlationId,
        data: { status: "ok", runtime: "desktop", version: "0.1.0" },
      },
      {
        status: "ok",
        schemaVersion: 1,
        correlationId,
        data: { status: "ok" },
      },
      {
        status: "error",
        schemaVersion: 1,
        correlationId,
        error: {
          code: "future_error",
          message: "C:\\Users\\producer\\private.flp",
          retryable: true,
        },
      },
    ]) {
      const platform = createTauriPlatform(vi.fn().mockResolvedValue(response));

      await expect(platform.getAppHealth()).rejects.toMatchObject({
        code: "internal",
        message: "Fruitboard could not complete the request.",
      });
    }
  });

  it("rejects a non-desktop runtime", async () => {
    const platform = createTauriPlatform(
      vi.fn().mockResolvedValue({
        status: "ok",
        schemaVersion: 1,
        correlationId,
        data: {
          status: "ok",
          runtime: "web",
          version: "0.1.0",
        },
      }),
    );

    await expect(platform.getAppHealth()).rejects.toMatchObject({
      code: "internal",
      message: "Fruitboard could not complete the request.",
    });
  });

  it("does not expose rejected invoke diagnostics", async () => {
    const platform = createTauriPlatform(
      vi
        .fn()
        .mockRejectedValue(
          new Error("Bearer secret C:\\Users\\producer\\private.flp"),
        ),
    );

    await expect(platform.getAppHealth()).rejects.toMatchObject({
      code: "unavailable",
      correlationId: null,
      message: "The requested service is temporarily unavailable.",
    });
  });
});
