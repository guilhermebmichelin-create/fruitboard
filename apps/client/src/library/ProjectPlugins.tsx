import { ReadingGuide } from "../app/ReadingGuide";
import { useState } from "react";
import { channelLabel } from "./projectDetails";
import {
  PLUGIN_REASON_COPY,
  type ProjectPluginDetail,
  type ProjectPluginReferences,
} from "./pluginReferences";

export function PluginField({
  label,
  detail,
}: {
  readonly label: string;
  readonly detail: ProjectPluginDetail;
}) {
  return (
    <div>
      <dt>{label}</dt>
      <dd>
        <span
          className={`project-details__badge project-details__badge--${detail.status}`}
        >
          {detail.status}
        </span>
        {detail.value === null ? (
          <p>{PLUGIN_REASON_COPY[detail.reason]}</p>
        ) : (
          <p className="project-plugins__text">
            <bdi>{channelLabel(detail.value)}</bdi>
          </p>
        )}
        {detail.status === "inferred" && (
          <ReadingGuide title="Why inferred?">
            <p>
              high confidence. default Sampler name for this verified saved
              build; no class name was stored.
            </p>
          </ReadingGuide>
        )}
      </dd>
    </div>
  );
}
export function ProjectPlugins({
  plugins,
}: {
  readonly plugins: ProjectPluginReferences | undefined;
}) {
  const [visible, setVisible] = useState(20);
  const shown = Math.min(visible, plugins?.items.length ?? 0);
  return (
    <section className="project-plugins">
      <h5>plugin references</h5>
      <ReadingGuide title="Saved references · installation unchecked">
        <p>
          these are top-level references saved in the project, in reference
          order. Fruitboard has not checked plugin installation or availability.
          this list may omit nested plugins and does not establish complete
          plugin coverage.
        </p>
        <p>
          control characters in saved text are shown as escape codes. reference
          positions are not channel numbers or stable plugin IDs.
        </p>
        {plugins && plugins.items.length > 0 && (
          <p>
            {plugins.items.length} saved plugin{" "}
            {plugins.items.length === 1 ? "reference" : "references"}.
            duplicates are kept; this is not a count of unique plugins.
          </p>
        )}
      </ReadingGuide>
      {plugins === undefined ? (
        <p>
          this version of the app did not report plugin references for this
          result.
        </p>
      ) : plugins.items.length === 0 ? (
        <p>
          no top-level plugin references were saved in this result. this does
          not prove the project uses no plugins.
        </p>
      ) : (
        <>
          <p role="status">
            showing {shown} of {plugins.items.length} plugin references.
          </p>
          <ol className="project-plugins__list">
            {plugins.items.slice(0, shown).map((item) => (
              <li key={item.position}>
                <h6>plugin reference {item.position}</h6>
                <dl className="project-details__facts">
                  <PluginField label="name" detail={item.name} />
                  <PluginField label="saved class" detail={item.className} />
                  <PluginField label="vendor" detail={item.vendor} />
                </dl>
              </li>
            ))}
          </ol>
          {plugins.items.length > 20 && (
            <button
              type="button"
              className="library-button library-button--secondary"
              onClick={() =>
                setVisible(shown === plugins.items.length ? 20 : shown + 20)
              }
            >
              {shown === plugins.items.length
                ? "show fewer plugin references"
                : `show next ${Math.min(20, plugins.items.length - shown)} plugin references`}
            </button>
          )}
        </>
      )}
    </section>
  );
}
