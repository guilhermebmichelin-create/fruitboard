export type AlbumVersion = { id: string; name: string | undefined };

// Source names may contain paths. Only their final component is displayed.
export function displayName(name: string | undefined) {
  return (
    name
      ?.split(/[\\/]/)
      .at(-1)
      ?.replace(/\p{Cc}/gu, "")
      .trim() || undefined
  );
}

// Number duplicate names and keep identifiers out of the displayed labels.
export function versionLabels(
  versions: readonly AlbumVersion[],
  protectedIds: readonly string[] = [],
) {
  const ids = new Set([
    ...protectedIds,
    ...versions.map((version) => version.id),
  ]);
  const labels = versions.map(({ name }, index) => {
    const basename = displayName(name);
    return !basename || ids.has(basename) ? "Version " + (index + 1) : basename;
  });
  const counts = new Map<string, number>();
  for (const label of labels) counts.set(label, (counts.get(label) ?? 0) + 1);
  return labels.map((label, index) =>
    (counts.get(label) ?? 0) > 1 ? label + " · Version " + (index + 1) : label,
  );
}
