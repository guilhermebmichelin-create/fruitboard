import { memo } from "react";
import type { Album } from "./albumSession";
import { CoverIcon } from "../icons";
import { ink } from "./pressings";

function Print({ variant, seed }: { variant: number; seed: number }) {
  const phase = seed % 47;
  if (variant === 1 || variant === 2)
    return <i className={variant === 1 ? "optic-ring" : "optic-wave"} />;
  const paths: string[] = [];
  const layers = variant === 0 ? 27 : 38;
  for (let n = 0; n < layers; n++) {
    const t = n / (layers - 1);
    const path = [];
    for (let j = 0; j <= 90; j++) {
      const u = j / 90;
      const a = u * 2 * Math.PI;
      let x = 200,
        y = 200;
      if (variant === 0) {
        x = 20 + 360 * u;
        y =
          111 +
          185 * t +
          Math.sin(a * 1.55 - 1.2 * t + phase / 17) * 34 * (1 - 0.6 * t) +
          Math.cos(a + 0.8) * 12;
      } else if (variant === 3) {
        const b = 2.86 * t;
        const radius = 111 + 19 * Math.cos(3 * a + phase);
        x +=
          radius * Math.cos(a) * Math.cos(b) - 63 * Math.sin(a) * Math.sin(b);
        y +=
          radius * Math.cos(a) * Math.sin(b) + 63 * Math.sin(a) * Math.cos(b);
      } else if (variant === 4) {
        x = 15 + 370 * u;
        y =
          108 +
          t * 212 -
          91 *
            Math.exp(
              -(((u - 0.29 - 0.38 * t) / 0.145) ** 2 + ((t - 0.4) / 0.37) ** 2),
            ) +
          16 * Math.sin(2 * a + phase + t * 6);
      } else {
        const r = 51 + 84 * t + 12 * Math.sin(a * 6 + phase * 0.13 + 5 * t);
        x += Math.cos(a) * r;
        y += Math.sin(a) * r * 0.86 + Math.cos(a * 3 + phase * 0.2) * t * 25;
      }
      path.push((j ? "L" : "M") + x.toFixed(1) + " " + y.toFixed(1));
    }
    paths.push(path.join(""));
  }
  return (
    <svg
      className="jacket-plot"
      viewBox="0 0 400 400"
      fill="none"
      stroke="currentColor"
      strokeWidth={variant === 0 ? 2.35 : 1.35}
    >
      {variant === 4 && (
        <circle cx="251" cy="147" r="77" stroke="none" fill="var(--label)" />
      )}
      {paths.map((path, i) => (
        <path
          key={i}
          d={path}
          stroke={variant === 5 && i % 9 === 0 ? "var(--label)" : undefined}
        />
      ))}
      {variant === 5 && (
        <circle cx="200" cy="200" r="23" fill="var(--label)" stroke="none" />
      )}
    </svg>
  );
}

export const RecordSleeve = memo(function RecordSleeve({
  album,
}: {
  album: Album;
}) {
  const { title, cover } = album;
  const variant = cover && "print" in cover ? cover.print : 0;
  const seed = cover && "seed" in cover ? cover.seed : 0;
  return (
    <div
      aria-hidden="true"
      className="pressing"
      data-art={variant}
      style={ink(variant)}
    >
      <div className="press-disc">
        <i />
        <b />
      </div>
      <div className="press-cover">
        {!cover ? (
          <span className="missing-cover">
            <CoverIcon />
            No cover
          </span>
        ) : "url" in cover ? (
          <img alt="" src={cover.url} />
        ) : "owned" in cover ? (
          cover.thumbnailUrl ? (
            <img alt="" src={cover.thumbnailUrl} />
          ) : (
            <span className="missing-cover">
              <CoverIcon />
              Cover unavailable
            </span>
          )
        ) : (
          <>
            <Print variant={variant} seed={seed} />
            <div className="jacket-name">
              <bdi>{title}</bdi>
              <svg viewBox="0 0 54 24" stroke="currentColor" strokeWidth="3.6">
                {Array.from({ length: 9 }, (_, i) => (
                  <path
                    key={i}
                    d={`M${i * 6 + 3} 23v-${5 + ((((seed >> i) % 18) + 18) % 18)}`}
                  />
                ))}
              </svg>
            </div>
            <div className="jacket-code">
              <span>FB &nbsp;{String(seed % 1000).padStart(3, "0")}</span>
              <i />
              33 ⅓
            </div>
          </>
        )}
      </div>
    </div>
  );
});
