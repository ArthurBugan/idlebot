import { CHEER, type Call } from "./rules";

export const PLATFORM = { tiktok: 0, twitch: 1, youtube: 2, kick: 3 } as const;

const clamp = (n: number) => Math.max(1, Math.min(1000, Math.floor(n) || 1));

const cheer = (id: string, nick: string, kind: number, amount: number): Call => ({ reducer: "live_cheer", args: [id, nick, kind, clamp(amount)] });
const say = (id: string, nick: string, text: string): Call => ({ reducer: "live_say", args: [id, nick, text.slice(0, 200)] });
const join = (id: string, nick: string): Call => ({ reducer: "live_join", args: [id, nick] });

export function ircTags(line: string): Record<string, string> {
  if (!line.startsWith("@")) return {};
  const out: Record<string, string> = {};
  for (const kv of line.slice(1, line.indexOf(" ")).split(";")) {
    const at = kv.indexOf("=");
    if (at > 0) out[kv.slice(0, at)] = kv.slice(at + 1).replace(/\\s/g, " ").replace(/\\:/g, ";").replace(/\\\\/g, "\\");
  }
  return out;
}

function trailing(line: string, from: number): string {
  const at = line.indexOf(" :", from);
  return at < 0 ? "" : line.slice(at + 2);
}

function withoutCheers(text: string): string {
  const words = text.split(/\s+/);
  return words
    .filter((w, i) => !/^[A-Za-z]+\d+$/.test(w) || /^[!/]/.test(words[i - 1] ?? ""))
    .join(" ")
    .trim();
}

export const SUB_GIFT = 5;

export function twitchCalls(line: string): Call[] {
  const tags = ircTags(line);
  const notice = line.indexOf(" USERNOTICE #");
  if (notice >= 0) {
    const login = tags["login"] ?? "";
    const nick = tags["display-name"] || login;
    const id = `tw-${login}`;
    if (!login) return [];
    const n = (k: string) => Number(tags[k] ?? 0) || 0;
    switch (tags["msg-id"]) {
      case "sub":
      case "resub":
        return [cheer(id, nick, CHEER.gift, SUB_GIFT)];
      case "subgift":
        return [cheer(id, nick, CHEER.gift, SUB_GIFT)];
      case "submysterygift":
        return [cheer(id, nick, CHEER.gift, SUB_GIFT * Math.max(1, n("msg-param-mass-gift-count")))];
      case "raid":
        return [join(id, nick), cheer(id, nick, CHEER.share, n("msg-param-viewerCount"))];
      default:
        return [];
    }
  }
  const msg = line.indexOf(" PRIVMSG #");
  if (msg < 0) return [];
  const prefix = line.slice(0, msg);
  const login = prefix.slice(prefix.lastIndexOf(":") + 1).split("!")[0] ?? "";
  if (!login) return [];
  const id = `tw-${login}`;
  const nick = tags["display-name"] || login;
  const text = trailing(line, msg);
  const bits = Number(tags["bits"] ?? 0) || 0;
  if (bits > 0) {
    const words = withoutCheers(text);
    return [cheer(id, nick, CHEER.gift, bits / 100), ...(words ? [say(id, nick, words)] : [])];
  }
  return [say(id, nick, text)];
}

export function twitchLogin(channel: string, nickSeed: number): string[] {
  return ["CAP REQ :twitch.tv/tags twitch.tv/commands", "PASS SCHMOOPIIE", `NICK justinfan${10000 + (nickSeed % 80000)}`, `JOIN #${channel.toLowerCase()}`];
}

export function ytVideoFrom(html: string): string | null {
  const canonical = html.match(/<link rel="canonical" href="https:\/\/www\.youtube\.com\/watch\?v=([\w-]{11})"/);
  if (canonical) return canonical[1];
  const live = html.match(/"videoId":"([\w-]{11})"[^{}]{0,400}?"isLive(?:Content|Now)?":true/);
  return live ? live[1] : null;
}

