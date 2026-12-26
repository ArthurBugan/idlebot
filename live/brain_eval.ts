import { readFileSync } from "node:fs";
import { grade, social, type Sample } from "./brain_score";

const arg = (name: string, fallback: string) => {
  const i = process.argv.indexOf(`--${name}`);
  return i >= 0 ? process.argv[i + 1] : fallback;
};

const server = arg("server", "http://127.0.0.1:3201").replace(/\/+$/, "");
const config = arg("config", "");
const secs = Number(arg("secs", "180"));
const warm = Number(arg("warm", "30"));
const people = arg("people", "30");
const talk = arg("talk", "0.08");
const token = readFileSync(config, "utf8").match(/spacetimedb_token\s*=\s*"([^"]+)"/)?.[1] ?? "";

async function sql(query: string): Promise<any[][]> {
  const r = await fetch(`${server}/v1/database/nestfeed/sql`, { method: "POST", headers: { Authorization: `Bearer ${token}` }, body: query });
  if (!r.ok) throw new Error(`${r.status} ${await r.text()}`);
  const [table] = await r.json();
  return table.rows;
}

async function minds(): Promise<Map<string, any[]>> {
  try {
    return new Map((await sql("SELECT address, state, purpose, progress, done FROM bot_mind")).map((r) => [r[0], r]));
  } catch {
    return new Map();
  }
}

async function sample(runs: Map<string, Sample[]>) {
  const now = Date.now();
  const viewers = new Map((await sql("SELECT address, order, order_until FROM live_viewer WHERE active = true")).map((r) => [r[0], r[1] !== 0 && r[2] * 1000 > now]));
  const bots = new Map((await sql("SELECT address, task FROM bot")).map((r) => [r[0], r[1]]));
  const players = await sql("SELECT address, position_x, position_y, total_xp, death_until FROM player");
  const mind = await minds();
  for (const [address, x, y, xp, death] of players) {
    if (!viewers.has(address) || !bots.has(address)) continue;
    const task = bots.get(address);
    const s: Sample = { at: now, x, y, task, xp, dead: death * 1000 > now, ordered: viewers.get(address)!, state: mind.get(address)?.[1] ?? task, purpose: mind.get(address)?.[2] };
    runs.set(address, [...(runs.get(address) ?? []), s]);
  }
}

const seenFeed = new Set<number>();
const seenSpeech = new Set<number>();
let interactions = 0;

async function chatter() {
  for (const [id, text] of await sql("SELECT feed_id, text FROM live_feed")) {
    if (seenFeed.has(id)) continue;
    seenFeed.add(id);
    if (social(String(text))) interactions++;
  }
  for (const [id] of await sql("SELECT say_id FROM live_speech")) seenSpeech.add(id);
}

const bridge = Bun.spawn(["bun", "bridge.ts", "--server", server, "--host", "aovivo_camera", "--fake", "--people", people, "--talk", talk], { cwd: import.meta.dir, stdout: "ignore", stderr: "ignore" });
await Bun.sleep(warm * 1000);
await chatter().catch(() => {});
interactions = 0;
const speechBefore = seenSpeech.size;
const runs = new Map<string, Sample[]>();
const end = Date.now() + secs * 1000;
while (Date.now() < end) {
  await sample(runs).catch((e) => console.error(String(e)));
  await chatter().catch((e) => console.error(String(e)));
  await Bun.sleep(3000);
}
bridge.kill("SIGINT");
await bridge.exited;
const report = grade([...runs.values()], interactions);
const speechPerMin = (seenSpeech.size - speechBefore) / Math.max(1 / 60, secs / 60);
const states = new Map<number, number>();
for (const r of runs.values()) for (const s of r) states.set(s.state, (states.get(s.state) ?? 0) + 1);
const done = [...(await minds()).values()].reduce((n, r) => n + r[4], 0);
const last = [...runs.values()].map((r) => r[r.length - 1]);
const cx = last.reduce((n, s) => n + s.x, 0) / Math.max(1, last.length);
const cy = last.reduce((n, s) => n + s.y, 0) / Math.max(1, last.length);
const spread = Math.round(last.reduce((n, s) => n + Math.hypot(s.x - cx, s.y - cy), 0) / Math.max(1, last.length));
const byPurpose: Record<string, Record<number, number>> = {};
for (const r of runs.values()) for (const x of r) {
  const k = String(x.purpose ?? "-");
  byPurpose[k] ??= {};
  byPurpose[k][x.state] = (byPurpose[k][x.state] ?? 0) + 1;
}
console.log(JSON.stringify({ ...report, speechPerMin, purposesDone: done, spread, byPurpose, states: Object.fromEntries(states) }, null, 1));
