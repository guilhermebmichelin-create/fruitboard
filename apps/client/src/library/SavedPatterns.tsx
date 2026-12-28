import { ReadingGuide } from "../app/ReadingGuide";
import { useState } from "react";
import { channelLabel } from "./projectDetails";
import type { ProjectChannel } from "./projectDetails";
import { SavedNoteSequence } from "./SavedNoteSequence";
import type { ProjectNoteSequences } from "./projectNoteSequences";
import {
  PATTERN_REASONS,
  type ProjectPatterns as Patterns,
} from "./projectPatterns";
import {
  NOTE_COUNT_REASONS,
  type ProjectPatternNotes,
} from "./projectPatternNotes";

const BATCH_SIZE = 20;
export function ProjectPatterns({
  patterns,
  notes,
  sequences,
  channels = [],
}: {
  readonly patterns?: Patterns | undefined;
  readonly notes?: ProjectPatternNotes | undefined;
  readonly sequences?: ProjectNoteSequences | undefined;
  readonly channels?: readonly ProjectChannel[] | undefined;
}) {
  const [visible, setVisible] = useState(BATCH_SIZE);
  if (!patterns || patterns.state !== "available") {
    const reason = patterns?.reason ?? "not_saved";
    return (
      <section className="project-channels">
        <h5>saved patterns</h5>
        <p>{PATTERN_REASONS[reason]}</p>
      </section>
    );
  }
  const shown = Math.min(visible, patterns.count);
  return (
    <section className="project-channels pattern-bank">
      <h5 className="library-visually-hidden">saved patterns</h5>
      <ReadingGuide title="How patterns are counted">
        <p>
          counts describe distinct stored patterns, not Playlist placements.
          saved pattern IDs can have gaps. saved note records include slide
          notes and steps, even entries that may not sound. reusing a pattern in
          the Playlist does not increase its saved note-record count.
        </p>
      </ReadingGuide>
      <p
        role="status"
        className={
          shown === patterns.count ? "library-visually-hidden" : undefined
        }
      >
        showing {shown} of {patterns.count} saved patterns.
      </p>
      <ol className="project-channels__list">
        {patterns.items.slice(0, shown).map((pattern, index) => {
          const noteCount =
            notes?.state === "available"
              ? notes.items[index]?.noteCount
              : undefined;
          const value = pattern.name.value;
          const text =
            value === null
              ? "no saved name"
              : value.length === 0
                ? "empty saved name"
                : channelLabel(value);
          return (
            <li key={pattern.patternId}>
              <div className="pattern-identity">
                <h6>pattern {pattern.patternId}</h6>
                <dl className="project-details__facts">
                  <div>
                    <dt>saved name</dt>
                    <dd>
                      <div className="project-details__value">
                        <strong>
                          <bdi>{text}</bdi>
                        </strong>
                        <span
                          className={`project-details__badge project-details__badge--${pattern.name.status}`}
                        >
                          {pattern.name.status}
                        </span>
                      </div>
                      {value !== null && value.length > 0 && text !== value && (
                        <p>control characters are shown as escape codes.</p>
                      )}
                    </dd>
                  </div>
                  <div>
                    <dt>saved note records</dt>
                    <dd>
                      {noteCount?.status === "extracted" ? (
                        <strong>
                          {noteCount.value.toLocaleString("en-US")}
                        </strong>
                      ) : (
                        <p>
                          {
                            NOTE_COUNT_REASONS[
                              noteCount?.reason ??
                                (notes?.state !== "available"
                                  ? notes?.reason
                                  : undefined) ??
                                "not_saved"
                            ]
                          }
                        </p>
                      )}
                    </dd>
                  </div>
                </dl>
              </div>
              <SavedNoteSequence
                savedCount={
                  noteCount?.status === "extracted"
                    ? noteCount.value
                    : undefined
                }
                patternId={pattern.patternId}
                channels={channels}
                sequence={
                  sequences?.state === "available"
                    ? sequences.items[index]?.sequence
                    : undefined
                }
                reason={
                  sequences?.state !== "available"
                    ? sequences?.reason
                    : undefined
                }
              />
            </li>
          );
        })}
      </ol>
      {patterns.count > BATCH_SIZE && (
        <button
          className="library-button library-button--secondary"
          type="button"
          onClick={() =>
            setVisible(
              shown === patterns.count
                ? BATCH_SIZE
                : Math.min(visible + BATCH_SIZE, patterns.count),
            )
          }
        >
          {shown === patterns.count
            ? "show fewer patterns"
            : `show next ${Math.min(BATCH_SIZE, patterns.count - shown)} patterns`}
        </button>
      )}
    </section>
  );
}
