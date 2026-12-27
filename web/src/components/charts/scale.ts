// The geometry of the charts: scales, ticks and paths. No drawing happens here.

/** Maps a value of the data to a position of the plot, and back. */
export interface Scale {
  (value: number): number;
  invert(position: number): number;
  ticks: number[];
  /** The text of a tick. */
  format(value: number): string;
}

/** A step of 1, 2 or 5 times a power of ten which cuts `span` into about `count` parts. */
export function niceStep(span: number, count: number): number {
  const raw = span / Math.max(1, count);
  const power = 10 ** Math.floor(Math.log10(raw));
  const fraction = raw / power;
  const nice = fraction <= 1 ? 1 : fraction <= 2 ? 2 : fraction <= 5 ? 5 : 10;
  return nice * power;
}

/** The ticks of a linear axis within `[min, max]`. */
export function linearTicks(min: number, max: number, count = 5): number[] {
  if (!(max > min)) {
    return [min];
  }
  const step = niceStep(max - min, count);
  const ticks: number[] = [];
  for (let i = Math.ceil(min / step - 1e-9); i * step <= max + step * 1e-9; i++) {
    // the product of a whole number and the step, so 0.30000000000000004 does not appear
    ticks.push(Number((i * step).toPrecision(12)));
  }
  return ticks;
}

/** The ticks of a logarithmic axis: the powers of ten, with 2 and 5 over few decades. */
export function logTicks(min: number, max: number): number[] {
  const decades = Math.log10(max / min);
  const factors = decades <= 1.2 ? [1, 2, 3, 5, 7] : decades <= 3.5 ? [1, 2, 5] : [1];
  const ticks: number[] = [];
  for (let power = Math.floor(Math.log10(min)); power <= Math.ceil(Math.log10(max)); power++) {
    for (const factor of factors) {
      const tick = Number((factor * 10 ** power).toPrecision(12));
      if (tick >= min * (1 - 1e-9) && tick <= max * (1 + 1e-9)) {
        ticks.push(tick);
      }
    }
  }
  return ticks;
}

/** The text of a tick: short, with a `k` or an exponent for what is large or small. */
export function tickText(value: number): string {
  const magnitude = Math.abs(value);
  if (value === 0) {
    return "0";
  }
  if (magnitude >= 1e6 || magnitude < 1e-4) {
    // as many digits as the tick has, up to four: 1.5e-7 is not 1e-7 or 2e-7
    return Number(value.toPrecision(4)).toExponential().replace("e+", "e");
  }
  if (magnitude >= 1e4) {
    return `${Number((value / 1e3).toPrecision(3))}k`;
  }
  return String(Number(value.toPrecision(4)));
}

/** A domain with a tenth of its span added at both ends; a span of zero gets one. */
export function padded(min: number, max: number, fraction = 0.06): [number, number] {
  if (!Number.isFinite(min) || !Number.isFinite(max)) {
    return [0, 1];
  }
  if (min === max) {
    const pad = Math.abs(min) > 0 ? Math.abs(min) * 0.5 : 1;
    return [min - pad, max + pad];
  }
  const pad = (max - min) * fraction;
  return [min - pad, max + pad];
}

/** A linear scale with a tick about every `spacing` pixels. */
export function linearScale(
  domain: [number, number],
  range: [number, number],
  spacing = 70,
): Scale {
  const [d0, d1] = domain;
  const [r0, r1] = range;
  const slope = (r1 - r0) / (d1 - d0 || 1);
  const scale = ((value: number) => r0 + (value - d0) * slope) as Scale;
  scale.invert = (position) => d0 + (position - r0) / slope;
  scale.ticks = linearTicks(d0, d1, Math.max(2, Math.round(Math.abs(r1 - r0) / spacing)));
  scale.format = tickText;
  return scale;
}

export function logScale(domain: [number, number], range: [number, number]): Scale {
  const [d0, d1] = [Math.log10(domain[0]), Math.log10(domain[1])];
  const [r0, r1] = range;
  const slope = (r1 - r0) / (d1 - d0 || 1);
  const scale = ((value: number) => r0 + (Math.log10(value) - d0) * slope) as Scale;
  scale.invert = (position) => 10 ** (d0 + (position - r0) / slope);
  scale.ticks = logTicks(domain[0], domain[1]);
  scale.format = tickText;
  return scale;
}

const point = (x: number, y: number): string => `${x.toFixed(1)},${y.toFixed(1)}`;

/** The path of a line through the points; a point which is not finite breaks it. */
export function linePath(xs: ArrayLike<number>, ys: ArrayLike<number>, x: Scale, y: Scale): string {
  let path = "";
  let pen = false;
  for (let i = 0; i < xs.length; i++) {
    const px = x(xs[i]!);
    const py = y(ys[i]!);
    if (!Number.isFinite(px) || !Number.isFinite(py)) {
      pen = false;
      continue;
    }
    path += `${pen ? "L" : "M"}${point(px, py)}`;
    pen = true;
  }
  return path;
}

/** The path of the band between a lower and an upper line. */
export function bandPath(
  xs: ArrayLike<number>,
  lower: ArrayLike<number>,
  upper: ArrayLike<number>,
  x: Scale,
  y: Scale,
): string {
  if (xs.length === 0) {
    return "";
  }
  let path = "";
  for (let i = 0; i < xs.length; i++) {
    path += `${i === 0 ? "M" : "L"}${point(x(xs[i]!), y(upper[i]!))}`;
  }
  for (let i = xs.length - 1; i >= 0; i--) {
    path += `L${point(x(xs[i]!), y(lower[i]!))}`;
  }
  return `${path}Z`;
}

/** The index of the value of an ascending list which is nearest to `value`. */
export function nearest(values: ArrayLike<number>, value: number): number {
  let best = 0;
  for (let i = 1; i < values.length; i++) {
    if (Math.abs(values[i]! - value) < Math.abs(values[best]! - value)) {
      best = i;
    }
  }
  return best;
}

/**
 * The fraction of the evaluations of an ECF (real and imaginary parts, interleaved) up to
 * the last one whose magnitude is `floor` at least, with a quarter more: the part of its
 * domain in which a reader sees the function. An ECF which does not decay gives 1.
 */
export function signalFraction(values: ArrayLike<number>, floor = 0.05): number {
  const n = Math.floor(values.length / 2);
  let last = 0;
  for (let k = 0; k < n; k++) {
    if (Math.hypot(values[2 * k]!, values[2 * k + 1]!) >= floor) {
      last = k;
    }
  }
  if (n < 2) {
    return 1;
  }
  return Math.min(1, Math.max(0.05, (1.25 * last + 1) / (n - 1)));
}
