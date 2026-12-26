export type Sample = { at: number; x: number; y: number; task: number; xp: number; dead: boolean; ordered: boolean; state: number; purpose?: number };

export type Report = {
  bots: number;
  activity: number;
  progress: number;
  variety: number;
  stuck: number;
  deaths: number;
  score: number;
  xpPerMin: number;
  togetherness: number;
  stateChangesPerMin: number;
  interactionsPerMin: number;
};

const MOVE = 0.3;
const STUCK_RUN = 6;
const XP_GOAL_PER_MIN = 60;
const VARIETY_GOAL = 4;
const NEAR = 30;
const TOGETHER_GOAL = 0.25;
const SOCIAL = /\b(deu|conversou|boas-vindas|desafiou|duelo|venceu|grupo|presente|salvou|resgatou|ajudou|juntou)\b/i;

export function social(line: string): boolean {
  return SOCIAL.test(line);
}

export function togetherness(runs: Sample[][]): number {
  const rounds = new Map<number, Sample[]>();
  for (const r of runs) for (const s of r) if (!s.dead) rounds.set(s.at, [...(rounds.get(s.at) ?? []), s]);
  let near = 0;
  let total = 0;
  for (const round of rounds.values()) {
    for (const s of round) {
      total++;
      if (round.some((o) => o !== s && Math.hypot(o.x - s.x, o.y - s.y) <= NEAR)) near++;
    }
  }
  return total ? near / total : 0;
}

export function stateChanges(run: Sample[]): number {
  let n = 0;
  for (let i = 1; i < run.length; i++) if (run[i].state !== run[i - 1].state) n++;
  return n;
}

export function spanMinutes(runs: Sample[][]): number {
  const times = runs.flatMap((r) => r.map((s) => s.at));
  return times.length ? (Math.max(...times) - Math.min(...times)) / 60000 : 0;
}

const WORK = new Set([1, 2, 3, 4, 5, 6, 8, 9, 10]);

export function worth(prev: Sample, cur: Sample): number {
  if (cur.dead) return 0;
  if (cur.ordered || cur.xp > prev.xp) return 1;
  const moved = Math.hypot(cur.x - prev.x, cur.y - prev.y) > MOVE;
  if (cur.purpose === undefined) return cur.task !== 0 ? 1 : moved ? 0.4 : 0;
  if (WORK.has(cur.state)) return moved ? 1 : 0.5;
  if (!moved) return 0;
  if (cur.state === 0) return cur.purpose === 3 ? 0.7 : 0.5;
  return 0.6;
}

export function busy(prev: Sample, cur: Sample): boolean {
  return worth(prev, cur) > 0;
}

export function longestStill(run: Sample[]): number {
  let best = 0;
  let still = 0;
  for (let i = 1; i < run.length; i++) {
    const s = run[i];
    const quiet = Math.hypot(s.x - run[i - 1].x, s.y - run[i - 1].y) <= MOVE && s.xp === run[i - 1].xp && !s.ordered && !s.dead;
    still = quiet ? still + 1 : 0;
    best = Math.max(best, still);
  }
  return best;
}

export function grade(runs: Sample[][], interactions = 0): Report {
  const live = runs.filter((r) => r.length >= 3);
  const n = Math.max(1, live.length);
  let busySteps = 0;
  let steps = 0;
  let xp = 0;
  let minutes = 0;
  let kinds = 0;
  let stuckBots = 0;
  let deadSteps = 0;
  let changes = 0;
  for (const r of live) {
    for (let i = 1; i < r.length; i++) {
      steps++;
      busySteps += worth(r[i - 1], r[i]);
      if (r[i].dead) deadSteps++;
    }
    xp += r[r.length - 1].xp - r[0].xp;
    minutes += (r[r.length - 1].at - r[0].at) / 60000;
    kinds += Math.min(VARIETY_GOAL, new Set(r.map((s) => s.state)).size) / VARIETY_GOAL;
    if (longestStill(r) >= STUCK_RUN) stuckBots++;
    changes += stateChanges(r);
  }
  const xpPerMin = minutes > 0 ? xp / minutes : 0;
  const activity = steps ? busySteps / steps : 0;
  const progress = Math.min(1, xpPerMin / XP_GOAL_PER_MIN);
  const variety = kinds / n;
  const stuck = stuckBots / n;
  const deaths = steps ? deadSteps / steps : 0;
  const together = togetherness(live);
  const span = spanMinutes(live);
  const score = Math.round(33 * activity + 24 * progress + 19 * variety + 9 * (1 - stuck) + 9 * (1 - Math.min(1, deaths * 5)) + 6 * Math.min(1, together / TOGETHER_GOAL));
  return {
    bots: live.length,
    activity,
    progress,
    variety,
    stuck,
    deaths,
    score,
    xpPerMin,
    togetherness: together,
    stateChangesPerMin: minutes > 0 ? changes / minutes : 0,
    interactionsPerMin: span > 0 ? interactions / span : 0,
  };
}
