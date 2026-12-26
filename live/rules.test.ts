import { expect, test } from "bun:test";
import { CHEER, cheerOf, backoff, callsFor, fakeEvent, keyOf, Recent, tokenFor, who, withToken } from "./rules";

test("chat becomes a say call and joins become join calls", () => {
  const user = { uniqueId: "maria_9", nickname: "Maria" };
  expect(callsFor("chat", { user, comment: "!lutar" })).toEqual([{ reducer: "live_say", args: ["maria_9", "Maria", "!lutar"] }]);
  expect(callsFor("member", { user })).toEqual([{ reducer: "live_join", args: ["maria_9", "Maria"] }]);
  expect(callsFor("gift", { user })[0].reducer).toBe("live_cheer");
  expect(callsFor("roomUser", { user })).toEqual([]);
  expect(callsFor("chat", { comment: "sem gente" })).toEqual([]);
});

test("old event shapes and missing nicknames still work", () => {
  expect(who({ uniqueId: "joao", nickname: "" })).toEqual({ id: "joao", nick: "joao" });
  expect(who({ user: { uniqueId: "  " } })).toBeNull();
  expect(callsFor("chat", { user: { uniqueId: "a" }, comment: "x".repeat(500) })[0].args[2]).toHaveLength(200);
});

test("repeated events from the same person are dropped for a while", () => {
  const recent = new Recent(1000);
  const join = callsFor("member", { user: { uniqueId: "a" } })[0];
  expect(recent.fresh(keyOf(join), 0)).toBe(true);
  expect(recent.fresh(keyOf(join), 500)).toBe(false);
  expect(recent.fresh(keyOf(join), 1500)).toBe(true);
  const say = (t: string) => keyOf(callsFor("chat", { user: { uniqueId: "a" }, comment: t })[0]);
  expect(say("!lutar")).not.toBe(say("!coletar"));
});

test("reconnect waits grow and stop at a minute", () => {
  expect(backoff(0)).toBe(5000);
  expect(backoff(2)).toBe(20000);
  expect(backoff(10)).toBe(60000);
});

test("fake viewers first arrive, then talk", () => {
  let n = 0;
  const roll = () => ((n = (n * 9301 + 49297) % 233280) / 233280);
  expect(fakeEvent(0, roll, 5).kind).toBe("member");
  const kinds = new Set(Array.from({ length: 60 }, (_, i) => fakeEvent(i + 5, roll, 5).kind));
  expect(kinds.has("chat")).toBe(true);
});

test("each server keeps its own bridge identity", () => {
  const a = { identity: "a", token: "ta" };
  const saved = withToken({}, "http://127.0.0.1:3200/", a);
  expect(tokenFor(saved, "http://127.0.0.1:3200")).toEqual(a);
  expect(tokenFor(saved, "http://192.168.0.5:3200")).toBeUndefined();
  expect(tokenFor({ x: { identity: "x", token: "" } }, "x")).toBeUndefined();
});

test("the 2026 TikTok shape names people by displayId and comments by content", () => {
  const chat = { content: "!coletar", user: { id: "6764934710156608518", displayId: "arthurcodes", nickname: "nestfeed.app" } };
  expect(callsFor("chat", chat)).toEqual([{ reducer: "live_say", args: ["arthurcodes", "nestfeed.app", "!coletar"] }]);
  expect(callsFor("member", { user: { displayId: "", id: "42", nickname: "" } })).toEqual([{ reducer: "live_join", args: ["42", "42"] }]);
});

test("likes, gifts, follows and shares become cheers", () => {
  const user = { displayId: "ana", nickname: "Ana" };
  expect(callsFor("like", { user, likeCount: 15 })).toEqual([{ reducer: "live_cheer", args: ["ana", "Ana", CHEER.like, 15] }]);
  expect(callsFor("gift", { user, repeatCount: 3, giftType: 1, repeatEnd: true })[0].args[2]).toBe(CHEER.gift);
  expect(callsFor("gift", { user, giftType: 1, repeatEnd: false })[0].reducer).toBe("live_join");
  expect(cheerOf("social", { displayType: "pm_mt_guidance_share" })?.kind).toBe(CHEER.share);
  expect(callsFor("member", { user })).toEqual([{ reducer: "live_join", args: ["ana", "Ana"] }]);
});

test("fake viewers also like, gift and ask for the camera", () => {
  let seed = 1;
  const roll = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const kinds = new Set<string>();
  let camera = false;
  for (let i = 0; i < 2000; i++) {
    const e = fakeEvent(i, roll, 20);
    kinds.add(e.kind);
    if (e.kind === "chat" && e.data.comment === "!câmera") camera = true;
  }
  for (const k of ["member", "chat", "like", "gift"]) expect(kinds.has(k)).toBe(true);
  expect(camera).toBe(true);
});

test("quiet fake viewers rarely give orders", () => {
  let seed = 7;
  const roll = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  let chats = 0;
  for (let i = 30; i < 3000; i++) if (fakeEvent(i, roll, 20, 0.05).kind === "chat") chats++;
  expect(chats).toBeLessThan(150);
});

test("social commands and plain talk reach the server unchanged", () => {
  const user = { uniqueId: "lia", nickname: "Lia" };
  for (const text of ["!eu", "!onde", "!duelo @Bia_7", "!duelar caio", "!grupo", "!presente @Ana", "!dar lu.ma", "!cadê", "bora caçar juntos"]) {
    expect(callsFor("chat", { user, comment: text })).toEqual([{ reducer: "live_say", args: ["lia", "Lia", text] }]);
  }
  const key = (t: string) => keyOf(callsFor("chat", { user, comment: t })[0]);
  expect(key("!duelo @Bia")).not.toBe(key("!duelo @Caio"));
});

test("fake viewers also use the social commands and talk", () => {
  let seed = 3;
  const roll = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const said = new Set<string>();
  for (let i = 0; i < 4000; i++) {
    const e = fakeEvent(i, roll, 20);
    if (e.kind === "chat") said.add(e.data.comment);
  }
  for (const c of ["!eu", "!grupo", "!duelo @Bia", "!presente @Caio"]) expect(said.has(c)).toBe(true);
});
