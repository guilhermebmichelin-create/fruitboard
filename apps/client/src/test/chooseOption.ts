import { within } from "@testing-library/react";
import type { UserEvent } from "@testing-library/user-event";

// Exercise the visible popup just as a pointer user would.
export async function chooseOption(
  user: Pick<UserEvent, "click">,
  trigger: HTMLElement,
  value: string,
) {
  if (trigger.getAttribute("aria-expanded") !== "true")
    await user.click(trigger);
  const list = document.getElementById(
    trigger.getAttribute("aria-controls") ?? "",
  );
  if (!list) throw new Error("The selection menu didn't open");
  const item = within(list)
    .getAllByRole("option")
    .find((node) => node.dataset["value"] === value);
  if (!item) throw new Error("Option unavailable: " + value);
  await user.click(item);
}
