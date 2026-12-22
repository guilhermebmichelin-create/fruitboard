import type { ReactNode } from "react";
import { DisclosureIcon } from "../icons";

export function ReadingGuide({
  title,
  children,
}: {
  readonly title: string;
  readonly children: ReactNode;
}) {
  return (
    <details className="reading-guide">
      <summary>
        <svg
          aria-hidden="true"
          viewBox="0 0 20 20"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.5"
        >
          <circle cx="10" cy="10" r="8" />
          <path d="M10 9v5M10 5.5v1.6" />
        </svg>
        {title}
        <DisclosureIcon />
      </summary>
      <div className="reading-guide__body">{children}</div>
    </details>
  );
}
