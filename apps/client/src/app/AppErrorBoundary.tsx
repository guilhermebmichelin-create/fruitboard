import { Component, useEffect, useRef, type ReactNode } from "react";
import { ProjectDetailCorner } from "../project-detail/icons";

interface AppErrorBoundaryProps {
  readonly children: ReactNode;
}

interface AppErrorBoundaryState {
  readonly failed: boolean;
}

export function SafeApplicationError() {
  const headingRef = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    document.title = "application error · Fruitboard";
    headingRef.current?.focus();
  }, []);

  return (
    <main aria-labelledby="fatal-error-title" className="fatal-error">
      <section
        aria-labelledby="fatal-error-title"
        className="fatal-error__panel shell-state-frame projected-frame"
        role="alert"
      >
        <ProjectDetailCorner className="projected-frame__corner" />
        <p className="eyebrow">application error</p>
        <h1 id="fatal-error-title" ref={headingRef} tabIndex={-1}>
          Fruitboard needs to restart
        </h1>
        <p>the current view stopped safely. restart Fruitboard to continue.</p>
      </section>
    </main>
  );
}

export class AppErrorBoundary extends Component<
  AppErrorBoundaryProps,
  AppErrorBoundaryState
> {
  override state: AppErrorBoundaryState = { failed: false };

  static getDerivedStateFromError(): AppErrorBoundaryState {
    return { failed: true };
  }

  override render() {
    if (this.state.failed) {
      return <SafeApplicationError />;
    }

    return this.props.children;
  }
}
