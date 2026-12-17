import { render, screen, within } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { ProjectNoteBodyPreview } from "./ProjectNotePreview";
import { escapeV1ProjectNoteBody } from "./projectNoteFormat";

describe("ProjectNoteBodyPreview", () => {
  it("renders the v2 markdown subset as plain React elements", () => {
    const { container } = render(
      <ProjectNoteBodyPreview
        body={
          "## Session notes\n\n**Mix** the *vocal*\nsecond line\n\n- drums\n- bass\n\n1. first\n2. second"
        }
        documentVersion={2}
      />,
    );
    expect(
      screen.getByRole("heading", { level: 3, name: "Session notes" }),
    ).toBeTruthy();
    expect(screen.getByText("Mix").tagName).toBe("STRONG");
    expect(screen.getByText("vocal").tagName).toBe("EM");
    const paragraph = container.querySelector("p");
    expect(paragraph?.textContent).toBe("Mix the vocalsecond line");
    expect(paragraph?.querySelectorAll("br")).toHaveLength(1);
    const lists = screen.getAllByRole("list");
    expect(lists).toHaveLength(2);
    expect(
      within(lists[0]!)
        .getAllByRole("listitem")
        .map((item) => item.textContent),
    ).toEqual(["drums", "bass"]);
    expect(lists[0]?.tagName).toBe("UL");
    expect(
      within(lists[1]!)
        .getAllByRole("listitem")
        .map((item) => item.textContent),
    ).toEqual(["first", "second"]);
    expect(lists[1]?.tagName).toBe("OL");
  });

  it("keeps links, images, html, code, quotes and checklists literal", () => {
    const body =
      "> quote\n`code` [link](https://example.com) https://example.com\n<img src=x onerror=alert(1)> <script>alert(1)</script>\n- [x] task\n  - nested";
    const { container } = render(
      <ProjectNoteBodyPreview body={body} documentVersion={2} />,
    );
    expect(screen.queryByRole("heading")).toBeNull();
    expect(container.querySelector("a")).toBeNull();
    expect(container.querySelector("img")).toBeNull();
    expect(container.querySelector("script")).toBeNull();
    expect(container.querySelector("input")).toBeNull();
    expect(container.textContent).toContain("> quote");
    expect(container.textContent).toContain("[link](https://example.com)");
    expect(container.textContent).toContain(
      "<img src=x onerror=alert(1)> <script>alert(1)</script>",
    );
    const list = screen.getByRole("list");
    expect(
      within(list)
        .getAllByRole("listitem")
        .map((item) => item.textContent),
    ).toEqual(["[x] task"]);
    expect(list.querySelectorAll("ul, ol")).toHaveLength(0);
    expect(container.textContent).toContain("  - nested");
  });

  it("renders v1 snapshots literally and keeps escaped upgrades literal", () => {
    const original = "## literal\n**bold** *italic*\n- item\n1. one <b>x</b>";
    const v1 = render(
      <ProjectNoteBodyPreview body={original} documentVersion={1} />,
    );
    expect(v1.container.querySelector("h3, ul, ol, strong, em, b")).toBeNull();
    expect(v1.container.textContent).toBe(
      "## literal**bold** *italic*- item1. one <b>x</b>",
    );
    expect(v1.container.querySelectorAll("br")).toHaveLength(3);
    v1.unmount();

    const upgraded = render(
      <ProjectNoteBodyPreview
        body={escapeV1ProjectNoteBody(original)}
        documentVersion={2}
      />,
    );
    expect(
      upgraded.container.querySelector("h3, ul, ol, strong, em, b"),
    ).toBeNull();
    expect(upgraded.container.textContent).toBe(
      "## literal**bold** *italic*- item1. one <b>x</b>",
    );
    expect(upgraded.container.querySelectorAll("br")).toHaveLength(3);
  });

  it("renders nothing for an empty body", () => {
    const { container } = render(
      <ProjectNoteBodyPreview body="" documentVersion={2} />,
    );
    expect(container.firstChild).toBeNull();
  });
});
