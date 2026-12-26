export type Call = { reducer: string; args: unknown[] };

export type Viewer = { uniqueId?: string; displayId?: string; id?: string | number; nickname?: string };

const JOIN_EVENTS = new Set(["member", "like", "follow", "share", "gift", "social"]);

export function who(data: { user?: Viewer; uniqueId?: string; nickname?: string }): { id: string; nick: string } | null {
  const u = data.user ?? {};
  const id = String(u.uniqueId || u.displayId || data.uniqueId || u.id || "").trim();
  if (!id) return null;
  const nick = (data.user?.nickname ?? data.nickname ?? id).trim() || id;
  return { id, nick };
}

export function callsFor(kind: string, data: any): Call[] {
  const person = who(data ?? {});
  if (!person) return [];
  if (kind === "chat") {
    const text = String(data.comment ?? data.content ?? "").slice(0, 200);
    return [{ reducer: "live_say", args: [person.id, person.nick, text] }];
  }
  const cheer = cheerOf(kind, data);
  if (cheer) return [{ reducer: "live_cheer", args: [person.id, person.nick, cheer.kind, cheer.amount] }];
  if (JOIN_EVENTS.has(kind)) return [{ reducer: "live_join", args: [person.id, person.nick] }];
  return [];
}

export class Recent {
  private seen = new Map<string, number>();
  constructor(private gapMs: number, private keep = 5000) {}

  fresh(key: string, now: number): boolean {
    const last = this.seen.get(key);
    if (last !== undefined && now - last < this.gapMs) return false;
    this.seen.set(key, now);
    if (this.seen.size > this.keep) {
      for (const [k, t] of this.seen) {
        if (now - t >= this.gapMs) this.seen.delete(k);
      }
    }
    return true;
  }
}

export function keyOf(call: Call): string {
  return call.reducer === "live_join" ? `join|${call.args[0]}` : `say|${call.args[0]}|${call.args[2]}`;
}

export function backoff(tries: number): number {
  return Math.min(60_000, 5_000 * 2 ** Math.min(tries, 4));
}

const FAKE_NAMES = ["Ana", "Bia", "Caio", "Duda", "Enzo", "Fê", "Gabi", "Hugo", "Iara", "João", "Kaique", "Lu", "Mari", "Nina", "Otto", "Paty", "Rafa", "Sofia", "Téo", "Vivi", "🔥Lia🔥", "𝓜𝓪𝓻𝓲𝓪", "黒い空", "ঔৣ Luas ঔৣ", "🅕🅐🅡🅘🅐", "Zoë ✨"];
const FAKE_SAYS = ["!lutar", "!coletar", "!explorar", "!explorar norte", "!voltar", "!dançar", "!descansar", "!fabricar", "oi gente", "que jogo legal", "!seguir ana", "!câmera", "!eu", "!grupo", "!duelo @Bia", "!presente @Caio", "bora caçar juntos", "alguém quer madeira?"];

export function fakeEvent(step: number, roll: () => number, people: number, talk = 1): { kind: string; data: any } {
  const i = Math.floor(roll() * people);
  const base = FAKE_NAMES[i % FAKE_NAMES.length];
  const user = { uniqueId: `fake_${i}`, nickname: i < FAKE_NAMES.length ? base : `${base} ${i}` };
  if (step < people) return { kind: "member", data: { user } };
  const r = roll();
  if (r < 0.15) return { kind: "member", data: { user } };
  if (r < 0.3) return { kind: "like", data: { user, likeCount: 1 + Math.floor(roll() * 15) } };
  if (r < 0.33) return { kind: "gift", data: { user, repeatCount: 1 + Math.floor(roll() * 5), giftType: 1, repeatEnd: true } };
  if (r < 0.35) return { kind: roll() < 0.5 ? "follow" : "share", data: { user } };
  if (roll() > talk) return { kind: "member", data: { user } };
  return { kind: "chat", data: { user, comment: FAKE_SAYS[Math.floor(roll() * FAKE_SAYS.length)] } };
}

export type Token = { identity: string; token: string };

export function tokenFor(saved: Record<string, Token>, server: string): Token | undefined {
  const t = saved[server.replace(/\/+$/, "")];
  return t && t.token ? t : undefined;
}

export function withToken(saved: Record<string, Token>, server: string, made: Token): Record<string, Token> {
  return { ...saved, [server.replace(/\/+$/, "")]: made };
}

export const CHEER = { like: 2, gift: 3, follow: 4, share: 5 } as const;

export function cheerOf(kind: string, data: any): { kind: number; amount: number } | null {
  const n = (v: unknown) => Math.max(1, Math.min(1000, Math.floor(Number(v) || 1)));
  if (kind === "like") return { kind: CHEER.like, amount: n(data?.likeCount ?? data?.count) };
  if (kind === "gift") {
    if (data?.giftType === 1 && data?.repeatEnd === false) return null;
    return { kind: CHEER.gift, amount: n(data?.repeatCount ?? data?.comboCount ?? data?.giftDetails?.diamondCount) };
  }
  if (kind === "follow") return { kind: CHEER.follow, amount: 1 };
  if (kind === "share") return { kind: CHEER.share, amount: 1 };
  if (kind === "social") {
    const label = String(data?.displayType ?? data?.label ?? data?.common?.displayText?.key ?? "").toLowerCase();
    if (label.includes("follow")) return { kind: CHEER.follow, amount: 1 };
    if (label.includes("share")) return { kind: CHEER.share, amount: 1 };
  }
  return null;
}
