import { expect, it } from "vitest";
import { ChessClock, formatClock } from "./clock.ts";

function clockAt(base = { w: 60_000, b: 60_000 }, inc = { w: 2_000, b: 2_000 }) {
  let t = 0;
  return { clock: new ChessClock(base, inc, () => t), advance: (ms: number) => (t += ms) };
}

it("counts down only the running side", () => {
  const { clock, advance } = clockAt();
  expect(clock.read()).toEqual({ w: 60_000, b: 60_000 });
  clock.start("w");
  advance(1500);
  expect(clock.read()).toEqual({ w: 58_500, b: 60_000 });
  clock.stop();
  advance(5000);
  expect(clock.read()).toEqual({ w: 58_500, b: 60_000 });
});

it("starting the running side again loses no time", () => {
  const { clock, advance } = clockAt();
  clock.start("w");
  advance(1000);
  clock.start("w");
  advance(1000);
  expect(clock.read().w).toBe(58_000);
});

it("adds the increment to the side that moved and starts the other", () => {
  const { clock, advance } = clockAt();
  clock.start("w");
  advance(3000);
  clock.moved("w");
  expect(clock.read()).toEqual({ w: 59_000, b: 60_000 });
  advance(1000);
  expect(clock.read()).toEqual({ w: 59_000, b: 59_000 });
});

it("gives each side its own time and increment", () => {
  const { clock, advance } = clockAt({ w: 10_000, b: 20_000 }, { w: 0, b: 5_000 });
  clock.start("b");
  advance(1000);
  clock.moved("b");
  expect(clock.read()).toEqual({ w: 10_000, b: 24_000 });
});

it("a side without a clock (Infinity) never flags", () => {
  const { clock, advance } = clockAt({ w: 5_000, b: Infinity }, { w: 0, b: 0 });
  clock.start("b");
  advance(10 ** 9);
  expect(clock.read().b).toBe(Infinity);
  expect(clock.flagged()).toBeNull();
  clock.start("w");
  advance(5_000);
  expect(clock.flagged()).toBe("w");
});

it("reports who ran out of time", () => {
  const { clock, advance } = clockAt();
  clock.start("b");
  advance(59_999);
  expect(clock.flagged()).toBeNull();
  advance(1);
  expect(clock.flagged()).toBe("b");
});

it("formats time", () => {
  expect(formatClock(300_000)).toBe("5:00");
  expect(formatClock(61_000)).toBe("1:01");
  expect(formatClock(9_950)).toBe("0:09.9");
  expect(formatClock(-5)).toBe("0:00.0");
  expect(formatClock(Infinity)).toBe("∞");
});
