import type { ComponentType } from "react";

type DecorativeIconProps = {
  readonly className?: string | undefined;
  readonly focusable?: number | string | boolean | undefined;
  readonly "aria-hidden"?: boolean | "true" | "false" | undefined;
};

export type AppIconValue = ComponentType<DecorativeIconProps>;

interface AppIconProps {
  readonly icon: AppIconValue;
  readonly size?: "small" | "medium" | "large";
}

export function AppIcon({ icon: Icon, size = "medium" }: AppIconProps) {
  return (
    <Icon
      aria-hidden="true"
      className={`app-icon app-icon--${size}`}
      focusable="false"
    />
  );
}
