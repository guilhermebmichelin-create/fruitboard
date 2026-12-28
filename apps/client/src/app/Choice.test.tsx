import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, it, expect, vi } from "vitest";
import { Choice, TagFilter } from "./Choice";

describe("Fruitboard selection menus", () => {
  it("moves without committing, skips disabled options and preserves focus on commit", async () => {
    const user = userEvent.setup();
    const pick = vi.fn();
    render(
      <label>
        Priority
        <Choice value="none" onValueChange={pick}>
          <option value="none">None</option>
          <option disabled value="low">
            Low
          </option>
          <option value="medium">Medium</option>
          <option value="high">High</option>
        </Choice>
      </label>,
    );
    const field = screen.getByRole("combobox", { name: "Priority" });
    field.focus();
    await user.keyboard("{ArrowDown}");
    const medium = screen.getByRole("option", { name: "Medium" });
    expect(field.getAttribute("aria-activedescendant")).toBe(medium.id);
    await user.keyboard("{Escape}");
    expect(pick).not.toHaveBeenCalled();
    expect(screen.queryByRole("listbox")).toBeNull();
    await user.keyboard("hi{Enter}");
    expect(pick).toHaveBeenCalledWith("high", field);
    expect(document.activeElement).toBe(field);
    await user.click(field);
    await user.click(document.body);
    expect(screen.queryByRole("listbox")).toBeNull();
  });
  it("keeps earlier tags when completing the current word", async () => {
    const user = userEvent.setup(),
      pick = vi.fn();
    render(
      <label>
        Tags
        <TagFilter
          value="Draft, vo"
          tags={["Draft", "Vocal"]}
          onChange={pick}
        />
      </label>,
    );
    await user.click(screen.getByRole("combobox"));
    await user.keyboard("{ArrowDown}{Enter}");
    expect(pick).toHaveBeenCalledWith("Draft, Vocal");
  });
});
