import type { ComponentPropsWithoutRef } from "react";

type DateInputProps = Omit<ComponentPropsWithoutRef<"input">, "type">;

export function DateInput(props: DateInputProps) {
  return (
    <span className="date-input">
      <input {...props} type="date" />
    </span>
  );
}
