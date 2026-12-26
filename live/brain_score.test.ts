import { expect, test } from "bun:test";
import { busy, grade, longestStill, social, spanMinutes, stateChanges, togetherness, worth, type Sample } from "./brain_score";

const s = (at: number, x: number, task = 0, xp = 0, state = 0, extra: Partial<Sample> = {}): Sample => ({ at, x, y: 0, task, xp, dead: false, ordered: false, state, ...extra });

test("a character standing still with nothing to do is not busy", () => {
  expect(busy(s(0, 0), s(3000, 0))).toBe(false);
  expect(busy(s(0, 0), s(3000, 2))).toBe(true);
  expect(busy(s(0, 0), s(3000, 0, 1))).toBe(true);
  expect(busy(s(0, 0), s(3000, 0, 0, 0, 0, { ordered: true }))).toBe(true);
  expect(busy(s(0, 0), s(3000, 2, 0, 0, 0, { dead: true }))).toBe(false);
});

test("long still runs count as stuck", () => {
  const run = Array.from({ length: 10 }, (_, i) => s(i * 3000, 5));
  expect(longestStill(run)).toBe(9);
  expect(longestStill(run.map((r, i) => ({ ...r, x: i })))).toBe(0);
});

test("busy, growing, varied characters score high and idle ones low", () => {
  const good = Array.from({ length: 21 }, (_, i) => s(i * 3000, i * 2, 1, i * 4, i % 5));
  const idle = Array.from({ length: 21 }, (_, i) => s(i * 3000, 0));
  const friend = good.map((g) => ({ ...g, y: 10 }));
  expect(grade([good, friend]).score).toBeGreaterThanOrEqual(95);
  expect(grade([good]).score).toBeGreaterThanOrEqual(90);
  expect(grade([idle]).score).toBeLessThan(30);
});

test("work counts fully, purposeful searching partly and aimless wandering little", () => {
  const p = (state: number, x: number, purpose = 0) => s(3000, x, 0, 0, state, { purpose });
  expect(worth(s(0, 0), p(1, 3))).toBe(1);
  expect(worth(s(0, 0), p(1, 0))).toBe(0.5);
  expect(worth(s(0, 0), s(3000, 0, 1, 5, 1, { purpose: 0 }))).toBe(1);
  expect(worth(s(0, 0), p(0, 3, 3))).toBe(0.7);
  expect(worth(s(0, 0), p(0, 3, 0))).toBe(0.5);
  expect(worth(s(0, 0), s(3000, 3))).toBe(0.4);
  expect(worth(s(0, 0), p(0, 0, 0))).toBe(0);
});

test("togetherness counts characters with a friend within 30 units", () => {
  const a = [s(0, 0), s(3000, 0)];
  const b = [s(0, 20), s(3000, 200)];
  const c = [s(0, 900), s(3000, 900)];
  expect(togetherness([a, b, c])).toBeCloseTo(2 / 6);
  expect(togetherness([a])).toBe(0);
  expect(togetherness([a, a.map((x) => ({ ...x, dead: true }))])).toBe(0);
});

test("state changes, social lines and interactions per minute", () => {
  const run = [s(0, 0, 0, 0, 0), s(3000, 1, 0, 0, 1), s(6000, 2, 0, 0, 1), s(9000, 3, 0, 0, 2)];
  expect(stateChanges(run)).toBe(2);
  expect(spanMinutes([run])).toBeCloseTo(0.15);
  expect(social("deu 4 {Madeira} para Ana")).toBe(true);
  expect(social("desafiou Bia para um duelo!")).toBe(true);
  expect(social("conversou com Caio")).toBe(true);
  expect(social("caçando monstros")).toBe(false);
  const long = Array.from({ length: 21 }, (_, i) => s(i * 3000, i, 0, 0, i % 2));
  const r = grade([long], 10);
  expect(r.interactionsPerMin).toBeCloseTo(10);
  expect(r.stateChangesPerMin).toBeCloseTo(20);
});

test("a lonely run loses only a few points", () => {
  const good = Array.from({ length: 21 }, (_, i) => s(i * 3000, i * 2, 1, i * 4, i % 5));
  const far = good.map((g) => ({ ...g, y: 500 }));
  const together = grade([good, good.map((g) => ({ ...g, y: 10 }))]).score;
  expect(together - grade([good, far]).score).toBeLessThanOrEqual(6);
});
