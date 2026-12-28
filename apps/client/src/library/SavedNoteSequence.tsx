import { NoteRoll } from "./NoteRoll";
import { useState } from "react";
import { ReadingGuide } from "../app/ReadingGuide";
import type { ProjectChannel } from "./projectDetails";
import { channelLabel } from "./projectDetails";
import {
  NOTE_SEQUENCE_REASONS,
  type SavedNoteRecord,
  type SavedNoteSequence as Sequence,
} from "./projectNoteSequences";

const BATCH_SIZE = 64;

export function SavedNoteSequence({
  patternId,
  savedCount,
  sequence,
  channels,
  reason,
}: {
  readonly savedCount?: number | undefined;
  readonly patternId: number;
  readonly sequence?: Sequence | undefined;
  readonly channels: readonly ProjectChannel[];
  readonly reason?: keyof typeof NOTE_SEQUENCE_REASONS | undefined;
}) {
  const [visible, setVisible] = useState(BATCH_SIZE);
  const [depth, setDepth] = useState(true);
  const [focus, inspect] = useState<SavedNoteRecord | null>(null);
  const records =
    sequence?.status === "extracted" ? sequence.records : undefined;
  const omitted =
    sequence?.status === "extracted" ? (sequence.omittedCount ?? 0) : 0;
  const shown = Math.min(visible, records?.length ?? 0);
  // A common time axis keeps simultaneous notes aligned across channels.
  const byChannel = new Map<number, SavedNoteRecord[]>();
  let end = 1;
  for (const note of records?.slice(0, shown) ?? []) {
    const group = byChannel.get(note.channelIndex);
    if (group) group.push(note);
    else byChannel.set(note.channelIndex, [note]);
    end = Math.max(end, note.startTick + note.durationTick);
  }
  const current = focus && records?.includes(focus) ? focus : null;
  function step(direction: number) {
    if (!records || !shown) return;
    const index = current ? records.indexOf(current) : direction > 0 ? -1 : 0;
    inspect(records[(index + direction + shown) % shown] ?? null);
  }
  const missingReason =
    sequence?.status === "extracted" ? reason : (sequence?.reason ?? reason);
  return (
    <details className="project-note-sequence">
      <summary>saved note sequence for pattern {patternId}</summary>
      {!records ? (
        <p>{NOTE_SEQUENCE_REASONS[missingReason ?? "not_saved"]}</p>
      ) : (
        <>
          {savedCount !== undefined &&
            savedCount > records.length + omitted && (
              <p>
                Only the first {records.length + omitted} of {savedCount} saved
                records are included in the preview.
              </p>
            )}
          {omitted > 0 && (
            <p>Unsupported records omitted from this preview: {omitted}.</p>
          )}
          <p
            role="status"
            className={
              shown === records.length ? "library-visually-hidden" : undefined
            }
          >
            showing {shown} of {savedCount ?? records.length} saved records.
          </p>
          {shown > 0 && (
            <div className="roll-console">
              <div className="roll-switch">
                <button
                  className="roll-mode"
                  type="button"
                  aria-pressed={depth}
                  aria-label="3D velocity"
                  onClick={() => setDepth(!depth)}
                >
                  <svg
                    viewBox="0 0 22 22"
                    width="19"
                    height="19"
                    fill="none"
                    stroke="currentColor"
                    aria-hidden="true"
                  >
                    <path d="M2 6 11 2l9 4v10l-9 4-9-4ZM2 6l9 4 9-4M11 10v10" />
                  </svg>
                  3D velocity
                </button>
                <span>96 PPQ</span>
              </div>
              <div className="roll-readout" aria-live="polite">
                {current ? (
                  <>
                    <b>#{current.ordinal + 1}</b>
                    <span>Key {current.savedKey}</span>
                    <span>Tick {current.startTick}</span>
                    <span>Length {current.durationTick}</span>
                    <span>Vel {current.storedVelocityByte}</span>
                  </>
                ) : (
                  <span>Select a note to inspect its values</span>
                )}
              </div>
              <div className="roll-steps">
                <button
                  type="button"
                  aria-label="Previous saved note"
                  onClick={() => step(-1)}
                >
                  <svg
                    aria-hidden="true"
                    width="16"
                    height="16"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.5"
                  >
                    <path d="m7 3-5 5 5 5M2 8h12" />
                  </svg>
                </button>
                <button
                  type="button"
                  aria-label="Next saved note"
                  onClick={() => step(1)}
                >
                  <svg
                    aria-hidden="true"
                    width="16"
                    height="16"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="1.5"
                  >
                    <path d="m9 3 5 5-5 5M2 8h12" />
                  </svg>
                </button>
              </div>
            </div>
          )}
          {channels.map((channel, index) => {
            const notes = byChannel.get(index);
            if (!notes) return null;
            const name = channel.name.value;
            const label =
              name === null
                ? "no saved channel name"
                : name.length === 0
                  ? "empty saved channel name"
                  : channelLabel(name);
            return (
              <section key={channel.position}>
                <p
                  role="heading"
                  aria-level={7}
                  aria-label={`pattern ${patternId}, channel ${channel.position} - ${label} note records`}
                >
                  <span>CH {String(channel.position).padStart(2, "0")}</span>
                  <bdi>{label}</bdi>
                  <small>
                    Keys {Math.min(...notes.map((n) => n.savedKey))}–
                    {Math.max(...notes.map((n) => n.savedKey))}
                  </small>
                </p>
                <NoteRoll
                  notes={notes}
                  end={end}
                  focus={current}
                  inspect={inspect}
                  depth={depth}
                />
                {name !== null && label !== name && name.length > 0 && (
                  <p>control characters are shown as escape codes.</p>
                )}
                <details className="note-values">
                  <summary>Record values ({notes.length})</summary>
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
                </details>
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
              onClick={() => {
                inspect(null);
                setVisible(
                  shown === records.length
                    ? BATCH_SIZE
                    : Math.min(visible + BATCH_SIZE, records.length),
                );
              }}
            >
              {shown === records.length
                ? "show fewer notes"
                : `show next ${Math.min(BATCH_SIZE, records.length - shown)} notes`}
            </button>
          )}
          <ReadingGuide title="Reading the piano roll">
            <p>
              Time runs left to right. Higher blocks mean higher keys within
              each channel. Each block spans the saved duration. Overlapping
              notes can coincide. In 3D, depth shows the stored velocity byte.
              The front edge marks the exact start. The vertical line follows
              that tick across channels.
            </p>
            <p>
              pattern-local ticks, 96 PPQ. key and velocity are raw saved
              numbers. these details cover qualified ordinary records only.
              saved note counts can include other record kinds.
            </p>
          </ReadingGuide>
        </>
      )}
    </details>
  );
}
