// Deterministic cover art, never a claim about the file's audio or tempo.
export function Cover({ id }: { readonly id: string }) {
  let seed = 0;
  for (const c of id) seed = (seed * 31 + c.charCodeAt(0)) >>> 0;
  const motif = seed % 6;
  return (
    <svg
      aria-hidden="true"
      className="cover"
      data-motif={motif}
      viewBox="0 0 40 40"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.3"
    >
      {motif === 0 &&
        Array.from({ length: 6 }, (_, i) => (
          <circle key={i} cx={13 + i * 2.8} cy="20" r="10" />
        ))}
      {motif === 1 &&
        Array.from({ length: 5 }, (_, i) => (
          <path
            key={i}
            d={`M5 ${27 - i * 4} 20 ${34 - i * 4} 35 ${27 - i * 4} 20 ${20 - i * 4}Z`}
          />
        ))}
      {motif === 2 &&
        Array.from({ length: 25 }, (_, i) => (
          <circle
            key={i}
            fill="currentColor"
            stroke="none"
            cx={8 + (i % 5) * 6}
            cy={8 + Math.floor(i / 5) * 6}
            r={i % 6 === 0 ? 2.9 : 1.55}
          />
        ))}
      {motif === 3 &&
        Array.from({ length: 5 }, (_, i) => (
          <rect key={i} x={6 + i * 3} y={6 + i * 3} width="16" height="16" />
        ))}
      {motif === 4 &&
        Array.from({ length: 8 }, (_, i) => (
          <ellipse
            key={i}
            cx="20"
            cy="20"
            rx="14"
            ry="5"
            transform={`rotate(${i * 22.5} 20 20)`}
          />
        ))}
      {motif === 5 &&
        Array.from({ length: 5 }, (_, i) => (
          <path key={i} d={`M5 ${13 + 4 * i}q7 -16 15 0t15 0`} />
        ))}
    </svg>
  );
}
