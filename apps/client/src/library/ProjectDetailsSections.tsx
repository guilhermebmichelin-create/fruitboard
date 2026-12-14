import type { ReactNode } from "react";
import type { LibraryScanAdapter, PublishedFileLocation } from "./contracts";
import { ProjectChannels } from "./ProjectChannels";
import { ProjectPatterns } from "./SavedPatterns";
import { SavedAutomationCounts } from "./SavedAutomationCounts";
import { SavedMixerInserts } from "./SavedMixerInserts";
import { ProjectSamples } from "./ProjectSamples";
import { ProjectPlugins } from "./ProjectPlugins";
import {
  FACT_LABELS,
  FACT_NOTES,
  formatProjectFact,
  type ProjectDetails,
  type ProjectFact,
} from "./projectDetails";
import {
  AutomationFrameIcon,
  ChannelsFrameIcon,
  DisclosureIcon,
  MixerFrameIcon,
  PatternsFrameIcon,
  PlaceholderFrameIcon,
  SamplesFrameIcon,
  TimelineFrameIcon,
  type LibraryIconProps,
} from "./icons";

const FUTURE_SECTIONS = [
  {
    label: "Versions",
    hint: "Saving a project version will create the first entry.",
  },
  {
    label: "Dependencies",
    hint: "Linking a dependency will create the first entry.",
  },
  {
    label: "Tasks",
    hint: "Adding a task will create the first entry.",
  },
  {
    label: "Timeline entries",
    hint: "Adding a timeline entry will create the first entry.",
  },
  {
    label: "Notes",
    hint: "Adding a note will create the first entry.",
  },
  {
    label: "Artwork",
    hint: "Adding artwork will create the first entry.",
  },
] as const;

export function ProjectDetailsSections({
  adapter,
  record,
  details,
  showFutureSections = false,
}: {
  readonly adapter: LibraryScanAdapter;
  readonly record: PublishedFileLocation;
  readonly details: Extract<ProjectDetails, { state: "available" }>;
  readonly showFutureSections?: boolean;
}) {
  return (
    <>
      <p className="project-details__intro">
        <span>
          {details.outcome === "partial"
            ? "Partial coverage"
            : "Supported fields read"}
        </span>{" "}
        · <span>Matched the scanned file.</span>
      </p>
      {details.warnings?.includes("unverified_events") && (
        <p>
          Some saved events are not understood. Supported fields are still
          shown.
        </p>
      )}
      {details.warnings?.includes("unverified_build") && (
        <p>
          This project was saved by an unverified FL Studio build
          {details.provenance ? ` (era ${details.provenance.savedEra})` : ""}.
          Values below are partial and unverified; do not treat them as trusted
          facts.
        </p>
      )}
      <FactList primary facts={details.facts.slice(0, 3)} />
      <div className="project-sections" key={details.snapshotId}>
        <DetailGroup
          label="Project timeline"
          icon={TimelineFrameIcon}
          value="Dates and estimates"
        >
          <FactList facts={details.facts.slice(3)} />
        </DetailGroup>
        <DetailGroup
          label="Channels and instruments"
          icon={ChannelsFrameIcon}
          value={String(details.channels.length)}
        >
          <ProjectChannels channels={details.channels} />
        </DetailGroup>
        <DetailGroup
          label="Patterns and notes"
          icon={PatternsFrameIcon}
          value={
            details.patterns?.state === "available"
              ? String(details.patterns.count)
              : "No verified count"
          }
        >
          <ProjectPatterns
            key={`patterns:${details.snapshotId}`}
            patterns={details.patterns}
            notes={details.patternNoteCounts}
            sequences={details.patternNoteSequences}
            channels={details.channels}
          />
        </DetailGroup>
        <DetailGroup
          label="Automation"
          tone="automation"
          icon={AutomationFrameIcon}
          value={
            details.automationCounts?.state === "available"
              ? `${details.automationCounts.objectCount} objects`
              : "No verified count"
          }
        >
          <SavedAutomationCounts counts={details.automationCounts} />
        </DetailGroup>
        <DetailGroup
          label="Mixer inserts"
          tone="mixer"
          icon={MixerFrameIcon}
          value={
            details.mixerInserts?.state === "available"
              ? String(details.mixerInserts.count)
              : "No verified count"
          }
        >
          <SavedMixerInserts
            key={`mixer:${details.snapshotId}`}
            mixer={details.mixerInserts}
          />
        </DetailGroup>
        <DetailGroup
          label="Samples and plugins"
          icon={SamplesFrameIcon}
          value="References"
        >
          <ProjectSamples
            key={`samples:${details.snapshotId}`}
            samples={details.sampleReferences}
            checkView={{
              adapter,
              record,
              snapshotId: details.snapshotId,
            }}
          />
          <ProjectPlugins
            key={`plugins:${details.snapshotId}`}
            plugins={details.pluginReferences}
          />
        </DetailGroup>
        {showFutureSections &&
          FUTURE_SECTIONS.map((section) => (
            <DetailGroup
              key={section.label}
              label={section.label}
              icon={PlaceholderFrameIcon}
              value="Nothing here yet"
            >
              <p className="projects-placeholder-note">
                Nothing here yet. {section.hint}
              </p>
            </DetailGroup>
          ))}
      </div>
    </>
  );
}

export function ProjectFutureSections() {
  return (
    <div className="project-sections projects-future-sections">
      {FUTURE_SECTIONS.map((section) => (
        <DetailGroup
          key={section.label}
          label={section.label}
          icon={PlaceholderFrameIcon}
          value="Nothing here yet"
        >
          <p className="projects-placeholder-note">
            Nothing here yet. {section.hint}
          </p>
        </DetailGroup>
      ))}
    </div>
  );
}

function DetailGroup({
  label,
  value,
  icon: Icon,
  tone,
  children,
}: {
  readonly label: string;
  readonly value: string;
  readonly icon: (props: LibraryIconProps) => ReactNode;
  readonly tone?: "automation" | "mixer";
  readonly children: ReactNode;
}) {
  return (
    <details className="project-group" data-tone={tone}>
      <summary>
        <Icon className="project-group__icon" />
        <strong>{label}</strong>
        <span>{value}</span>
        <DisclosureIcon className="project-group__disclosure" />
      </summary>
      <div className="project-group__content">{children}</div>
    </details>
  );
}

export function FactList({
  facts,
  primary = false,
}: {
  readonly facts: readonly ProjectFact[];
  readonly primary?: boolean;
}) {
  return (
    <dl
      className={
        primary
          ? "project-details__facts project-readouts"
          : "project-details__facts"
      }
    >
      {facts.map((fact) => (
        <div key={fact.key} data-fact-status={fact.status}>
          <dt>{FACT_LABELS[fact.key]}</dt>
          <dd>
            <div className="project-details__value">
              <strong>{formatProjectFact(fact)}</strong>
              <span
                className={`project-details__badge project-details__badge--${fact.status}`}
              >
                {fact.status[0]?.toUpperCase()}
                {fact.status.slice(1)}
              </span>
              {fact.provenance && (
                <span
                  className={`project-details__badge project-details__badge--provenance-${fact.provenance}`}
                >
                  {fact.provenance === "partial" ? "Partial" : "Unverified"}
                </span>
              )}
            </div>
            {fact.explanation && <p>{fact.explanation}</p>}
            {FACT_NOTES[fact.key] && <p>{FACT_NOTES[fact.key]}</p>}
          </dd>
        </div>
      ))}
    </dl>
  );
}
