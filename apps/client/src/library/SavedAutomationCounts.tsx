import type { ProjectAutomationCounts } from "./projectDetails";

const explanations = {
  unverified_build:
    "automation counts are unavailable for this saved FL Studio build.",
  unverified_layout:
    "automation counts are unavailable for this saved project layout.",
  not_saved: "this analysis did not save automation counts.",
};

export function SavedAutomationCounts({
  counts,
}: {
  readonly counts?: ProjectAutomationCounts | undefined;
}) {
  return (
    <section className="project-channels" aria-label="saved automation">
      <h5>saved automation</h5>
      {counts?.state === "available" ? (
        <>
          <dl className="project-details__facts">
            <div>
              <dt>saved automation clips</dt>
              <dd>{counts.objectCount}</dd>
            </div>
            <div>
              <dt>editable control points</dt>
              <dd>{counts.pointCount}</dd>
            </div>
          </dl>
          <p className="project-channels__note">
            totals include saved clips without a playlist placement.
          </p>
        </>
      ) : (
        <p>{explanations[counts?.state ?? "not_saved"]}</p>
      )}
    </section>
  );
}
