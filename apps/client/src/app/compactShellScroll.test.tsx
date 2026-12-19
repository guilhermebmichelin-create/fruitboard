import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { MemoryRouter, useLocation, useNavigate } from "react-router";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { useCompactShell } from "./useCompactShell";

const originalMatchMedia = Object.getOwnPropertyDescriptor(
  window,
  "matchMedia",
);

function ShellScrollProbe() {
  const compact = useCompactShell();
  const location = useLocation();
  const navigate = useNavigate();

  return (
    <div
      className="app-shell"
      data-shell-layout={compact ? "compact" : "wide"}
      data-testid="app-shell"
    >
      <p>{location.pathname}</p>
      <button type="button" onClick={() => void navigate("/detail")}>
        open detail
      </button>
      <button type="button" onClick={() => void navigate(-1)}>
        back
      </button>
    </div>
  );
}

describe("compact app-shell scroll restoration", () => {
  beforeEach(() => {
    Object.defineProperty(window, "matchMedia", {
      configurable: true,
      value: vi.fn(() => ({
        matches: true,
        addEventListener: vi.fn(),
        removeEventListener: vi.fn(),
      })),
    });
  });

  afterEach(() => {
    if (originalMatchMedia === undefined) {
      Reflect.deleteProperty(window, "matchMedia");
    } else {
      Object.defineProperty(window, "matchMedia", originalMatchMedia);
    }
  });

  it("restores a route entry's app-shell scroll position on Back", async () => {
    const user = userEvent.setup();
    render(
      <MemoryRouter initialEntries={["/library"]}>
        <ShellScrollProbe />
      </MemoryRouter>,
    );

    const shell = screen.getByTestId("app-shell");
    expect(shell.getAttribute("data-shell-layout")).toBe("compact");
    shell.scrollTop = 172;
    fireEvent.scroll(shell);

    await user.click(screen.getByRole("button", { name: "open detail" }));
    expect(await screen.findByText("/detail")).toBeTruthy();
    expect(shell.scrollTop).toBe(0);

    shell.scrollTop = 48;
    fireEvent.scroll(shell);
    await user.click(screen.getByRole("button", { name: "back" }));

    expect(await screen.findByText("/library")).toBeTruthy();
    expect(shell.scrollTop).toBe(172);
  });
});
