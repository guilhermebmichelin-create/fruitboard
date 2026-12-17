import { Fragment } from "react";
import { parseProjectNoteBody, type NoteInline } from "./projectNoteFormat";

/** Renders parsed inline nodes as plain React elements and text only. */
function NoteInlineContent({
  inline,
}: {
  readonly inline: readonly NoteInline[];
}) {
  return (
    <>
      {inline.map((node, index) => {
        if (node.kind === "bold") {
          return <strong key={index}>{node.text}</strong>;
        }
        if (node.kind === "italic") {
          return <em key={index}>{node.text}</em>;
        }
        return <Fragment key={index}>{node.text}</Fragment>;
      })}
    </>
  );
}

/**
 * The one formatted rendering of a project note body, shared by the
 * Board editor preview, the Project Detail saved view, stale-save
 * previews, and revision-history previews. It renders only the parsed
 * v2 subset (or literal v1 paragraph text) to headings, paragraphs,
 * lists, `strong`, and `em` elements. Stored text is never rendered as
 * HTML: link-like and HTML-like source stays visible literal text, no
 * anchor or image element is ever created, and no script can run.
 */
export function ProjectNoteBodyPreview({
  body,
  documentVersion,
}: {
  readonly body: string;
  readonly documentVersion: number;
}) {
  const blocks = parseProjectNoteBody(body, documentVersion);
  if (blocks.length === 0) return null;
  return (
    <div className="project-note-format">
      {blocks.map((block, blockIndex) => {
        if (block.kind === "heading") {
          return (
            <h3 key={blockIndex}>
              <NoteInlineContent inline={block.content} />
            </h3>
          );
        }
        if (block.kind === "bulletList") {
          return (
            <ul key={blockIndex}>
              {block.items.map((item, itemIndex) => (
                <li key={itemIndex}>
                  <NoteInlineContent inline={item} />
                </li>
              ))}
            </ul>
          );
        }
        if (block.kind === "numberedList") {
          return (
            <ol key={blockIndex}>
              {block.items.map((item, itemIndex) => (
                <li key={itemIndex}>
                  <NoteInlineContent inline={item} />
                </li>
              ))}
            </ol>
          );
        }
        return (
          <p key={blockIndex}>
            {block.lines.map((line, lineIndex) => (
              <Fragment key={lineIndex}>
                {lineIndex > 0 && <br />}
                <NoteInlineContent inline={line} />
              </Fragment>
            ))}
          </p>
        );
      })}
    </div>
  );
}
