/** A number box that only reports values within [min, max]; with a whole-number step the value is rounded. */
export function NumberInput({ value, min, max = Infinity, step = 1, onChange }: {
  value: number;
  min: number;
  max?: number;
  step?: number;
  onChange(value: number): void;
}) {
  return (
    <input
      type="number" min={min} max={max === Infinity ? undefined : max} step={step} value={value}
      onChange={(e) => {
        const n = Number(e.target.value) || 0;
        onChange(Math.min(max, Math.max(min, step >= 1 ? Math.round(n) : n)));
      }}
    />
  );
}
