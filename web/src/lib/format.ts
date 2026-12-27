/** A scale that is short to read. */
export function times(zoom: number) {
  if (zoom < 100) return `${Math.round(zoom * 100) / 100}×`;
  if (zoom < 1e6) return `${Math.round(zoom)}×`;
  return `${zoom.toExponential(1).replace('+', '')}×`;
}
