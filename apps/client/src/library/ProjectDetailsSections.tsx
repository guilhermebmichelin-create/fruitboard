import type { ReactNode } from "react";
import type { LibraryScanAdapter, PublishedFileLocation } from "./contracts";
import { ProjectChannels } from "./ProjectChannels";
import { ProjectPatterns } from "./SavedPatterns";
import { SavedAutomationCounts } from "./SavedAutomationCounts";
import { SavedMixerInserts } from "./SavedMixerInserts";
import { ProjectSamples } from "./ProjectSamples";
import { ProjectPlugins } from "./ProjectPlugins";
import { ProjectTimeline } from "./ProjectTimeline";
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
    label: "versions",
    hint: "saving a project version will create the first entry.",
  },
  {
    label: "dependencies",
    hint: "linking a dependency will create the first entry.",
  },
  {
    label: "tasks",
    hint: "adding a task will create the first entry.",
  },
  {
    label: "timeline entries",
    hint: "adding a timeline entry will create the first entry.",
  },
  {
    label: "notes",
    hint: "adding a note will create the first entry.",
  },
  {
    label: "artwork",
    hint: "adding artwork will create the first entry.",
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
            ? "partial coverage"
            : "supported fields read"}
        </span>{" "}
        · <span>matched the scanned file.</span>
      </p>
      {details.warnings?.includes("unverified_events") && (
        <p>
          some saved events are not understood. supported fields are still
          shown.
        </p>
      )}
      {details.warnings?.includes("unverified_build") && (
        <p>
          this project was saved by an unverified FL Studio build
          {details.provenance ? ` (era ${details.provenance.savedEra})` : ""}.
          values below are partial and unverified; do not treat them as trusted
          facts.
        </p>
      )}
      <FactList primary facts={details.facts.slice(0, 3)} />
      <div className="project-sections" key={details.snapshotId}>
        <ProjectTimelineGroup facts={details.facts.slice(3)} />
        <DetailGroup
          label="channels and instruments"
          icon={ChannelsFrameIcon}
          value={String(details.channels.length)}
        >
          <ProjectChannels
            key={details.snapshotId}
            channels={details.channels}
          />
        </DetailGroup>
        <DetailGroup
          label="patterns and notes"
          icon={PatternsFrameIcon}
          value={
            details.patterns?.state === "available"
              ? String(details.patterns.count)
              : "no verified count"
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
          label="automation"
          tone="automation"
          icon={AutomationFrameIcon}
          value={
            details.automationCounts?.state === "available"
              ? `${details.automationCounts.objectCount} objects`
              : "no verified count"
          }
        >
          <SavedAutomationCounts counts={details.automationCounts} />
        </DetailGroup>
        <DetailGroup
          label="mixer inserts"
          tone="mixer"
          icon={MixerFrameIcon}
          value={
            details.mixerInserts?.state === "available"
              ? String(details.mixerInserts.count)
              : "no verified count"
          }
        >
          <SavedMixerInserts
            key={`mixer:${details.snapshotId}`}
            mixer={details.mixerInserts}
          />
        </DetailGroup>
        <DetailGroup
          label="samples and plugins"
          icon={SamplesFrameIcon}
          value="references"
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
              value="nothing here yet"
            >
              <p className="projects-placeholder-note">
                nothing here yet. {section.hint}
              </p>
            </DetailGroup>
          ))}
      </div>
    </>
  );
}

export function ProjectTimelineGroup({
  facts,
}: {
  readonly facts: readonly ProjectFact[];
}) {
  if (facts.length === 0) return null;
  const available = facts.some((fact) => fact.value !== null);
  return (
    <DetailGroup
      label="project timeline"
      icon={TimelineFrameIcon}
      value={available ? "dates and estimates" : "unavailable"}
    >
      <TimelineContent facts={facts} />
    </DetailGroup>
  );
}

export function TimelineContent({
  facts,
}: {
  readonly facts: readonly ProjectFact[];
}) {
  return (
    <>
      {facts.some((fact) => fact.value !== null) ? (
        <ProjectTimeline facts={facts} />
      ) : (
        <p>No timeline data saved.</p>
      )}
      <details className="timeline-source">
        <summary>
          Source details
          <DisclosureIcon />
        </summary>
        <FactList facts={facts} />
      </details>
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
          value="nothing here yet"
        >
          <p className="projects-placeholder-note">
            nothing here yet. {section.hint}
          </p>
        </DetailGroup>
      ))}
    </div>
  );
}

export function DetailGroup({
  label,
  value,
  icon: Icon,
  tone,
  id,
  children,
}: {
  readonly label: string;
  readonly value: string;
  readonly icon: (props: LibraryIconProps) => ReactNode;
  readonly tone?: "automation" | "mixer";
  readonly id?: string;
  readonly children: ReactNode;
}) {
  return (
    <details className="project-group" data-tone={tone} id={id}>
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
                {fact.status}
              </span>
              {fact.provenance && (
                <span
                  className={`project-details__badge project-details__badge--provenance-${fact.provenance}`}
                >
                  {fact.provenance === "partial" ? "partial" : "unverified"}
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
