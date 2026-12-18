import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { AppErrorBoundary, SafeApplicationError } from "./AppErrorBoundary";

function BrokenView(): never {
  throw new Error("Bearer secret C:\\Users\\producer\\private.flp");
}

describe("AppErrorBoundary", () => {
  it("contains render failures without displaying diagnostics", () => {
    const consoleError = vi
      .spyOn(console, "error")
      .mockImplementation(() => undefined);

    try {
      render(
        <AppErrorBoundary>
          <BrokenView />
        </AppErrorBoundary>,
      );
    } finally {
      consoleError.mockRestore();
    }

    expect(screen.getByRole("alert")).toHaveProperty(
      "textContent",
      expect.stringContaining("Fruitboard needs to restart"),
    );
    expect(document.body.textContent).not.toContain("secret");
    expect(document.body.textContent).not.toContain("private.flp");
    expect(document.activeElement).toBe(
      screen.getByRole("heading", { name: "Fruitboard needs to restart" }),
    );
    expect(screen.getByRole("alert").textContent).toContain(
      "restart Fruitboard to continue",
    );
  });

  it("focuses on each entry without stealing focus on rerender", async () => {
    const user = userEvent.setup();
    const view = render(
      <>
        <SafeApplicationError />
        <button>outside</button>
      </>,
    );
    const heading = screen.getByRole("heading", {
      name: "Fruitboard needs to restart",
    });
    expect(document.activeElement).toBe(heading);
    await user.tab();
    expect(document.activeElement).toBe(screen.getByRole("button"));
    view.rerender(
      <>
        <SafeApplicationError />
        <button>outside</button>
      </>,
    );
    expect(document.activeElement).toBe(screen.getByRole("button"));
    view.rerender(<button>outside</button>);
    view.rerender(
      <>
        <SafeApplicationError />
        <button>outside</button>
      </>,
    );
    expect(document.activeElement).toBe(screen.getByRole("heading"));
  });
});
