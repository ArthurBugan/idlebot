import { expect, test } from "bun:test";
import { claimedId, landing, readAsk, returnUrl, signer, steamAgrees, steamRoutes, steamUrl, ticketFor } from "./steam";

const identity = "ab".repeat(32);
const origin = "https://play.example";
const seed = "09".repeat(32);
const ask = { identity, port: 0, state: "" };
const now = Date.parse("2026-12-23T10:00:00Z") / 1000;

function answer(over: Record<string, string> = {}) {
  const id = "https://steamcommunity.com/openid/id/76561198000000001";
  return new URLSearchParams({
    "openid.ns": "http://specs.openid.net/auth/2.0",
    "openid.mode": "id_res",
    "openid.op_endpoint": "https://steamcommunity.com/openid/login",
    "openid.claimed_id": id,
    "openid.identity": id,
    "openid.return_to": returnUrl(origin, ask),
    "openid.response_nonce": "2026-12-23T10:00:00Zabc",
    "openid.signed": "signed,op_endpoint,claimed_id,identity,return_to,response_nonce,assoc_handle",
    "openid.sig": "x",
    ...over,
  });
}

test("asks are strict about identity, port and state", () => {
  const read = (q: Record<string, string>) => readAsk(new URLSearchParams(q));
  expect(read({ identity })).toEqual(ask);
  expect(read({ identity, port: "50123", state: "0123456789abcdef" })?.port).toBe(50123);
  expect(read({ identity, port: "50123" })).toBeNull();
  expect(read({ identity, port: "80", state: "0123456789abcdef" })).toBeNull();
  expect(read({ identity: "xyz" })).toBeNull();
  expect(read({ identity, state: "<b>" })).toBeNull();
});

test("the trip to Steam returns only to our own address", () => {
  const u = new URL(steamUrl(origin, ask));
  expect(u.origin + u.pathname).toBe("https://steamcommunity.com/openid/login");
  expect(u.searchParams.get("openid.realm")).toBe(origin);
  expect(u.searchParams.get("openid.return_to")).toBe(returnUrl(origin, ask));
});

test("only a complete, fresh answer made for this device is read", () => {
  expect(claimedId(answer(), origin, ask, now)).toBe("76561198000000001");
  const bad: Record<string, string>[] = [
    { "openid.op_endpoint": "https://evil.example/openid" },
    { "openid.claimed_id": "https://evil.example/openid/id/76561198000000001" },
    { "openid.claimed_id": "https://steamcommunity.com/openid/id/76561198000000001/../2" },
    { "openid.return_to": returnUrl("https://evil.example", ask) },
    { "openid.return_to": returnUrl(origin, { ...ask, identity: "cd".repeat(32) }) },
    { "openid.signed": "op_endpoint,return_to" },
    { "openid.mode": "cancel" },
    { "openid.response_nonce": "2026-12-22T10:00:00Zabc" },
    { "openid.response_nonce": "" },
  ];
  for (const b of bad) expect(claimedId(answer(b), origin, ask, now)).toBeNull();
});

test("Steam has the last word", async () => {
  let sent = "";
  const reply = (text: string, status = 200) =>
    (async (_: unknown, init?: RequestInit) => {
      sent = String(init?.body);
      return new Response(text, { status });
    }) as unknown as typeof fetch;
  expect(await steamAgrees(answer(), reply("ns:x\nis_valid:true\n"))).toBe(true);
  expect(sent).toContain("openid.mode=check_authentication");
  expect(await steamAgrees(answer(), reply("ns:x\nis_valid:false\n"))).toBe(false);
  expect(await steamAgrees(answer(), reply("is_valid:true", 500))).toBe(false);
  expect(await steamAgrees(answer(), (async () => { throw new Error("down"); }) as unknown as typeof fetch)).toBe(false);
});

test("tickets carry a signature the game server can check", async () => {
  const keys = await signer(seed);
  const [id, who, expires, sig] = (await ticketFor(keys!.sign, "76561198000000001", identity, now)).split(".");
  expect([id, who, Number(expires)]).toEqual(["76561198000000001", identity, now + 300]);
  const pub = await crypto.subtle.importKey("raw", Buffer.from(keys!.publicKey, "hex"), "Ed25519", true, ["verify"]);
  const msg = new TextEncoder().encode(`idlebot-login-1|${id}|${who}|${expires}`);
  expect(await crypto.subtle.verify("Ed25519", pub, Buffer.from(sig, "hex"), msg)).toBe(true);
  expect(await signer("")).toBeNull();
});

test("results go back to the page or to the game on this computer", () => {
  expect(landing(ask, { error: "cancel" })).toBe("/#steam?error=cancel&state=");
  expect(landing({ ...ask, port: 50123, state: "aa" }, { ticket: "t" })).toBe("http://127.0.0.1:50123/steam?ticket=t&state=aa");
});

test("routes", async () => {
  const on = await steamRoutes({ PUBLIC_URL: origin + "/", STEAM_TICKET_SEED: seed }, 1);
  const off = await steamRoutes({}, 1);
  const at = (p: string) => new URL(origin + p);
  expect(await on(at("/index.html"))).toBeNull();
  expect((await on(at("/auth/steam/start")))?.status).toBe(400);
  expect((await on(at(`/auth/steam/start?identity=${identity}`)))?.headers.get("location")).toStartWith("https://steamcommunity.com/openid/login?");
  expect((await off(at(`/auth/steam/start?identity=${identity}`)))?.headers.get("location")).toBe("/#steam?error=off&state=");
  expect((await on(at(`/auth/steam/return?identity=${identity}&openid.mode=cancel`)))?.headers.get("location")).toContain("error=cancel");
  expect((await on(at(`/auth/steam/return?identity=${identity}&openid.mode=id_res`)))?.headers.get("location")).toContain("error=invalid");
});
