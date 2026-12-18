import { useRef, useState } from "react";
import type { BoardAdapter } from "./contracts";

export function useProjectArchive(adapter: BoardAdapter | undefined) {
  const inFlight = useRef(false);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function setArchived(projectFileId: string, archived: boolean) {
    if (adapter === undefined || inFlight.current) return false;
    inFlight.current = true;
    setPending(true);
    setError(null);
    try {
      await adapter.setProjectArchived(projectFileId, archived);
      return true;
    } catch {
      setError(
        archived
          ? "Could not archive the project. Try again."
          : "Could not restore the project. Try again.",
      );
      return false;
    } finally {
      inFlight.current = false;
      setPending(false);
    }
  }

  return { pending, error, setArchived };
}
