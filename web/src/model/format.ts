// How the page writes numbers.

/** A number with `digits` significant figures, in scientific notation when far from 1. */
export function significant(value: number, digits = 3): string {
  if (!Number.isFinite(value)) {
    return String(value);
  }
  if (value === 0) {
    return "0";
  }
  const magnitude = Math.abs(value);
  if (magnitude >= 1e5 || magnitude < 1e-3) {
    return value
      .toExponential(digits - 1)
      .replace(/\.?0+e/u, "e")
      .replace("e+", "e");
  }
  return String(Number(value.toPrecision(digits)));
}

/** A count with a thin separator of its thousands, e.g. `11 470`. */
export function count(value: number): string {
  return Math.round(value)
    .toString()
    .replace(/\B(?=(\d{3})+(?!\d))/gu, "\u202f");
}

/** A p-value: small ones as a bound. */
export function pValue(value: number): string {
  return value < 0.001 ? "< 0.001" : significant(value, 3);
}

/** A p-value with its sign, as a note says it: `p = 0.21`, `p < 0.001`. */
export function pLabel(value: number): string {
  return value < 0.001 ? "p < 0.001" : `p = ${significant(value, 3)}`;
}

/** Seconds as a duration a person reads. */
export function seconds(value: number): string {
  return value < 10 ? `${value.toFixed(1)} s` : `${Math.round(value)} s`;
}

/** A measured duration: milliseconds below a second, then seconds with their fractions. */
export function duration(value: number): string {
  if (value < 0.9995) {
    return `${Math.round(value * 1000)} ms`;
  }
  return value < 10 ? `${value.toFixed(2)} s` : `${value.toFixed(1)} s`;
}

const COMPACT = new Intl.NumberFormat("en", { notation: "compact", maximumSignificantDigits: 3 });

/** A large count or rate as a person reads it: whole below a million, e.g. `1.16B` above. */
export function quantity(value: number): string {
  if (value < 100) {
    return significant(value, 3);
  }
  return value < 1e6 ? count(value) : COMPACT.format(value);
}
