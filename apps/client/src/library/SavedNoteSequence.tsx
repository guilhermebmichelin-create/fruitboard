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

function NoteRoll({
  notes,
  end,
}: {
  readonly notes: readonly SavedNoteRecord[];
  readonly end: number;
}) {
  const keys = notes.map((note) => note.savedKey);
  const high = Math.max(...keys);
  const low = Math.min(...keys);
  const rows = Math.max(8, high - low + 3);
  const middle = (high + low) / 2;
  return (
    <div className="note-roll">
      <svg
        role="img"
        aria-label={`${notes.length} saved records, keys ${low}–${high}, timeline 0–${end} ticks`}
      >
        {notes.map((note) => (
          <rect
            key={note.ordinal}
            x={`${(note.startTick / end) * 100}%`}
            y={`${50 + ((middle - note.savedKey - 0.4) * 100) / rows}%`}
            width={`${(note.durationTick / end) * 100}%`}
            height={`${80 / rows}%`}
            rx="1.5"
          >
            <title>{`Key ${note.savedKey} · start ${note.startTick} · ${note.durationTick} ticks`}</title>
          </rect>
        ))}
      </svg>
      <div aria-hidden="true">
        <span>0</span>
        <span>{low === high ? `Key ${low}` : `Keys ${low}–${high}`}</span>
        <span>{end} ticks</span>
      </div>
    </div>
  );
}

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
                </p>
                <NoteRoll notes={notes} end={end} />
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
          <ReadingGuide title="Reading the piano roll">
            <p>
              Time runs left to right. Higher blocks mean higher keys within
              each channel. Each block spans the saved duration. Overlapping
              notes can coincide.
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
