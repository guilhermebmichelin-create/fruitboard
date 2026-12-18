import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { SavedNoteSequence } from "../library/SavedNoteSequence";
import { sequenceDetails } from "../library/noteSequences.fixture";
import axe from "axe-core";
import { expect, it } from "vitest";

it.each([
  ["rename Projects", "rename", false],
  ["project details Example.flp", "Hide project details", true],
  ["hide project details Example.flp", "Hide project details", false],
])("checks the visible label in %s", async (name, label, fails) => {
  const view = render(<button aria-label={name}>{label}</button>);
  const result = await axe.run(view.container, {
    runOnly: { type: "rule", values: ["label-content-name-mismatch"] },
  });
  expect(result.incomplete).toEqual([]);
  expect(result.violations.map(({ id }) => id)).toEqual(
    fails ? ["label-content-name-mismatch"] : [],
  );
});

it("keeps each visible note batch label in its accessible name", async () => {
  const details = sequenceDetails(130);
  const user = userEvent.setup();
  const view = render(
    <SavedNoteSequence
      patternId={1}
      channels={details.channels}
      sequence={details.patternNoteSequences.items[0]!.sequence}
    />,
  );
  await user.click(screen.getByText("saved note sequence for pattern 1"));
  for (const label of [
    "show next 64 notes",
    "show next 2 notes",
    "show fewer notes",
  ]) {
    const button = screen.getByRole("button", {
      name: `${label} for pattern 1`,
    });
    expect(button.textContent).toBe(label);
    const result = await axe.run(view.container, {
      runOnly: { type: "rule", values: ["label-content-name-mismatch"] },
    });
    expect(result.incomplete).toEqual([]);
    expect(result.violations).toEqual([]);
    await user.click(button);
  }
  expect(
    screen.getByRole("button", { name: "show next 64 notes for pattern 1" })
      .textContent,
  ).toBe("show next 64 notes");
});
