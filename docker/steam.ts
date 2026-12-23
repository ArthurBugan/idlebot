const OPENID = "https://steamcommunity.com/openid/login";
const NS = "http://specs.openid.net/auth/2.0";
const SELECT = "http://specs.openid.net/auth/2.0/identifier_select";
const CLAIMED = /^https:\/\/steamcommunity\.com\/openid\/id\/(7656119\d{10})$/;
const PKCS8_ED25519 = "302e020100300506032b657004220420";
const TICKET_SECS = 5 * 60;
const NONCE_SECS = 5 * 60;

export type Ask = { identity: string; port: number; state: string };

export function readAsk(q: URLSearchParams): Ask | null {
  const identity = (q.get("identity") ?? "").toLowerCase();
  const port = Number(q.get("port") ?? 0);
  const state = q.get("state") ?? "";
  if (!/^[0-9a-f]{64}$/.test(identity)) return null;
  if (port !== 0 && !(Number.isInteger(port) && port >= 1024 && port <= 65535)) return null;
  if (!/^[0-9a-f]{0,64}$/.test(state)) return null;
  if (port !== 0 && state.length < 16) return null;
  return { identity, port, state };
}

export function returnUrl(origin: string, ask: Ask): string {
  const q = new URLSearchParams({ identity: ask.identity, port: String(ask.port), state: ask.state });
  return `${origin}/auth/steam/return?${q}`;
}

export function steamUrl(origin: string, ask: Ask): string {
  return `${OPENID}?${new URLSearchParams({
    "openid.ns": NS,
    "openid.mode": "checkid_setup",
    "openid.return_to": returnUrl(origin, ask),
    "openid.realm": origin,
    "openid.identity": SELECT,
    "openid.claimed_id": SELECT,
  })}`;
}

export function claimedId(q: URLSearchParams, origin: string, ask: Ask, now: number): string | null {
  if (q.get("openid.ns") !== NS || q.get("openid.mode") !== "id_res") return null;
  if (q.get("openid.op_endpoint") !== OPENID) return null;
  if (q.get("openid.return_to") !== returnUrl(origin, ask)) return null;
  const signed = (q.get("openid.signed") ?? "").split(",");
  for (const f of ["op_endpoint", "claimed_id", "identity", "return_to", "response_nonce"]) if (!signed.includes(f)) return null;
  const at = Date.parse((q.get("openid.response_nonce") ?? "").slice(0, 20)) / 1000;
  if (!Number.isFinite(at) || Math.abs(now - at) > NONCE_SECS) return null;
  const claimed = q.get("openid.claimed_id") ?? "";
  if (claimed !== q.get("openid.identity")) return null;
  return CLAIMED.exec(claimed)?.[1] ?? null;
}

export async function steamAgrees(q: URLSearchParams, ask: typeof fetch = fetch): Promise<boolean> {
  const body = new URLSearchParams();
  for (const [k, v] of q) if (k.startsWith("openid.")) body.append(k, v);
  body.set("openid.mode", "check_authentication");
  const res = await ask(OPENID, { method: "POST", body, signal: AbortSignal.timeout(10_000) }).catch(() => null);
  if (!res?.ok) return false;
  return (await res.text()).split("\n").some((l) => l.trim() === "is_valid:true");
}

export async function signer(seedHex: string): Promise<{ publicKey: string; sign: (m: string) => Promise<string> } | null> {
  if (!/^[0-9a-fA-F]{64}$/.test(seedHex)) return null;
  const key = await crypto.subtle.importKey("pkcs8", Buffer.from(PKCS8_ED25519 + seedHex, "hex"), "Ed25519", true, ["sign"]);
  const jwk = await crypto.subtle.exportKey("jwk", key);
  return {
    publicKey: Buffer.from(jwk.x ?? "", "base64url").toString("hex"),
    sign: async (m) => Buffer.from(await crypto.subtle.sign("Ed25519", key, new TextEncoder().encode(m))).toString("hex"),
  };
}

export async function ticketFor(sign: (m: string) => Promise<string>, steamId: string, identity: string, now: number): Promise<string> {
  const expires = Math.floor(now) + TICKET_SECS;
  return `${steamId}.${identity}.${expires}.${await sign(`idlebot-login-1|${steamId}|${identity}|${expires}`)}`;
}

export function landing(ask: Ask, result: { ticket: string } | { error: string }): string {
  const q = new URLSearchParams({ ...result, state: ask.state });
  return ask.port ? `http://127.0.0.1:${ask.port}/steam?${q}` : `/#steam?${q}`;
}

function go(to: string): Response {
  return new Response(null, { status: 302, headers: { location: to, "cache-control": "no-store", "referrer-policy": "no-referrer" } });
}

export async function steamRoutes(env: Record<string, string | undefined>, port: number) {
  const origin = (env.PUBLIC_URL ?? `http://localhost:${port}`).replace(/\/+$/, "");
  const keys = await signer(env.STEAM_TICKET_SEED ?? "");
  const used = new Map<string, number>();
  if (keys) console.log(`Steam login ready at ${origin} (public key ${keys.publicKey})`);
  else console.log("Steam login is off: set STEAM_TICKET_SEED to a 32-byte hex seed");
  return async (url: URL): Promise<Response | null> => {
    if (!url.pathname.startsWith("/auth/steam/")) return null;
    const ask = readAsk(url.searchParams);
    if (!ask) return new Response("Bad request", { status: 400 });
    if (!keys) return go(landing(ask, { error: "off" }));
    if (url.pathname === "/auth/steam/start") return go(steamUrl(origin, ask));
    if (url.pathname !== "/auth/steam/return") return new Response("Not found", { status: 404 });
    if (url.searchParams.get("openid.mode") === "cancel") return go(landing(ask, { error: "cancel" }));
    const now = Date.now() / 1000;
    for (const [n, at] of used) if (now - at > 2 * NONCE_SECS) used.delete(n);
    const id = claimedId(url.searchParams, origin, ask, now);
    const nonce = url.searchParams.get("openid.response_nonce") ?? "";
    if (!id || used.has(nonce)) return go(landing(ask, { error: "invalid" }));
    used.set(nonce, now);
    if (!(await steamAgrees(url.searchParams))) return go(landing(ask, { error: "invalid" }));
    return go(landing(ask, { ticket: await ticketFor(keys.sign, id, ask.identity, now) }));
  };
}

if (import.meta.main) {
  const seed = Buffer.from(crypto.getRandomValues(new Uint8Array(32))).toString("hex");
  const keys = await signer(seed);
  console.log(`STEAM_TICKET_SEED=${seed}\npublic key: ${keys?.publicKey}`);
}
