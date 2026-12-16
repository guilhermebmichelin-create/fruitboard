import type { ReactNode } from "react";
import type { StripReading } from "./projectStripModel";

const sealWord = (reading: StripReading): string =>
  reading.seal === "unverified"
    ? (reading.statusWord ?? "unverified")
    : reading.seal;

export function ProjectStrip({
  ordinal,
  readings,
  qualifier,
  secondary,
  title,
  variant,
}: {
  readonly ordinal?: string | undefined;
  readonly readings: readonly StripReading[];
  readonly qualifier?: string | undefined;
  readonly secondary?: ReactNode;
  readonly title?: string | undefined;
  readonly variant: "row" | "expanded" | "folded";
}) {
  return (
    <div className={`project-strip project-strip--${variant}`} title={title}>
      {ordinal !== undefined && (
        <span className="project-strip__ordinal" aria-hidden="true">
          {ordinal}
        </span>
      )}
      <ul className="project-strip__readings">
        {readings.map((item) => (
          <li className="project-strip__reading" key={item.label}>
            <span className="project-strip__label">{item.label}</span>{" "}
            <span className="project-strip__value">
              {item.value === null ? (
                <>
                  —
                  <span className="library-visually-hidden">
                    {" "}
                    no verified value, {sealWord(item)}
                  </span>
                </>
              ) : (
                <>
                  {item.value}
                  {item.unit !== undefined && (
                    <>
                      {" "}
                      <span aria-hidden="true">{item.unit}</span>
                      <span className="library-visually-hidden">
                        {" "}
                        {item.spokenUnit}
                      </span>
                    </>
                  )}
                </>
              )}
            </span>{" "}
            <span
              className={`project-strip__seal project-strip__seal--${item.seal}`}
            >
              {sealWord(item)}
            </span>
          </li>
        ))}
      </ul>
      {qualifier !== undefined && (
        <span className="project-strip__qualifier">{qualifier}</span>
      )}
      {secondary}
    </div>
  );
}
