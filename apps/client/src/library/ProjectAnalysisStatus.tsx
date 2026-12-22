import { ReadingGuide } from "../app/ReadingGuide";
import {
  ANALYSIS_LABELS,
  ANALYSIS_NOTES,
  ANALYSIS_REASONS,
  NO_REPORTED_ANALYSIS,
  type ProjectAnalysis,
} from "./projectAnalysis";

export function ProjectAnalysisStatus({
  analysis = NO_REPORTED_ANALYSIS,
  hasFacts,
}: {
  readonly analysis?: ProjectAnalysis | undefined;
  readonly hasFacts: boolean;
}) {
  const retained =
    hasFacts && !["complete", "not_reported"].includes(analysis.state);
  return (
    <div
      className="project-analysis"
      role="group"
      aria-label="last reported project analysis"
    >
      <h4>project analysis</h4>
      <p className="analysis-indicator" data-state={analysis.state}>
        <strong>{ANALYSIS_LABELS[analysis.state]}</strong>
      </p>
      {analysis.state !== "complete" && <p>{ANALYSIS_NOTES[analysis.state]}</p>}
      {analysis.state === "unsupported" &&
        analysis.savedVersion !== undefined && (
          <p>
            detected saved FL Studio version:{" "}
            <strong>{analysis.savedVersion}</strong>.
          </p>
        )}
      {analysis.attempts !== null && (
        <p className="analysis-attempts">
          <span aria-hidden="true">
            {[1, 2, 3].map((n) => (
              <i key={n} data-used={n <= (analysis.attempts ?? 0)} />
            ))}
          </span>
          attempts started: {analysis.attempts} of 3.
        </p>
      )}
      {analysis.reason !== null && <p>{ANALYSIS_REASONS[analysis.reason]}</p>}
      {retained && (
        <p>
          the saved facts still matched the scanned file when read. they are
          separate from this recorded attempt.
        </p>
      )}
      <ReadingGuide title="About this result">
        {analysis.state === "complete" && (
          <p>{ANALYSIS_NOTES[analysis.state]}</p>
        )}
        {analysis.state === "unsupported" && (
          <p>
            this build has not been verified by Fruitboard. this does not
            establish that the project is damaged or its format is incompatible.
            checking again with this parser does not add support for another
            build.
          </p>
        )}
        <p>
          last reported state. refresh details to check for a newer result.
          refresh reads saved results. it does not start another analysis
          attempt.
        </p>
      </ReadingGuide>
    </div>
  );
}
