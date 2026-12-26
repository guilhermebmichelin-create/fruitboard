import { useId, useState } from "react";
import { ReadingGuide } from "../app/ReadingGuide";
import { DisclosureIcon } from "./icons";
import { InstrumentFigure } from "./InstrumentFigure";
import {
  channelLabel,
  type ChannelDetail,
  type ProjectChannel,
} from "./projectDetails";

const BATCH_SIZE = 20;
const filters = [
  ["all", "All"],
  ["extracted", "Extracted"],
  ["inferred", "Inferred"],
  ["unknown", "Unknown"],
] as const;
type Filter = (typeof filters)[number][0];

function source(detail: ChannelDetail) {
  return detail.status === "extracted" || detail.status === "inferred"
    ? detail.status
    : "unknown";
}

function Mark({ kind }: { readonly kind: Filter }) {
  return (
    <svg
      className="rack-mark"
      data-source={kind}
      aria-hidden="true"
      viewBox="0 0 16 16"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.6"
      strokeLinejoin="round"
    >
      {kind === "all" && (
        <path d="M2 2h4v4H2zM10 2h4v4h-4zM2 10h4v4H2zM10 10h4v4h-4z" />
      )}
      {kind === "extracted" && (
        <path d="M8 1.5a6.5 6.5 0 1 0 .01 0M4.8 8l2.1 2.1 4.2-4.4" />
      )}
      {kind === "inferred" && <path d="M8 1 15 8 8 15 1 8ZM8 5.5v5" />}
      {kind === "unknown" && <path d="M8 1.5a6.5 6.5 0 1 0 .01 0M5 8h6" />}
    </svg>
  );
}

export function ProjectChannels({
  channels,
}: {
  readonly channels: readonly ProjectChannel[];
}) {
  const [visible, setVisible] = useState(BATCH_SIZE);
  const [filter, setFilter] = useState<Filter>("all");
  const counts = {
    all: channels.length,
    extracted: 0,
    inferred: 0,
    unknown: 0,
  };
  const filtered = channels.filter((channel) => {
    const kind = source(channel.instrument);
    counts[kind]++;
    return filter === "all" || kind === filter;
  });
  const shown = Math.min(visible, filtered.length);
  if (!channels.length) return <p>no channels were stored in this result.</p>;
  return (
    <div className="channel-rack" role="group" aria-label="Channel rack">
      <div
        className="rack-filters"
        role="group"
        aria-label="Filter by instrument identification"
      >
        {filters.map(([kind, label]) => {
          const count = counts[kind];
          return (
            <button
              key={kind}
              type="button"
              aria-pressed={filter === kind}
              disabled={count === 0}
              onClick={() => {
                setFilter(kind);
                setVisible(BATCH_SIZE);
              }}
            >
              <Mark kind={kind} />
              {label} <span>{count}</span>
            </button>
          );
        })}
      </div>
      <span role="status" className="library-visually-hidden">
        showing {shown} of {filtered.length} channels.
      </span>
      <ol className="rack-rows">
        {filtered.slice(0, shown).map((channel) => (
          <RackChannel channel={channel} key={channel.position} />
        ))}
      </ol>
      {filtered.length > BATCH_SIZE && (
        <button
          className="library-button library-button--secondary"
          type="button"
          onClick={() =>
            setVisible(
              shown === filtered.length ? BATCH_SIZE : shown + BATCH_SIZE,
            )
          }
        >
          {shown === filtered.length
            ? "show fewer channels"
            : `show next ${Math.min(BATCH_SIZE, filtered.length - shown)} channels`}
        </button>
      )}
      <ReadingGuide title="Instrument identification">
        <p>
          Channels follow the saved order. A channel label can be renamed and
          does not identify its instrument.
        </p>
        <p>
          Filters use the instrument field. Only verified built-in classes are
          covered. Mixer effects and nested plugins are excluded.
        </p>
      </ReadingGuide>
    </div>
  );
}

function RackChannel({ channel }: { readonly channel: ProjectChannel }) {
  const [open, setOpen] = useState(false);
  const id = useId();
  const { name, instrument, position } = channel;
  return (
    <li className="rack-channel" data-source={source(instrument)}>
      <h6 aria-label={`channel ${position}`}>
        <button
          type="button"
          aria-expanded={open}
          aria-controls={id}
          onClick={() => setOpen(!open)}
        >
          <span className="rack-index">
            <span className="library-visually-hidden">channel </span>
            {String(position).padStart(2, "0")}
          </span>
          <InstrumentFigure instrument={instrument.value} />
          <span className="rack-route">
            <RackValue label="Channel label" detail={name} />
            <svg
              className="rack-patch"
              aria-hidden="true"
              viewBox="0 0 64 22"
              fill="none"
              stroke="currentColor"
              strokeWidth="1.5"
            >
              <circle cx="4" cy="17" r="3" />
              <path d="M7 17h17L36 5h21" />
              <circle cx="60" cy="5" r="3" />
            </svg>
            <RackValue label="Instrument" detail={instrument} />
          </span>
          <DisclosureIcon className="rack-chevron" />
        </button>
      </h6>
      <dl className="rack-inspector" id={id} hidden={!open}>
        <SourceDetail label="Channel label" detail={name} />
        <SourceDetail label="Instrument" detail={instrument} />
      </dl>
    </li>
  );
}

function RackValue({
  label,
  detail,
}: {
  readonly label: string;
  readonly detail: ChannelDetail;
}) {
  return (
    <span className="rack-value">
      <span className="rack-caption">
        <Mark kind={source(detail)} />
        {label}
        {detail.value !== null && (
          <span className="library-visually-hidden"> ({detail.status})</span>
        )}
        {detail.provenance && (
          <span className="rack-caution">{detail.provenance}</span>
        )}
      </span>
      <bdi className={detail.value === null ? "rack-missing" : undefined}>
        {detail.value === null ? detail.status : channelLabel(detail.value)}
      </bdi>
    </span>
  );
}

function SourceDetail({
  label,
  detail,
}: {
  readonly label: string;
  readonly detail: ChannelDetail;
}) {
  return (
    <div>
      <dt>
        {label}{" "}
        <span
          className={`project-details__badge project-details__badge--${detail.status}`}
        >
          {detail.status}
        </span>
      </dt>
      <dd>
        {detail.explanation ?? "Read from the saved project."}
        {detail.value && channelLabel(detail.value) !== detail.value && (
          <span> control characters are shown as escape codes.</span>
        )}
      </dd>
    </div>
  );
}
