import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { ProjectTimelineGroup } from "./ProjectDetailsSections";
import { savedDetails } from "./projectDetails.fixture";

const facts = savedDetails().facts.slice(3);

describe("Saved project timeline", () => {
  it("scrubs the pattern span in ticks and keeps the two time sources separate", async () => {
    const user = userEvent.setup();
    render(<ProjectTimelineGroup facts={facts} />);
    await user.click(screen.getByText("project timeline"));
    const slider = screen.getByRole("slider", {
      name: "Pattern position in ticks",
    });
    expect(slider.getAttribute("aria-valuetext")).toBe(
      "768 ticks, about 2 bars, about 4 seconds",
    );
    fireEvent.change(slider, { target: { value: "384" } });
    expect(slider.getAttribute("aria-valuetext")).toBe(
      "384 ticks, about 1 bar, about 2 seconds",
    );
    expect(screen.getByText("03:04 local")).toBeTruthy();
    expect(screen.getByText("00:00 UTC")).toBeTruthy();
    expect(screen.getByText("01:01:01")).toBeTruthy();
    const source = screen.getByText("Source details");
    expect(source.closest("details")?.open).toBe(false);
    await user.click(source);
    expect(source.closest("details")?.open).toBe(true);
    expect(screen.getByText("768 ticks")).toBeTruthy();
    expect(screen.getByText(/Low confidence. Assumes tempo/)).toBeTruthy();
  });

  it("never infers a missing duration or converts the file date outside the supported range", async () => {
    const user = userEvent.setup();
    const partial = facts.map((fact) => {
      if (fact.key === "playlistPatternNominalSeconds") {
        return {
          ...fact,
          status: "unsupported" as const,
          value: null,
          explanation: "Meter unverified.",
        };
      }
      if (fact.key === "filesystemCreatedAtMs") {
        return { ...fact, value: "18446744073709551615" };
      }
      return { ...fact, provenance: "partial" as const };
    });
    render(<ProjectTimelineGroup facts={partial} />);
    await user.click(screen.getByText("project timeline"));
    expect(screen.getByText("Partial or unverified data")).toBeTruthy();
    expect(screen.getByRole("slider").getAttribute("aria-valuetext")).toBe(
      "768 ticks, about 2 bars",
    );
    expect(screen.getByText("Unavailable")).toBeTruthy();
    expect(screen.getByText("outside the supported date range")).toBeTruthy();
  });

  it("distinguishes zero, unavailable facts and a profile without any timeline fields", async () => {
    const user = userEvent.setup();
    const { rerender } = render(<ProjectTimelineGroup facts={[]} />);
    expect(screen.queryByText("project timeline")).toBeNull();
    const missing = facts.map((fact) => ({
      ...fact,
      status: "unavailable" as const,
      value: null,
      explanation: "Missing field.",
    }));
    rerender(<ProjectTimelineGroup facts={missing} />);
    await user.click(screen.getByText("project timeline"));
    expect(screen.getByText("No timeline data saved.")).toBeTruthy();
    expect(screen.queryByRole("slider")).toBeNull();
    rerender(
      <ProjectTimelineGroup
        facts={facts.map((fact) =>
          fact.key === "projectCreatedLocal" ? fact : { ...fact, value: "0" },
        )}
      />,
    );
    expect(screen.getByText("00:00:00")).toBeTruthy();
    expect(screen.queryByRole("slider")).toBeNull();
  });
});
