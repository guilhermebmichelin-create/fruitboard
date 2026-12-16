import { useState } from "react";
import type { ProjectChannel } from "./projectDetails";
import { channelLabel } from "./projectDetails";
import {
  NOTE_SEQUENCE_REASONS,
  type SavedNoteSequence as Sequence,
} from "./projectNoteSequences";

const BATCH_SIZE = 64;
export function SavedNoteSequence({
  patternId,
  sequence,
  channels,
  reason,
}: {
  readonly patternId: number;
  readonly sequence?: Sequence | undefined;
  readonly channels: readonly ProjectChannel[];
  readonly reason?: keyof typeof NOTE_SEQUENCE_REASONS | undefined;
}) {
  const [visible, setVisible] = useState(BATCH_SIZE);
  const records =
    sequence?.status === "extracted" ? sequence.records : undefined;
  const shown = Math.min(visible, records?.length ?? 0);
  const missingReason =
    sequence?.status === "extracted" ? reason : (sequence?.reason ?? reason);
  return (
    <details className="project-note-sequence">
      <summary>saved note sequence for pattern {patternId}</summary>
      {!records ? (
        <p>{NOTE_SEQUENCE_REASONS[missingReason ?? "not_saved"]}</p>
      ) : (
        <>
          <p>
            pattern-local ticks, 96 PPQ. key and velocity are raw saved numbers.
            these details cover qualified ordinary records only. saved note
            counts can include other record kinds.
          </p>
          <p role="status">
            showing {shown} of {records.length} saved records.
          </p>
          {channels.map((channel, index) => {
            // Disclosure selects source records before grouping; ordering and
            // duplicate ordinals remain intact within each channel.
            const notes = records
              .slice(0, shown)
              .filter((note) => note.channelIndex === index);
            if (notes.length === 0) return null;
            const name = channel.name.value;
            const label =
              name === null
                ? "no saved channel name"
                : name.length === 0
                  ? "empty saved channel name"
                  : channelLabel(name);
            return (
              <section
                key={channel.position}
                aria-label={`pattern ${patternId}, channel ${channel.position} note records`}
              >
                <p>
                  <strong>
                    channel {channel.position} · <bdi>{label}</bdi>
                  </strong>
                </p>
                {name !== null && label !== name && name.length > 0 && (
                  <p>control characters are shown as escape codes.</p>
                )}
                <ol className="project-note-sequence__records">
                  {notes.map((note) => (
                    <li key={note.ordinal} value={note.ordinal + 1}>
                      <p>
                        <strong>saved record {note.ordinal + 1}</strong>
                      </p>
                      <dl className="project-details__facts">
                        <div>
                          <dt>saved key</dt>
                          <dd>{note.savedKey}</dd>
                        </div>
                        <div>
                          <dt>start tick</dt>
                          <dd>{note.startTick}</dd>
                        </div>
                        <div>
                          <dt>duration ticks</dt>
                          <dd>{note.durationTick}</dd>
                        </div>
                        <div>
                          <dt>stored velocity byte</dt>
                          <dd>{note.storedVelocityByte}</dd>
                        </div>
                      </dl>
                    </li>
                  ))}
                </ol>
              </section>
            );
          })}
          {records.length > BATCH_SIZE && (
            <button
              className="library-button library-button--secondary"
              type="button"
              aria-label={`${
                shown === records.length
                  ? "show fewer notes"
                  : `show next ${Math.min(BATCH_SIZE, records.length - shown)} notes`
              } for pattern ${patternId}`}
              onClick={() =>
                setVisible(
                  shown === records.length
                    ? BATCH_SIZE
                    : Math.min(visible + BATCH_SIZE, records.length),
                )
              }
            >
              {shown === records.length
                ? "show fewer notes"
                : `show next ${Math.min(BATCH_SIZE, records.length - shown)} notes`}
            </button>
          )}
        </>
      )}
    </details>
  );
}
