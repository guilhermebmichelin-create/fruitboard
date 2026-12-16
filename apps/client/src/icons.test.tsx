import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import type { ReactElement } from "react";
import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { ProjectDetailCorner, ProjectDetailIcon } from "./project-detail/icons";
import {
  AddIcon,
  AdvanceIcon,
  AlertTriangleIcon,
  AudioIcon,
  AutomationIcon,
  BackChevronIcon,
  BoardColumnsIcon,
  CancelIcon,
  ChannelsIcon,
  CheckIcon,
  DisclosureIcon,
  FolderIcon,
  FolderSearchIcon,
  ForwardChevronIcon,
  FreshnessTicksIcon,
  FruitIcon,
  HistoryClockIcon,
  HomeIcon,
  LibrarySpinesIcon,
  MissingCheckIcon,
  MixerIcon,
  MoveDownIcon,
  MoveUpIcon,
  NextIcon,
  OpenProjectIcon,
  PatternsIcon,
  PlaceholderFrameIcon,
  PlayIcon,
  PluginsPlugIcon,
  PreviousIcon,
  ProjectDetailGlyph,
  ProjectFileIcon,
  ProjectNotesIcon,
  RefreshIcon,
  SamplesIcon,
  ScanIcon,
  SearchIcon,
  SetupSlidersIcon,
  SortIcon,
  StarIcon,
  StopIcon,
  TempoIcon,
  TimelineScaleIcon,
  UnavailableFrameIcon,
  type ProjectDetailIconKind,
} from "./icons";

const here = dirname(fileURLToPath(import.meta.url));
const styles = readFileSync(resolve(here, "styles.css"), "utf8");
const clientManifest = readFileSync(resolve(here, "../package.json"), "utf8");

const iconCases: readonly [string, () => ReactElement, string][] = [
  ["fruit", () => <FruitIcon />, "2.2"],
  ["home", () => <HomeIcon />, "2"],
  ["library spines", () => <LibrarySpinesIcon />, "2.4"],
  ["project notes", () => <ProjectNotesIcon />, "2"],
  ["board columns", () => <BoardColumnsIcon />, "2"],
  ["plugins plug", () => <PluginsPlugIcon />, "2"],
  ["setup sliders", () => <SetupSlidersIcon />, "2"],
  ["back chevron", () => <BackChevronIcon />, "2.4"],
  ["forward chevron", () => <ForwardChevronIcon />, "2.4"],
  ["alert triangle", () => <AlertTriangleIcon />, "2"],
  ["search", () => <SearchIcon />, "2.2"],
  ["folder", () => <FolderIcon />, "2"],
  ["folder search", () => <FolderSearchIcon />, "2"],
  ["scan", () => <ScanIcon />, "2.2"],
  ["play", () => <PlayIcon />, "2"],
  ["stop", () => <StopIcon />, "2"],
  ["previous", () => <PreviousIcon />, "2"],
  ["next", () => <NextIcon />, "2"],
  ["advance", () => <AdvanceIcon />, "2.2"],
  ["check", () => <CheckIcon />, "2.6"],
  ["missing check", () => <MissingCheckIcon />, "2.6"],
  ["freshness ticks", () => <FreshnessTicksIcon />, "2"],
  ["unavailable frame", () => <UnavailableFrameIcon />, "2"],
  ["cancel", () => <CancelIcon />, "2"],
  ["refresh", () => <RefreshIcon />, "2"],
  ["disclosure", () => <DisclosureIcon />, "2"],
  ["star outline", () => <StarIcon />, "2"],
  ["star filled", () => <StarIcon filled />, "2"],
  ["move up", () => <MoveUpIcon />, "2"],
  ["move down", () => <MoveDownIcon />, "2"],
  ["add", () => <AddIcon />, "2"],
  ["history clock", () => <HistoryClockIcon />, "2"],
  ["project file", () => <ProjectFileIcon />, "2"],
  ["sort", () => <SortIcon />, "2"],
  ["open project", () => <OpenProjectIcon />, "2"],
  ["timeline scale", () => <TimelineScaleIcon />, "2"],
  ["channels", () => <ChannelsIcon />, "2"],
  ["patterns", () => <PatternsIcon />, "2"],
  ["automation", () => <AutomationIcon />, "2"],
  ["mixer", () => <MixerIcon />, "2"],
  ["samples", () => <SamplesIcon />, "2"],
  ["audio", () => <AudioIcon />, "2"],
  ["tempo", () => <TempoIcon />, "2"],
  ["empty placeholder", () => <PlaceholderFrameIcon />, "2"],
];

