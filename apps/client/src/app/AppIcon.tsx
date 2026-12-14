import type { ComponentType } from "react";
import type { LucideIcon } from "lucide-react";

export type AppIconValue =
  | LucideIcon
  | ComponentType<{
      readonly className?: string;
      readonly strokeWidth?: number | string;
      readonly focusable?: number | string | boolean;
      readonly "aria-hidden"?: boolean | "true" | "false";
    }>;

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
      strokeWidth={1.8}
    />
  );
}