export type YtChat = { key: string; version: string; continuation: string };

export function ytChatFrom(html: string): YtChat | null {
  const key = html.match(/"INNERTUBE_API_KEY":"([^"]+)"/)?.[1];
  const version = html.match(/"INNERTUBE_CONTEXT_CLIENT_VERSION":"([^"]+)"/)?.[1] ?? html.match(/"clientVersion":"([^"]+)"/)?.[1];
  const continuation = html.match(/"(?:invalidationContinuationData|timedContinuationData|reloadContinuationData)":\{(?:[^{}]|\{[^{}]*\})*?"continuation":"([^"]+)"/)?.[1];
  return key && version && continuation ? { key, version, continuation } : null;
}

function runsText(runs: any): string {
  if (!Array.isArray(runs)) return "";
  return runs
    .map((r) => r?.text ?? r?.emoji?.shortcuts?.[0] ?? "")
    .join("")
    .trim();
}

function plain(t: any): string {
  return String(t?.simpleText ?? runsText(t?.runs) ?? "").trim();
}

export function moneyOf(text: string): number {
  const digits = text.replace(/[^\d.,]/g, "");
  if (!digits) return 0;
  const lastSep = Math.max(digits.lastIndexOf(","), digits.lastIndexOf("."));
  const cents = lastSep >= 0 && digits.length - lastSep - 1 === 2;
  const whole = cents ? digits.slice(0, lastSep) : digits;
  const n = Number(whole.replace(/[.,]/g, "")) + (cents ? Number(digits.slice(lastSep + 1)) / 100 : 0);
  return Number.isFinite(n) ? n : 0;
}

export const MONEY_PER_GIFT = 5;

export function ytCalls(action: any): Call[] {
  const item = action?.addChatItemAction?.item;
  if (!item) return [];
  const [kind, r] = (Object.entries(item)[0] ?? []) as [string, any];
  if (!r) return [];
  const channel = String(r.authorExternalChannelId ?? "");
  if (!channel) return [];
  const id = `yt-${channel}`;
  const nick = plain(r.authorName).replace(/^@/, "") || "Viajante";
  switch (kind) {
    case "liveChatTextMessageRenderer": {
      const text = runsText(r.message?.runs);
      return text ? [say(id, nick, text)] : [];
    }
    case "liveChatPaidMessageRenderer": {
      const text = runsText(r.message?.runs);
      const gift = cheer(id, nick, CHEER.gift, moneyOf(plain(r.purchaseAmountText)) / MONEY_PER_GIFT);
      return text ? [gift, say(id, nick, text)] : [gift];
    }
    case "liveChatPaidStickerRenderer":
      return [cheer(id, nick, CHEER.gift, moneyOf(plain(r.purchaseAmountText)) / MONEY_PER_GIFT)];
    case "liveChatMembershipItemRenderer":
      return [cheer(id, nick, CHEER.gift, SUB_GIFT)];
    case "liveChatSponsorshipsGiftPurchaseAnnouncementRenderer": {
      const header = r.header?.liveChatSponsorshipsHeaderRenderer ?? {};
      const who = plain(header.authorName).replace(/^@/, "") || nick;
      const count = Number(runsText(header.primaryText?.runs).match(/\d+/)?.[0] ?? 1);
      return [cheer(id, who, CHEER.gift, SUB_GIFT * count)];
    }
    default:
      return [];
  }
}

export type YtPage = { calls: Call[]; next: string | null; waitMs: number; ended: boolean };

export function ytPage(json: any): YtPage {
  const live = json?.continuationContents?.liveChatContinuation;
  if (!live) return { calls: [], next: null, waitMs: 5000, ended: true };
  const c = live.continuations?.[0] ?? {};
  const data = c.invalidationContinuationData ?? c.timedContinuationData ?? c.reloadContinuationData ?? {};
  const calls = (live.actions ?? []).flatMap(ytCalls);
  return { calls, next: data.continuation ?? null, waitMs: Math.max(1000, Math.min(5000, Number(data.timeoutMs) || 2000)), ended: !data.continuation };
}