const detailKinds: readonly ProjectDetailIconKind[] = [
  "header",
  "metadata",
  "versions",
  "dependencies",
  "exports",
  "tasks",
  "timeline",
];

const decorativeAttributes = new Set([
  "aria-hidden",
  "class",
  "fill",
  "focusable",
  "stroke",
  "stroke-linecap",
  "stroke-linejoin",
  "stroke-width",
  "viewbox",
]);

describe("shared Step 4 pictograms", () => {
  it("renders every drawing on the 24 grid as decorative currentColor SVG", () => {
    const view = render(
      <div>
        {iconCases.map(([label, makeIcon]) => (
          <div data-pictogram={label} key={label}>
            {makeIcon()}
          </div>
        ))}
        {detailKinds.map((kind) => (
          <div data-pictogram={`detail ${kind}`} key={kind}>
            <ProjectDetailIcon kind={kind} />
          </div>
        ))}
      </div>,
    );
    for (const [label, , weight] of iconCases) {
      const wrapper = view.container.querySelector<HTMLElement>(
        `[data-pictogram="${label}"]`,
      );
      const svg = wrapper?.querySelector("svg");
      expect(svg, label).toBeTruthy();
      if (svg === null || svg === undefined) continue;
      expect(svg.getAttribute("aria-hidden"), label).toBe("true");
      expect(svg.getAttribute("focusable"), label).toBe("false");
      expect(svg.getAttribute("viewBox"), label).toBe("0 0 24 24");
      expect(svg.getAttribute("fill"), label).toBe("none");
      expect(svg.getAttribute("stroke"), label).toBe("currentColor");
      expect(svg.getAttribute("stroke-width"), label).toBe(weight);
      expect(svg.getAttribute("stroke-linecap"), label).toBe("round");
      expect(svg.getAttribute("stroke-linejoin"), label).toBe("round");
      expect(svg.getAttribute("role"), label).toBeNull();
      expect(svg.getAttribute("tabindex"), label).toBeNull();
      expect(svg.querySelector("title, desc, svg"), label).toBeNull();
      for (const attribute of svg.attributes) {
        expect(
          decorativeAttributes.has(attribute.name.toLowerCase()),
          `${label}: ${attribute.name}`,
        ).toBe(true);
      }
      expect(
        svg.querySelectorAll("[tabindex], [role], a, button"),
      ).toHaveLength(0);
    }
    for (const kind of detailKinds) {
      const svg = view.container.querySelector(
        `[data-pictogram="detail ${kind}"] svg`,
      );
      expect(svg?.getAttribute("aria-hidden"), kind).toBe("true");
      expect(svg?.getAttribute("class"), kind).toBe("project-detail-icon");
      expect(svg?.getAttribute("focusable"), kind).toBe("false");
      expect(svg?.getAttribute("viewBox"), kind).toBe("0 0 24 24");
      expect(svg?.getAttribute("stroke-width"), kind).toBe("2");
      expect(svg?.getAttribute("stroke-linecap"), kind).toBe("round");
      expect(svg?.getAttribute("stroke-linejoin"), kind).toBe("round");
    }
  });

  it("keeps the filled star contour identical to the outline state", () => {
    const outline = render(<StarIcon />).container.querySelector("path");
    const filled = render(<StarIcon filled />).container.querySelector("path");
    expect(outline?.getAttribute("d")).toBe(filled?.getAttribute("d"));
    expect(outline?.getAttribute("fill")).toBe("none");
    expect(filled?.getAttribute("fill")).toBe("currentColor");
  });

  it("keeps the missing check as one shared contour with a visible break", () => {
    const fullView = render(<CheckIcon />);
    const missingView = render(<MissingCheckIcon />);
    const full = fullView.container.querySelector("svg");
    const missing = missingView.container.querySelector("svg");
    expect(full?.querySelector("path")?.getAttribute("d")).toBe(
      "M4 12l5 5L20 6",
    );
    expect(missing?.querySelector("path")?.getAttribute("d")).toBe(
      "M4 12l5 5 1-1M13 13 20 6",
    );
    expect(full?.getAttribute("stroke-width")).toBe("2.6");
    expect(missing?.getAttribute("stroke-width")).toBe("2.6");
  });

  it("keeps the projected structural corner outside the pictogram grid", () => {
    const corner = render(
      <ProjectDetailCorner className="projected-frame__corner" tone="stage" />,
    ).container.querySelector("svg");
    expect(corner?.getAttribute("aria-hidden")).toBe("true");
    expect(corner?.getAttribute("focusable")).toBe("false");
    expect(corner?.getAttribute("viewBox")).toBe("0 0 24 8");
    expect(corner?.getAttribute("width")).toBe("24");
    expect(corner?.getAttribute("height")).toBe("8");
    expect(corner?.querySelector("path")?.getAttribute("stroke-width")).toBe(
      "1",
    );
    expect(render(<ProjectDetailGlyph kind="tasks" />)).toBeTruthy();
    expect(render(<ProjectDetailIcon kind="timeline" />)).toBeTruthy();
  });

  it("removes stock icon packages and old 16-unit icon definitions", () => {
    const manifest = JSON.parse(clientManifest) as {
      readonly dependencies: Record<string, string>;
    };
    expect(Object.keys(manifest.dependencies)).toEqual([
      "@fruitboard/ui",
      "@tauri-apps/api",
      "react",
      "react-dom",
      "react-router",
    ]);
    for (const path of [
      "board/icons.tsx",
      "library/icons.tsx",
      "project-detail/icons.tsx",
      "icons.tsx",
    ]) {
      const source = readFileSync(resolve(here, path), "utf8");
      expect(source, path).not.toMatch(/viewBox="0 0 16 16"/i);
      expect(source, path).not.toMatch(
        /strokeLinecap="square"[\s\S]*strokeWidth="1\.5"/,
      );
    }
  });

  it("scopes the role sizes in rem to their consumers", () => {
    for (const snippet of [
      /\.index-tab__icon\s*\{[^}]*inline-size: 1\.3125rem/s,
      /\.index-tab__icon\s*\{[^}]*inline-size: 1\.0625rem/s,
      /\.rail-key \.app-icon\s*\{[^}]*inline-size: 1\.1875rem/s,
      /\.rail-fruit-icon\s*\{[^}]*inline-size: 1\.375rem/s,
      /\.index-field svg\s*\{[^}]*inline-size: 1\.0625rem/s,
      /\.project-detail-icon\s*\{[^}]*inline-size: 1rem/s,
      /\.project-group > summary svg\s*\{[^}]*inline-size: 1rem/s,
      /\.board-star svg\s*\{[^}]*inline-size: 1rem/s,
      /\.scan-roots-item__icon\s*\{[^}]*inline-size: 1\.375rem/s,
      /\.board-page \.board-card__advance svg,\s*\.project-detail-header__advance svg\s*\{[^}]*inline-size: 0\.875rem/s,
    ]) {
      expect(styles).toMatch(snippet);
    }
    expect(styles).toContain(".connection-status__led");
    expect(styles).not.toContain(
      '.connection-status[data-shell-state="loading"] .app-icon',
    );
    expect(styles).toContain("@keyframes connection-spin");
    expect(styles).toMatch(
      /@media \(forced-colors: active\)\s*\{\s*\.board-star\[aria-pressed="true"\]\s*\{[^}]*outline:/s,
    );
  });
});
