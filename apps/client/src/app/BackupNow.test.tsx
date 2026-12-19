import { act, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { createFakePlatform } from "../platform/fake";
import { BackupNow } from "./BackupNow";

describe("BackupNow", () => {
  it("creates a backup and shows the finished file name", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    render(<BackupNow platform={platform} />);

    expect(
      screen.getByRole("heading", { name: "database backup" }),
    ).toBeTruthy();
    expect(screen.getByText(/live database is never overwritten/)).toBeTruthy();

    await user.click(screen.getByRole("button", { name: "back up now" }));

    expect(
      await screen.findByText(
        "backup created (00000000-0000-7000-8000-000000000001.backup.db).",
      ),
    ).toBeTruthy();
    expect(screen.getByRole("alert").textContent).toBe("");

    // A second click creates a second, distinct backup file.
    await user.click(screen.getByRole("button", { name: "back up now" }));
    expect(
      await screen.findByText(
        "backup created (00000000-0000-7000-8000-000000000002.backup.db).",
      ),
    ).toBeTruthy();
  });

  it("disables the button while the backup is being created", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    let finish!: () => void;
    const pending = new Promise<void>((resolve) => {
      finish = resolve;
    });
    vi.spyOn(platform, "createBackupNow").mockImplementation(async () => {
      await pending;
      return {
        backupFileName: "00000000-0000-7000-8000-000000000001.backup.db",
      };
    });
    render(<BackupNow platform={platform} />);

    await user.click(screen.getByRole("button", { name: "back up now" }));

    const creatingButton = screen.getByRole("button", {
      name: "creating backup\u2026",
    });
    if (!(creatingButton instanceof HTMLButtonElement)) {
      throw new Error("backup control should be a native button");
    }
    expect(creatingButton.disabled).toBe(true);
    expect(screen.getByRole("status").textContent).toContain(
      "creating backup...",
    );

    await act(async () => {
      finish();
      await pending;
    });

    expect(
      await screen.findByText(/backup created \(00000000-0000-7000-8000-/),
    ).toBeTruthy();
    const restoredButton = screen.getByRole("button", {
      name: "back up now",
    });
    if (!(restoredButton instanceof HTMLButtonElement)) {
      throw new Error("backup control should be a native button");
    }
    expect(restoredButton.disabled).toBe(false);
  });

  it("shows a generic retryable error without leaking diagnostics", async () => {
    const user = userEvent.setup();
    const platform = createFakePlatform();
    vi.spyOn(platform, "createBackupNow")
      .mockRejectedValueOnce(
        new Error("Bearer secret C:\\Users\\producer\\private.flp"),
      )
      .mockResolvedValueOnce({
        backupFileName: "00000000-0000-7000-8000-000000000001.backup.db",
      });
    render(<BackupNow platform={platform} />);

    await user.click(screen.getByRole("button", { name: "back up now" }));

    expect(
      await waitFor(() => {
        const alert = screen.getByRole("alert");
        expect(alert.textContent).not.toBe("");
        return alert;
      }),
    ).toBeTruthy();
    expect(screen.getByRole("alert").textContent).toContain(
      "Fruitboard could not create the backup. try again.",
    );
    expect(document.body.textContent).not.toContain("Bearer");
    expect(document.body.textContent).not.toContain("private.flp");
    expect(screen.getByRole("status").textContent).toBe("");

    await user.click(screen.getByRole("button", { name: "back up now" }));
    expect(
      await screen.findByText(/backup created \(00000000-0000-7000-8000-/),
    ).toBeTruthy();
    expect(screen.getByRole("alert").textContent).toBe("");
  });
});
