import { TikTokLiveConnection, WebcastEvent, ControlEvent } from "tiktok-live-connector";
import { appendFileSync, existsSync, readFileSync, writeFileSync, chmodSync, mkdirSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { backoff, type Call, callsFor, fakeEvent, keyOf, Recent, tokenFor, withToken } from "./rules";
import { KICK_API, KICK_SOCKET, kickChannels, kickFrames, kickHello, kickSocketFrom, PLATFORM, twitchCalls, twitchLogin, ytChatFrom, ytPage, ytPageUrl, ytVideoFrom } from "./platforms";

const arg = (name: string, fallback = "") => {
  const i = process.argv.indexOf(`--${name}`);
  return i > 0 ? process.argv[i + 1] ?? fallback : process.env[`LIVE_${name.toUpperCase()}`] ?? fallback;
};

const server = arg("server", "http://127.0.0.1:3200");
const database = arg("db", "nestfeed");
const host = arg("host", "aovivo_camera");
const channel = arg("user").replace(/^@/, "");
const twitch = arg("twitch").replace(/^[@#]/, "").toLowerCase();
const youtube = arg("youtube");
const kick = arg("kick").replace(/^@/, "").toLowerCase();
const fake = process.argv.includes("--fake");
const wide = process.argv.includes("--wide");
const BROWSER = { "User-Agent": "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140 Safari/537.36", "Accept-Language": "pt-BR,pt;q=0.9", Cookie: "CONSENT=YES+1" };
const sleep = (ms: number) => new Promise((ok) => setTimeout(ok, ms));

function readTwitch(sink: (calls: Call[]) => void, say: (line: string) => void) {
  let tries = 0;
  const open = () => {
    const ws = new WebSocket("wss://irc-ws.chat.twitch.tv:443");
    let heard = Date.now();
    const beat = setInterval(() => {
      if (Date.now() - heard > 150_000) ws.close();
      else if (ws.readyState === WebSocket.OPEN) ws.send("PING :tmi.twitch.tv");
    }, 60_000);
    ws.onopen = () => {
      for (const l of twitchLogin(twitch, Date.now())) ws.send(l);
    };
    ws.onmessage = (e) => {
      heard = Date.now();
      for (const line of String(e.data).split("\r\n")) {
        if (!line) continue;
        if (line.startsWith("PING")) {
          ws.send(line.replace("PING", "PONG"));
          continue;
        }
        if (line.includes(" RECONNECT")) ws.close();
        if (line.includes(` 366 `) || line.includes(" ROOMSTATE #")) {
          if (tries >= 0) say(`Conectado ao chat da Twitch #${twitch}`);
          tries = -1;
        }
        const calls = twitchCalls(line);
        if (calls.length) sink(calls);
      }
    };
    ws.onclose = () => {
      clearInterval(beat);
      const wait = backoff(Math.max(0, tries++));
      say(`Chat da Twitch caiu, tentando de novo em ${wait / 1000}s`);
      setTimeout(open, wait);
    };
    ws.onerror = () => ws.close();
  };
  open();
}

async function readYoutube(sink: (calls: Call[]) => void, say: (line: string) => void) {
  let tries = 0;
  for (;;) {
    try {
      const page = await fetch(ytPageUrl(youtube), { headers: BROWSER }).then((r) => r.text());
      const video = /^[\w-]{11}$/.test(youtube) ? youtube : ytVideoFrom(page);
      if (!video) {
        say(`Nenhuma live no YouTube em ${youtube}; procuro de novo em 60s`);
        await sleep(60_000);
        continue;
      }
      const html = await fetch(`https://www.youtube.com/live_chat?is_popout=1&v=${video}`, { headers: BROWSER }).then((r) => r.text());
      const chat = ytChatFrom(html);
      if (!chat) throw new Error("o chat da live não abriu (talvez desligado)");
      say(`Conectado ao chat do YouTube (vídeo ${video})`);
      tries = 0;
      let next: string | null = chat.continuation;
      let first = true;
      while (next) {
        const res = await fetch(`https://www.youtube.com/youtubei/v1/live_chat/get_live_chat?key=${chat.key}&prettyPrint=false`, {
          method: "POST",
          headers: { ...BROWSER, "Content-Type": "application/json" },
          body: JSON.stringify({ context: { client: { clientName: "WEB", clientVersion: chat.version, hl: "pt", gl: "BR" } }, continuation: next }),
        });
        if (!res.ok) throw new Error(`o YouTube respondeu ${res.status}`);
        const got = ytPage(await res.json());
        if (!first && got.calls.length) sink(got.calls);
        first = false;
        if (got.ended) break;
        next = got.next;
        await sleep(got.waitMs);
      }
      say("A live do YouTube terminou; procurando a próxima");
      await sleep(30_000);
    } catch (err) {
      const wait = backoff(tries++);
      say(`Chat do YouTube: ${(err as Error).message}. Nova tentativa em ${wait / 1000}s`);
      await sleep(wait);
    }
  }
}

function readKick(sink: (calls: Call[]) => void, say: (line: string) => void) {
  let tries = 0;
  const open = async () => {
    let feeds: string[] = [];
    let url = KICK_SOCKET;
    let token = "";
    try {
      const page = await fetch(`https://kick.com/api/v2/channels/${kick}`, { headers: { ...BROWSER, Accept: "application/json" } });
      const info = page.ok ? await page.json() : null;
      feeds = kickChannels(info);
      if (!feeds.length) throw new Error(page.ok ? "o canal não tem chat" : `kick.com respondeu ${page.status}`);
      const client = crypto.randomUUID();
      const json = { ...BROWSER, Accept: "application/json", "Content-Type": "application/json", Origin: "https://kick.com", Referer: "https://kick.com/" };
      const conn = await fetch(`${KICK_API}/v1/realtime/channels/${info.id}/chat/connection`, { method: "POST", headers: json, body: JSON.stringify(kickHello(client)) });
      if (conn.ok) url = kickSocketFrom(await conn.json());
      const auth = await fetch(`${KICK_API}/v1/realtime/auth/connection`, { method: "POST", headers: json, body: JSON.stringify({ client_id: client }) });
      token = auth.ok ? String((await auth.json())?.data?.token ?? "") : "";
      if (!token) throw new Error(`o Kick não deu a chave do chat (${auth.status})`);
    } catch (err) {
      const wait = backoff(tries++);
      say(`Chat do Kick: ${(err as Error).message}. Nova tentativa em ${wait / 1000}s`);
      setTimeout(open, wait);
      return;
    }
    const ws = new WebSocket(url);
    let heard = Date.now();
    const beat = setInterval(() => {
      if (Date.now() - heard > 90_000) ws.close();
    }, 30_000);
    ws.onopen = () => ws.send(JSON.stringify({ id: 1, connect: { token, name: "js" } }));
    ws.onmessage = (e) => {
      heard = Date.now();
      const got = kickFrames(String(e.data));
      if (got.pong) ws.send("{}");
      if (got.connected) {
        feeds.forEach((channel, k) => ws.send(JSON.stringify({ id: 2 + k, subscribe: { channel } })));
        tries = 0;
        say(`Conectado ao chat do Kick (${kick})`);
      }
      if (got.calls.length) sink(got.calls);
    };
    ws.onclose = () => {
      clearInterval(beat);
      const wait = backoff(tries++);
      say(`Chat do Kick caiu, tentando de novo em ${wait / 1000}s`);
      setTimeout(open, wait);
    };
    ws.onerror = () => ws.close();
  };
  open();
}

const stages: number[] = [
  ...(channel || (fake && !wide) ? [PLATFORM.tiktok] : []),
  ...(twitch || (fake && wide) ? [PLATFORM.twitch] : []),
  ...(youtube ? [PLATFORM.youtube] : []),
  ...(kick ? [PLATFORM.kick] : []),
];
const people = Number(arg("people", "30"));
const talk = Number(arg("talk", "1"));
const tokenFile = arg("token", join(homedir(), ".idlebot-live", "bridge-tokens.json"));
const watchParent = process.argv.includes("--watch-parent");
const logFile = join(homedir(), ".idlebot-live", "bridge.log");
try {
  mkdirSync(dirname(logFile), { recursive: true });
} catch {}
for (const level of ["log", "warn", "error"] as const) {
  const plain = console[level].bind(console);
  console[level] = (...parts: unknown[]) => {
    plain(...parts);
    try {
      appendFileSync(logFile, `${new Date().toISOString()} ${parts.join(" ")}\n`);
    } catch {}
  };
}

function saved(): Record<string, { identity: string; token: string }> {
  try {
    return existsSync(tokenFile) ? JSON.parse(readFileSync(tokenFile, "utf8")) : {};
  } catch {
    return {};
  }
}

async function identity(fresh = false): Promise<{ identity: string; token: string }> {
  const known = tokenFor(saved(), server);
  if (known && !fresh) return known;
  const res = await fetch(`${server}/v1/identity`, { method: "POST" });
  if (!res.ok) throw new Error(`não consegui criar a identidade da ponte: ${res.status}`);
  const made = await res.json();
  mkdirSync(dirname(tokenFile), { recursive: true });
  writeFileSync(tokenFile, JSON.stringify(withToken(saved(), server, made)));
  try {
    chmodSync(tokenFile, 0o600);
  } catch {}
  return made;
}

if (process.argv.includes("--identity")) {
  console.log((await identity()).identity);
  process.exit(0);
}

if (process.argv.includes("--check") && (twitch || youtube || kick)) {
  const show = (calls: Call[]) => calls.forEach((c) => console.log(`${c.reducer}: ${JSON.stringify(c.args)}`));
  if (twitch) readTwitch(show, (l) => console.log(l));
  if (youtube) readYoutube(show, (l) => console.log(l));
  if (kick) readKick(show, (l) => console.log(l));
  setTimeout(() => process.exit(0), Number(arg("secs", "25")) * 1000);
  await new Promise(() => {});
}

if (process.argv.includes("--check")) {
  const conn = new TikTokLiveConnection(channel, { processInitialData: false, apiKey: process.env.EULER_API_KEY });
  for (const e of ["chat", "member", "like", "gift", "follow", "share"]) conn.on(e as WebcastEvent, (d: any) => console.log(`${e}: ${JSON.stringify(callsFor(e, d))}`));
  try {
    const state = await conn.connect();
    console.log(`Conectado à live de @${channel} (sala ${state.roomId})`);
  } catch (err) {
    console.log(`Não conectou à live de @${channel}: ${(err as Error).message}`);
    process.exit(1);
  }
  setTimeout(() => process.exit(0), Number(arg("secs", "25")) * 1000);
  await new Promise(() => {});
}

if (!host) {
  console.error("Use: bun bridge.ts --host <personagem do streamer> (--user <canal do TikTok> | --fake)");
  process.exit(1);
}
if (!fake && !channel && !twitch && !youtube && !kick) {
  console.error("Falta o canal: --user <TikTok>, --twitch <canal>, --youtube <@canal ou vídeo>, ou --fake para testar sem live");
  process.exit(1);
}

let { token } = await identity().catch((e) => {
  console.error(`Servidor ${server} não respondeu: ${(e as Error).message}`);
  process.exit(1);
});
const queue: Call[] = [];
const recent = new Recent(1500);
let busy = 0;
let sent = 0;
let failed = 0;

async function call(c: Call, retry = true): Promise<boolean> {
  const res = await fetch(`${server}/v1/database/${database}/call/${c.reducer}`, {
    method: "POST",
    headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
    body: JSON.stringify(c.args),
  });
  if (res.status === 401 && retry) {
    token = (await identity(true)).token;
    return call(c, false);
  }
  if (!res.ok) {
    const why = (await res.text()).slice(0, 120);
    if (!why.includes("live_bad_id")) console.warn(`${c.reducer} recusado: ${why}`);
    return false;
  }
  return true;
}

function push(kind: string, data: unknown) {
  const now = Date.now();
  for (const c of callsFor(kind, data)) {
    if (!recent.fresh(keyOf(c), now)) continue;
    if (queue.length >= 500) queue.shift();
    queue.push(c);
  }
  pump();
}

function pushCalls(calls: Call[]) {
  const now = Date.now();
  for (const c of calls) {
    if (c.reducer !== "live_cheer" && !recent.fresh(keyOf(c), now)) continue;
    if (queue.length >= 500) queue.shift();
    queue.push(c);
  }
  pump();
}

function pump() {
  while (busy < 4 && queue.length) {
    const c = queue.shift()!;
    busy++;
    call(c)
      .then((ok) => (ok ? sent++ : failed++))
      .catch(() => failed++)
      .finally(() => {
        busy--;
        pump();
      });
  }
}

async function open(platform: number): Promise<boolean> {
  if (await call({ reducer: "live_open", args: [host, platform] }).catch(() => false)) return true;
  return platform === PLATFORM.tiktok && (await call({ reducer: "live_start", args: [host] }).catch(() => false));
}

async function begin() {
  for (let i = 0; i < 10; i++) {
    const ok = await Promise.all(stages.map(open));
    if (ok.every(Boolean)) {
      console.log(`Live ligada com o personagem ${host}`);
      return;
    }
    await new Promise((ok) => setTimeout(ok, 2000));
  }
  console.error("O servidor recusou a live: em servidores com login Steam a ponte precisa ser liberada no banco");
  process.exit(1);
}

async function end() {
  for (const p of stages) {
    const closed = await call({ reducer: "live_close", args: [p] }).catch(() => false);
    if (!closed && p === PLATFORM.tiktok) await call({ reducer: "live_stop", args: [] }).catch(() => false);
  }
  console.log("Live desligada");
  process.exit(0);
}

process.on("SIGINT", end);
if (watchParent) {
  process.stdin.on("end", end);
  process.stdin.on("close", end);
  process.stdin.resume();
}
process.on("SIGTERM", end);
setInterval(() => console.log(`enviados ${sent}, recusados ${failed}, na fila ${queue.length}`), 60_000);

await begin();

if (fake) {
  let step = 0;
  const roll = Math.random;
  setInterval(() => {
    const e = fakeEvent(step++, roll, people, talk);
    if (wide && e.data?.user) e.data.user.uniqueId = `tw-${e.data.user.uniqueId}`;
    push(e.kind, e.data);
  }, 400);
} else {
  if (twitch) readTwitch(pushCalls, (l) => console.log(l));
  if (youtube) readYoutube(pushCalls, (l) => console.log(l));
  if (kick) readKick(pushCalls, (l) => console.log(l));
}
if (!fake && channel) {
  const events = ["chat", "member", "like", "follow", "share", "gift", "social"];
  let tries = 0;
  const connect = async () => {
    const conn = new TikTokLiveConnection(channel, { processInitialData: false, apiKey: process.env.EULER_API_KEY });
    for (const e of events) conn.on(e as WebcastEvent, (data: unknown) => push(e, data));
    conn.on(ControlEvent.DISCONNECTED, () => {
      console.warn("Conexão com o TikTok caiu, tentando de novo");
      setTimeout(connect, backoff(tries++));
    });
    conn.on(WebcastEvent.STREAM_END, () => {
      console.log("A live no TikTok terminou");
      end();
    });
    try {
      const state = await conn.connect();
      tries = 0;
      console.log(`Conectado à live de @${channel} (sala ${state.roomId})`);
    } catch (err) {
      console.warn(`Não conectou à live de @${channel}: ${(err as Error).message}. Nova tentativa em ${backoff(tries) / 1000}s`);
      setTimeout(connect, backoff(tries++));
    }
  };
  connect();
}
