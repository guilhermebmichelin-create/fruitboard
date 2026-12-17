import type { ComponentType } from "react";
import type { PictogramProps } from "../icons";

export type AppIconValue = ComponentType<PictogramProps>;

interface AppIconProps {
  readonly icon: AppIconValue;
  readonly size?: "small" | "medium" | "large";
}

/** The approved drawings own their 1.25px non-scaling stroke weight. */
export function AppIcon({ icon: Icon, size = "medium" }: AppIconProps) {
  return <Icon className={`app-icon app-icon--${size}`} />;
}