export function ytPageUrl(target: string): string {
  if (/^[\w-]{11}$/.test(target)) return `https://www.youtube.com/watch?v=${target}`;
  if (/^UC[\w-]{22}$/.test(target)) return `https://www.youtube.com/channel/${target}/live`;
  return `https://www.youtube.com/${target.startsWith("@") ? target : `@${target}`}/live`;
}

export const KICK_API = "https://web.kick.com/api";
export const KICK_SOCKET = "wss://realtime.us-east-1.platform.kick.com/connection/websocket";

export function kickHello(clientId: string) {
  return { client: { id: clientId, type: "web" }, capabilities: { accepted_providers: [{ provider: "centrifugo" }] } };
}

export function kickSocketFrom(json: any): string {
  const c = (json?.data?.connections ?? []).find((x: any) => x?.provider === "centrifugo");
  return String(c?.credentials?.url ?? KICK_SOCKET);
}

export type KickFrames = { pong: boolean; connected: boolean; calls: Call[] };

export function kickFrames(text: string): KickFrames {
  const out: KickFrames = { pong: false, connected: false, calls: [] };
  for (const line of text.split("\n")) {
    if (!line.trim()) continue;
    if (line.trim() === "{}") {
      out.pong = true;
      continue;
    }
    let j: any;
    try {
      j = JSON.parse(line);
    } catch {
      continue;
    }
    if (j.connect) out.connected = true;
    const pub = j.push?.pub?.data;
    if (pub?.event) out.calls.push(...kickCalls(String(pub.event), pub.data));
  }
  return out;
}

export function kickChannels(json: any): string[] {
  const room = json?.chatroom?.id;
  const channel = json?.id;
  if (!room) return [];
  return [`chatrooms.${room}.v2`, `chatroom_${room}`, ...(channel ? [`channel.${channel}`, `channel_${channel}`] : [])];
}

export function kickText(content: string): string {
  return content.replace(/\[emote:\d+:([^\]]+)\]/g, "$1").trim();
}

const kickId = (name: string) => `kk-${name.toLowerCase()}`;

export function kickCalls(event: string, raw: unknown): Call[] {
  let d: any = raw;
  if (typeof raw === "string") {
    try {
      d = JSON.parse(raw);
    } catch {
      return [];
    }
  }
  if (!d) return [];
  const name = event.split("\\").pop() ?? event;
  switch (name) {
    case "ChatMessageEvent": {
      const user = String(d.sender?.username ?? "");
      const text = kickText(String(d.content ?? ""));
      return user && text ? [say(kickId(d.sender?.slug || user), user, text)] : [];
    }
    case "SubscriptionEvent": {
      const user = String(d.username ?? "");
      return user ? [cheer(kickId(user), user, CHEER.gift, SUB_GIFT)] : [];
    }
    case "GiftedSubscriptionsEvent": {
      const user = String(d.gifter_username ?? "");
      const n = Array.isArray(d.gifted_usernames) ? d.gifted_usernames.length : 1;
      return user ? [cheer(kickId(user), user, CHEER.gift, SUB_GIFT * Math.max(1, n))] : [];
    }
    case "StreamHostEvent": {
      const user = String(d.host_username ?? "");
      return user ? [join(kickId(user), user), cheer(kickId(user), user, CHEER.share, Number(d.number_viewers) || 1)] : [];
    }
    case "KicksGifted": {
      const user = String(d.sender?.username ?? d.username ?? "");
      const amount = Number(d.gift?.amount ?? d.amount ?? 0) || 0;
      const text = kickText(String(d.message ?? ""));
      return user ? [cheer(kickId(user), user, CHEER.gift, amount / 100), ...(text ? [say(kickId(user), user, text)] : [])] : [];
    }
    default:
      return [];
  }
}
