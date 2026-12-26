// The values of one variable out of the statistics of a sample, which the module lists by
// time and, within a time, by variable.

/** The values of the variable `variable` of `variables` over the times. */
export function overTime(cells: number[], variables: number, variable: number): number[] {
  const values: number[] = [];
  for (let at = variable; at < cells.length; at += variables) {
    values.push(cells[at]!);
  }
  return values;
}

/** Each of the `count` replicates of a variable over the times. */
export function replicatesOverTime(
  values: number[],
  count: number,
  variables: number,
  variable: number,
): number[][] {
  const cells = count === 0 ? 0 : values.length / count;
  return Array.from({ length: count }, (_, replicate) =>
    overTime(values.slice(replicate * cells, (replicate + 1) * cells), variables, variable),
  );
}
