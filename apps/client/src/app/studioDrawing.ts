type Point = [x: number, y: number, z: number];
type Track = {
  label: string;
  color: string;
  count: number;
  highlighted: boolean;
};

export function drawStudio(
  ctx: CanvasRenderingContext2D,
  yaw: number,
  pitch: number,
  zoom: number,
  tracks: Track[],
  ink: string,
  guide: string,
  dark: string,
  surface: string,
) {
  // The open wall faces +Z. Project every vertex from the same camera,
  // including the keys, speaker cones and the data on the screen.
  const c = Math.cos(yaw),
    s = Math.sin(yaw);
  const cp = Math.cos(pitch),
    sp = Math.sin(pitch);
  function project([x, y, z]: Point) {
    const depth = x * s + z * c;
    const height = y - 87;
    const k = 1250 / (1250 - depth * cp - height * sp);
    return [(x * c - z * s) * k, (depth * sp - height * cp) * k] as const;
  }
  const floor: Point[] = [
    [-282, 0, -118],
    [282, 0, -118],
    [282, 0, 122],
    [-282, 0, 122],
  ];
  const bounds = [
    ...floor,
    [-282, 188, -118],
    [282, 188, -118],
    [-282, 188, 122],
  ] as Point[];
  const corners = bounds.map(project);
  const left = Math.min(...corners.map((p) => p[0])),
    right = Math.max(...corners.map((p) => p[0]));
  const top = Math.min(...corners.map((p) => p[1])),
    bottom = Math.max(...corners.map((p) => p[1]));
  const width = ctx.canvas.width,
    height = ctx.canvas.height;
  const wide = Math.min(
    width / (right - left + 46),
    height / (bottom - top + 34),
  );
  const close = Math.min(width / 205, height / 108);
  const scale = wide * (1 - zoom) + close * zoom;
  const [mx, my] = project([0, 142, -61]);
  ctx.setTransform(1, 0, 0, 1, 0, 0);
  ctx.clearRect(0, 0, width, height);
  ctx.translate(width / 2, height / 2);
  ctx.scale(scale, scale);
  ctx.translate(
    (-(left + right) / 2) * (1 - zoom) - mx * zoom,
    (-(top + bottom) / 2) * (1 - zoom) - my * zoom,
  );
  ctx.lineJoin = "round";
  ctx.lineCap = "round";
  function trace(points: Point[], stroke = ink, fill?: string, weight = 1) {
    ctx.beginPath();
    for (const p of points) ctx.lineTo(...project(p));
    if (fill) {
      ctx.closePath();
      ctx.fillStyle = fill;
      ctx.fill();
    }
    ctx.strokeStyle = stroke;
    ctx.lineWidth = weight;
    ctx.stroke();
  }
  function box(
    x: number,
    y: number,
    z: number,
    w: number,
    h: number,
    d: number,
    stroke = ink,
    face = dark,
  ) {
    const a: Point = [x, y, z + d],
      b: Point = [x + w, y, z + d],
      c: Point = [x + w, y + h, z + d],
      e: Point = [x, y + h, z + d];
    const f: Point = [x + w, y + h, z];
    trace([b, [x + w, y, z], f, c], stroke, surface);
    trace([e, c, f, [x, y + h, z]], stroke, surface);
    trace([a, b, c, e], stroke, face);
  }
  function ring(
    x: number,
    y: number,
    z: number,
    r: number,
    stroke = ink,
    horizontal = false,
    fill = dark,
  ) {
    const circle = Array.from({ length: 32 }, (_, i): Point => {
      const angle = (i * Math.PI) / 16;
      const offset = Math.sin(angle) * r;
      return [
        x + r * Math.cos(angle),
        y + (horizontal ? 0 : offset),
        z + (horizontal ? offset : 0),
      ];
    });
    trace(circle, stroke, fill);
  }

  // Fade the surrounding equipment out of the way on approach so neither
  // the chair nor the back wall can obscure the monitor at full zoom.
  const roomOpacity = Math.min(1, (1 - zoom) * 2.5);
  ctx.globalAlpha = roomOpacity;
  // Floor slab, room grid and absorbers on the two closed walls.
  box(-282, -7, -118, 564, 7, 240, guide);
  trace(floor, guide, dark);
  for (let x = -260; x <= 260; x += 26)
    trace(
      [
        [x, 0, -118],
        [x, 0, 122],
      ],
      guide,
      undefined,
      0.55,
    );
  for (let z = -100; z < 122; z += 22)
    trace(
      [
        [-282, 0, z],
        [282, 0, z],
      ],
      guide,
      undefined,
      0.55,
    );
  box(-282, 0, -118, 564, 185, 5, guide);
  box(-282, 0, -113, 5, 185, 235, guide);
  for (let z = -100; z <= 55; z += 51) {
    box(-276, 54, z, 7, 113, 38, guide);
    for (let i = 5; i < 37; i += 6)
      trace(
        [
          [-269, 55, z + i],
          [-269, 165, z + i],
        ],
        ink,
        undefined,
        0.65,
      );
  }
  for (const x of [-262, -212, -162, 129, 179, 229]) {
    box(x, 44, -112, 33, 119, 7, guide);
    for (let i = 4; i < 32; i += 5)
      trace(
        [
          [x + i, 45, -105],
          [x + i, 162, -105],
        ],
        guide,
        undefined,
        0.7,
      );
  }
  for (const x of [-90, -30, 30]) box(x, 161, -112, 54, 13, 5, guide);
  // Left outboard rack and patch bays.
  box(-250, 0, -70, 67, 93, 78);
  for (let i = 0; i < 6; i++) {
    const y = 6 + 14 * i;
    box(-247, y, 8, 61, 12, 2, guide);
    for (let j = 0; j < 4; j++) ring(-239 + j * 8, y + 6, 11, 2.1);
    trace(
      [
        [-204, y + 6, 11],
        [-191, y + 6, 11],
      ],
      ink,
      undefined,
      2,
    );
  }
  // Leg frames, console and raised bridge.
  for (const x of [-152, 136]) {
    box(x, 1, -76, 14, 71, 97);
    box(x - 6, 0, -79, 26, 4, 106);
  }
  box(-172, 72, -89, 344, 7, 120);
  box(-154, 79, -80, 308, 11, 33, guide);
  box(-164, 90, -84, 328, 4, 41);
  for (const x of [-129, 129]) {
    box(x - 20, 94, -81, 40, 62, 34);
    ring(x, 115, -46, 15);
    ring(x, 115, -46, 11, guide);
    ring(x, 115, -46, 6, ink, false, surface);
    ring(x, 144, -46, 6);
    ring(x, 144, -46, 2, ink, false, ink);
    trace(
      [
        [x - 16, 98, -46],
        [x - 12, 98, -46],
      ],
      ink,
      undefined,
      2,
    );
  }
  // The monitor repeats the project distribution in stage order.
  box(-25, 94, -73, 50, 3, 21);
  box(-6, 97, -70, 12, 15, 6);
  ctx.globalAlpha = 1;
  box(-98, 104, -68, 196, 76, 5);
  box(-93, 109, -63, 186, 66, 1, guide);
  for (let x = -69 + 43 * zoom; x < 90 - 17 * zoom; x += 13)
    trace(
      [
        [x, 112, -61],
        [x, 172, -61],
      ],
      guide,
      undefined,
      0.5,
    );
  const max = Math.max(1, ...tracks.map((t) => t.count));
  tracks.forEach(({ label, color, count, highlighted }, i) => {
    const row = 62 / tracks.length;
    const y = 173 - row * (i + 0.5);
    const stroke = highlighted ? color : guide;
    const start = -68 + 42 * zoom;
    if (zoom < 0.8)
      trace(
        [
          [-87, y, -60],
          [-77, y, -60],
        ],
        stroke,
        undefined,
        Math.min(8, row * 0.54),
      );
    if (count > 0)
      trace(
        [
          [start, y, -60],
          [start + ((150 - 52 * zoom) * count) / max, y, -60],
        ],
        stroke,
        undefined,
        Math.min(8, row * 0.54),
      );
    if (zoom > 0.8) {
      ctx.save();
      ctx.globalAlpha = (zoom - 0.8) * 5;
      ctx.fillStyle = color;
      ctx.textBaseline = "middle";
      ctx.font = '500 5.4px "Inter Tight", sans-serif';
      const text = Array.from(label);
      const name = text.length > 17 ? text.slice(0, 16).join("") + "…" : label;
      ctx.fillText(name, ...project([-88, y, -60]), 50);
      ctx.textAlign = "right";
      ctx.font = '5px "Space Mono", monospace';
      ctx.fillText(String(count), ...project([89, y, -60]), 12);
      ctx.restore();
    }
  });

  if (zoom === 1) return;
  ctx.globalAlpha = roomOpacity;
  // Keyboard, banks of faders and transport buttons on the desk plane.
  box(-84, 79, -21, 168, 4, 45);
  for (let i = 0; i < 28; i++) {
    const x = -84 + i * 6;
    trace(
      [
        [x, 83, -21],
        [x, 83, 24],
      ],
      ink,
      undefined,
      0.85,
    );
    if (i % 7 !== 2 && i % 7 !== 6) box(x + 4, 83, -21, 4, 3, 26, guide);
  }
  for (const origin of [-160, 95]) {
    box(origin, 79, -31, 66, 5, 53);
    for (let i = 0; i < 7; i++) {
      const x = origin + 6 + i * 9;
      ring(x, 85, -23, 2.8, ink, true);
      trace(
        [
          [x, 85, -15],
          [x, 85, 16],
        ],
        guide,
      );
      box(x - 3, 85, -10 + ((i * 13) % 23), 6, 2, 4);
    }
  }
  // A near-side microphone stand, shock mount and boom.
  ring(213, 1, 0, 20, ink, true);
  box(210, 1, -3, 6, 106, 6);
  trace(
    [
      [236, 98, 0],
      [213, 112, 0],
      [166, 150, 7],
    ],
    ink,
    undefined,
    3,
  );
  ring(213, 112, 0, 5);
  box(160, 126, 1, 12, 23, 11);
  for (let y = 128; y < 142; y += 3)
    trace(
      [
        [161, y, 12],
        [171, y, 12],
      ],
      guide,
    );
  ring(166, 140, 7, 11, ink, true);
  trace(
    [
      [166, 149, 7],
      [165, 155, 7],
      [186, 152, 7],
      [215, 117, 6],
      [216, 9, 6],
      [230, 0, 15],
      [241, 0, 26],
      [235, 0, 36],
      [192, 0, 40],
    ],
    guide,
  );
  // Chair with a five-spoke base, upholstered seat and curved mesh back.
  const seatX = 12;
  for (let i = 0; i < 5; i++) {
    const x = seatX + 34 * Math.cos(i * Math.PI * 0.4),
      z = 76 + 30 * Math.sin(i * Math.PI * 0.4);
    trace(
      [
        [seatX, 11, 76],
        [x, 5, z],
      ],
      ink,
      undefined,
      3,
    );
    ring(x, 4, z, 3);
  }
  box(seatX - 4, 9, 72, 8, 36, 8);
  box(seatX - 30, 44, 48, 60, 8, 54);
  for (const x of [seatX - 33, seatX + 30]) {
    box(x, 46, 71, 3, 19, 5);
    box(x - 2, 65, 57, 7, 3, 30);
  }
  const back = (x: number, y: number): Point => [
    seatX + x,
    y,
    103 + 0.18 * (y - 51) - x * x * 0.009,
  ];
  const rim = (y: number) =>
    Array.from({ length: 15 }, (_, i) => back(i * 4 - 28, y));
  trace([...rim(51), ...rim(105).reverse()], ink, dark);
  for (let y = 56; y < 104; y += 5) trace(rim(y), guide, undefined, 0.8);
  for (const x of [-21, 21]) trace([back(x, 51), back(x, 105)], ink);
  trace([back(-24, 84), back(0, 66), back(24, 84)], ink, undefined, 2);
  // Witness lines follow the projected corners as the camera moves.
  trace(
    [
      [-282, -11, 139],
      [282, -11, 139],
    ],
    guide,
  );
  for (let x = -282; x <= 282; x += 47)
    trace(
      [
        [x, -11, 132],
        [x, -11, 146],
      ],
      guide,
    );
  trace(
    [
      [298, 0, 122],
      [298, 0, -118],
    ],
    guide,
  );
  for (const z of [122, -118])
    trace(
      [
        [289, 0, z],
        [307, 0, z],
      ],
      guide,
    );
}
