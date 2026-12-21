// Oblique projection in instrument units. Controls and keys share the same
// deck plane. Vertical offsets are independent of the depth coordinate.
const plane = "matrix(1 .255 -.88 .59 194 49)";
const steps = (n: number) => Array.from({ length: n }, (_, i) => i);

function Dial({
  x,
  y,
  turn,
  lifted = false,
}: {
  x: number;
  y: number;
  turn: number;
  lifted?: boolean;
}) {
  const cx = 194 + x - 0.88 * y;
  const cy = 49 + 0.255 * x + 0.59 * y;
  return (
    <g transform={`translate(${cx} ${cy})`}>
      <ellipse rx="22" ry="12.5" />
      <ellipse rx="25" ry="14" strokeDasharray="1 3" />
      {lifted && (
        <g>
          <path d="M-5 0v-13h10V0Q0 4-5 0Z" fill="var(--deck)" />
          <ellipse cy="-13" rx="5" ry="2.7" />
          <path d="M-17 -2V-41M17 -2V-41" strokeDasharray="3 4" />
        </g>
      )}
      <g transform={lifted ? "translate(0 -35)" : undefined}>
        <path d="M-17 0a17 10 0 0 0 34 0v-19h-34Z" fill="var(--deck)" />
        {steps(11).map((i) => {
          const a = ((i + 1) * Math.PI) / 12;
          const v = 10 * Math.sin(a);
          return (
            <path
              key={i}
              d={`M${17 * Math.cos(a)} ${v - 2}v-14`}
              opacity=".55"
              strokeWidth=".75"
            />
          );
        })}
        <ellipse cy="-19" rx="17" ry="10" fill="var(--deck)" />
        <ellipse cy="-19" rx="14" ry="8" strokeWidth=".7" />
        <path
          d={`M0 -19l${Math.cos(turn) * 16} ${Math.sin(turn) * 9}`}
          strokeWidth="2.8"
        />
      </g>
    </g>
  );
}

function Key({
  x,
  y,
  w,
  h,
  depth,
  bright = false,
}: {
  x: number;
  y: number;
  w: number;
  h: number;
  depth: number;
  bright?: boolean;
}) {
  // Offset the upper face in projected pixels without skewing the side walls.
  const dx = (0.88 * depth) / (0.59 + 0.88 * 0.255),
    dy = dx / 0.88;
  return (
    <g transform={`translate(${x} ${y})`} fill="var(--deck)">
      <path d={`M0 0v${h}h${w}l${-dx} ${-dy}h${-w}v${-h}Z`} />
      <path d={`M0 ${h}l${-dx} ${-dy}`} />
      <rect
        x={-dx}
        y={-dy}
        width={w}
        height={h}
        rx="2"
        fill={bright ? "currentColor" : "var(--deck)"}
      />
    </g>
  );
}

export function Instrument() {
  return (
    <svg
      className="instrument"
      aria-hidden="true"
      viewBox="0 0 692 310"
      fill="none"
      stroke="currentColor"
      strokeWidth="1.3"
      strokeLinejoin="round"
      strokeLinecap="round"
    >
      <defs>
        <pattern id="grille" width="6" height="6" patternUnits="userSpaceOnUse">
          <circle cx="3" cy="3" r="1.15" stroke="none" fill="currentColor" />
        </pattern>
      </defs>
      <g className="instrument-guides">
        <path d="M15 136 550 272M110 26l555 142M23 162 250 10M428 278l244-164M45 194l406 104M37 174v29m412 60v42M36 192l9-5m399 114 11-6" />
        <path
          d="M71 169V54h78M306 69V25h-87M566 179v63h85M590 136V81h64"
          strokeDasharray="4 4"
        />
        <path d="M23 34h12m-6-6v12M657 270h12m-6-6v12M23 269h12m-6-6v12M657 34h12m-6-6v12" />
      </g>
      <g
        fill="currentColor"
        stroke="none"
        fontFamily="var(--font-family-mono)"
        fontSize="10"
        letterSpacing="1"
      >
        <text x="73" y="46">
          01 / KEYS
        </text>
        <text x="219" y="17">
          02 / SIGNAL
        </text>
        <text x="584" y="74">
          03 / CTRL
        </text>
        <text x="576" y="255">
          FB–01
        </text>
      </g>
      <g className="instrument-body">
        <path
          d="M44.4 149.3v21l430 109.65 149.6-100.3v-21Z"
          fill="var(--deck)"
        />
        <path d="M44 163l430 110 150-101M474 259v21" />
        <g transform={plane} fill="var(--deck)">
          <rect width="430" height="170" rx="4" />
          <rect x="5" y="5" width="420" height="160" rx="3" strokeWidth=".7" />
          <rect
            x="12"
            y="12"
            width="72"
            height="62"
            rx="5"
            fill="url(#grille)"
          />
          <rect x="91" y="12" width="115" height="62" rx="4" />
          <rect x="96" y="17" width="105" height="52" rx="2" strokeWidth=".8" />
          <path d="M98 42h102m-52-22v45" strokeDasharray="1 3" opacity=".65" />
          <path
            d="M99 43c15 0 15-18 24-18s15 34 25 34 10-34 20-34 11 18 29 18"
            stroke="var(--signal)"
            strokeWidth="2.8"
          />
          <g strokeWidth=".8">
            {steps(4).map((i) => (
              <path key={i} d={`M${224 + 52 * i} 65h26m-26 4h12`} />
            ))}
          </g>
          <path d="M10 79H420M10 108h410" />
          {steps(20).map((i) => (
            <Key
              key={i}
              x={15 + i * 20.2}
              y={87}
              w={16}
              h={15}
              depth={4}
              bright={i === 4 || i === 17}
            />
          ))}
          {steps(21).map((i) => (
            <Key key={i} x={14 + i * 19.3} y={116} w={17.5} h={45} depth={7} />
          ))}
          {steps(20)
            .filter((i) => ![2, 6].includes(i % 7))
            .map((i) => (
              <Key key={i} x={28 + i * 19.3} y={116} w={11} h={25} depth={14} />
            ))}
        </g>
        {steps(4).map((i) => (
          <Dial
            key={i}
            x={237 + i * 52}
            y={39}
            turn={i * 1.4 - 2.1}
            lifted={i === 2}
          />
        ))}
        <g transform="matrix(1 .255 0 1 44 149)">
          <path d="M12 10h19m6 0h4M381 11h12m5 0h20" />
          <circle cx="366" cy="10" r="3" />
          {steps(11).map((i) => (
            <path key={i} d={`M${56 + i * 5} 9v3`} />
          ))}
        </g>
        <g transform="matrix(1 -.67 0 1 474 259)">
          {steps(3).map((i) => (
            <circle key={i} cx={21 + 16 * i} cy={10} r="4.5" />
          ))}
          <rect x="69" y="7" width="20" height="6" rx="2" />
          <path d="M108 10h21" />
        </g>
      </g>
    </svg>
  );
}
