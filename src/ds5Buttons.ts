export interface DecodedDs5Buttons {
  up: boolean;
  right: boolean;
  down: boolean;
  left: boolean;
  square: boolean;
  cross: boolean;
  circle: boolean;
  triangle: boolean;
  l1: boolean;
  r1: boolean;
  l2Btn: boolean;
  r2Btn: boolean;
  create: boolean;
  options: boolean;
  l3: boolean;
  r3: boolean;
  ps: boolean;
  touchpad: boolean;
  mute: boolean;
  activeLabels: string[];
}

export function decodeDs5Buttons(rawButtons = 0x0008, rawSpecial = 0): DecodedDs5Buttons {
  const hat = rawButtons & 0x0f;
  const up = hat === 0 || hat === 1 || hat === 7;
  const right = hat === 1 || hat === 2 || hat === 3;
  const down = hat === 3 || hat === 4 || hat === 5;
  const left = hat === 5 || hat === 6 || hat === 7;

  const square = (rawButtons & 0x0010) !== 0;
  const cross = (rawButtons & 0x0020) !== 0;
  const circle = (rawButtons & 0x0040) !== 0;
  const triangle = (rawButtons & 0x0080) !== 0;
  const l1 = (rawButtons & 0x0100) !== 0;
  const r1 = (rawButtons & 0x0200) !== 0;
  const l2Btn = (rawButtons & 0x0400) !== 0;
  const r2Btn = (rawButtons & 0x0800) !== 0;
  const create = (rawButtons & 0x1000) !== 0;
  const options = (rawButtons & 0x2000) !== 0;
  const l3 = (rawButtons & 0x4000) !== 0;
  const r3 = (rawButtons & 0x8000) !== 0;

  const ps = (rawSpecial & 0x01) !== 0;
  const touchpad = (rawSpecial & 0x02) !== 0;
  const mute = (rawSpecial & 0x04) !== 0;

  const activeLabels: string[] = [];
  if (l1) activeLabels.push("L1");
  if (r1) activeLabels.push("R1");
  if (l2Btn) activeLabels.push("L2");
  if (r2Btn) activeLabels.push("R2");
  if (up) activeLabels.push("↑");
  if (down) activeLabels.push("↓");
  if (left) activeLabels.push("←");
  if (right) activeLabels.push("→");
  if (triangle) activeLabels.push("△");
  if (circle) activeLabels.push("○");
  if (cross) activeLabels.push("✕");
  if (square) activeLabels.push("□");
  if (l3) activeLabels.push("L3");
  if (r3) activeLabels.push("R3");
  if (touchpad) activeLabels.push("TP");
  if (ps) activeLabels.push("PS");
  if (create) activeLabels.push("CR");
  if (options) activeLabels.push("OP");
  if (mute) activeLabels.push("MUTE");

  return {
    up,
    right,
    down,
    left,
    square,
    cross,
    circle,
    triangle,
    l1,
    r1,
    l2Btn,
    r2Btn,
    create,
    options,
    l3,
    r3,
    ps,
    touchpad,
    mute,
    activeLabels,
  };
}
