import { describe, expect, test } from "bun:test";
import { CHEER } from "./rules";
import { ircTags, kickCalls, kickChannels, kickFrames, kickHello, kickSocketFrom, KICK_SOCKET, moneyOf, twitchCalls, twitchLogin, ytCalls, ytChatFrom, ytPage, ytPageUrl, ytVideoFrom } from "./platforms";

const say = (login: string, nick: string, text: string, extra = "") =>
  `@badge-info=;display-name=${nick};${extra}user-id=1 :${login}!${login}@${login}.tmi.twitch.tv PRIVMSG #canal :${text}`;

describe("twitch", () => {
  test("tags are read with escapes", () => {
    expect(ircTags("@a=1;b=x\\sy;c= :x")).toEqual({ a: "1", b: "x y", c: "" });
    expect(ircTags(":x PRIVMSG")).toEqual({});
  });

  test("a chat line becomes a say with a Twitch id", () => {
    expect(twitchCalls(say("ana_99", "Ana_99", "!lutar"))).toEqual([{ reducer: "live_say", args: ["tw-ana_99", "Ana_99", "!lutar"] }]);
    expect(twitchCalls(say("bia", "", "oi :) tudo bem"))).toEqual([{ reducer: "live_say", args: ["tw-bia", "bia", "oi :) tudo bem"] }]);
  });

  test("bits are a gift and the words without cheer tokens are still said", () => {
    const calls = twitchCalls(say("caio", "Caio", "Cheer100 Cheer200 vai time", "bits=300;"));
    expect(calls[0]).toEqual({ reducer: "live_cheer", args: ["tw-caio", "Caio", CHEER.gift, 3] });
    expect(calls[1]).toEqual({ reducer: "live_say", args: ["tw-caio", "Caio", "vai time"] });
    expect(twitchCalls(say("caio", "Caio", "Cheer50", "bits=50;"))).toHaveLength(1);
  });

  test("a name after a command survives the cheer cleanup", () => {
    const calls = twitchCalls(say("caio", "Caio", "Cheer100 !duelo bia2", "bits=100;"));
    expect(calls[1]).toEqual({ reducer: "live_say", args: ["tw-caio", "Caio", "!duelo bia2"] });
    expect(twitchCalls(say("caio", "Caio", "!presente @Ana")).at(0)?.args[2]).toBe("!presente @Ana");
  });

  test("subs, gifted subs and raids reward the person", () => {
    const notice = (tags: string) => `@${tags};login=duda;display-name=Duda :tmi.twitch.tv USERNOTICE #canal :valeu`;
    expect(twitchCalls(notice("msg-id=resub;msg-param-cumulative-months=3"))).toEqual([{ reducer: "live_cheer", args: ["tw-duda", "Duda", CHEER.gift, 5] }]);
    expect(twitchCalls(notice("msg-id=submysterygift;msg-param-mass-gift-count=10"))[0].args[3]).toBe(50);
    const raid = twitchCalls(notice("msg-id=raid;msg-param-viewerCount=42"));
    expect(raid.map((c) => c.reducer)).toEqual(["live_join", "live_cheer"]);
    expect(raid[1].args).toEqual(["tw-duda", "Duda", CHEER.share, 42]);
    expect(twitchCalls(notice("msg-id=announcement"))).toEqual([]);
    expect(twitchCalls(":tmi.twitch.tv 001 justinfan1 :Welcome")).toEqual([]);
  });

  test("the anonymous login joins the channel in lower case", () => {
    const l = twitchLogin("ArthurCodes", 123);
    expect(l[0]).toContain("twitch.tv/tags");
    expect(l[2]).toBe("NICK justinfan10123");
    expect(l[3]).toBe("JOIN #arthurcodes");
  });
});

describe("youtube", () => {
  const author = { authorName: { simpleText: "@Lia" }, authorExternalChannelId: "UCabc" };
  const add = (kind: string, r: object) => ({ addChatItemAction: { item: { [kind]: { ...author, ...r } } } });

  test("pages, the live video and the chat settings are found", () => {
    expect(ytPageUrl("@arthur")).toBe("https://www.youtube.com/@arthur/live");
    expect(ytPageUrl("arthur")).toBe("https://www.youtube.com/@arthur/live");
    expect(ytPageUrl("dQw4w9WgXcQ")).toBe("https://www.youtube.com/watch?v=dQw4w9WgXcQ");
    expect(ytPageUrl("UCabcdefghijklmnopqrstuv")).toBe("https://www.youtube.com/channel/UCabcdefghijklmnopqrstuv/live");
    expect(ytVideoFrom('<link rel="canonical" href="https://www.youtube.com/watch?v=abcdefghijk">')).toBe("abcdefghijk");
    expect(ytVideoFrom('<link rel="canonical" href="https://www.youtube.com/@arthur">')).toBeNull();
    const html = '"INNERTUBE_API_KEY":"K1","INNERTUBE_CONTEXT_CLIENT_VERSION":"2.2026","invalidationContinuationData":{"invalidationId":{"x":1},"timeoutMs":10000,"continuation":"C0"}';
    expect(ytChatFrom(html)).toEqual({ key: "K1", version: "2.2026", continuation: "C0" });
    expect(ytChatFrom("nothing")).toBeNull();
  });

  test("chat, super chats, stickers and memberships", () => {
    expect(ytCalls(add("liveChatTextMessageRenderer", { message: { runs: [{ text: "!coletar " }, { emoji: { shortcuts: [":fire:"] } }] } }))).toEqual([
      { reducer: "live_say", args: ["yt-UCabc", "Lia", "!coletar :fire:"] },
    ]);
    const paid = ytCalls(add("liveChatPaidMessageRenderer", { purchaseAmountText: { simpleText: "R$ 25,00" }, message: { runs: [{ text: "toma" }] } }));
    expect(paid[0]).toEqual({ reducer: "live_cheer", args: ["yt-UCabc", "Lia", CHEER.gift, 5] });
    expect(paid[1].reducer).toBe("live_say");
    expect(ytCalls(add("liveChatPaidStickerRenderer", { purchaseAmountText: { simpleText: "$2.00" } }))[0].args[3]).toBe(1);
    expect(ytCalls(add("liveChatMembershipItemRenderer", {}))[0].args[2]).toBe(CHEER.gift);
    const gifts = ytCalls(
      add("liveChatSponsorshipsGiftPurchaseAnnouncementRenderer", {
        header: { liveChatSponsorshipsHeaderRenderer: { authorName: { simpleText: "@Lia" }, primaryText: { runs: [{ text: "Deu " }, { text: "10" }, { text: " assinaturas" }] } } },
      }),
    );
    expect(gifts[0].args[3]).toBe(50);
    expect(ytCalls(add("liveChatViewerEngagementMessageRenderer", {}))).toEqual([]);
    expect(ytCalls({ addChatItemAction: { item: { liveChatTextMessageRenderer: { message: { runs: [{ text: "x" }] } } } } })).toEqual([]);
  });

  test("money in any format", () => {
    expect(moneyOf("R$ 1.250,50")).toBeCloseTo(1250.5);
    expect(moneyOf("$5.00")).toBe(5);
    expect(moneyOf("¥500")).toBe(500);
    expect(moneyOf("")).toBe(0);
  });

  test("a page gives the next token and a short wait; no token means the chat ended", () => {
    const page = ytPage({ continuationContents: { liveChatContinuation: { continuations: [{ timedContinuationData: { continuation: "N", timeoutMs: 9000 } }], actions: [] } } });
    expect(page).toEqual({ calls: [], next: "N", waitMs: 5000, ended: false });
    expect(ytPage({}).ended).toBe(true);
  });
});

describe("kick", () => {
  test("the chatroom and channel feeds come from the channel page", () => {
    expect(kickChannels({ id: 9, chatroom: { id: 7 } })).toEqual(["chatrooms.7.v2", "chatroom_7", "channel.9", "channel_9"]);
    expect(kickChannels({})).toEqual([]);
  });

  test("chat, emotes, subs, gifted subs, hosts and kicks", () => {
    const msg = JSON.stringify({ content: "!lutar [emote:37226:KEKW]", sender: { username: "Lia_7", slug: "lia-7" } });
    expect(kickCalls("App\\Events\\ChatMessageEvent", msg)).toEqual([{ reducer: "live_say", args: ["kk-lia-7", "Lia_7", "!lutar KEKW"] }]);
    expect(kickCalls("App\\Events\\SubscriptionEvent", { username: "Bia", months: 2 })).toEqual([{ reducer: "live_cheer", args: ["kk-bia", "Bia", CHEER.gift, 5] }]);
    expect(kickCalls("App\\Events\\GiftedSubscriptionsEvent", { gifter_username: "Caio", gifted_usernames: ["a", "b", "c"] })[0].args[3]).toBe(15);
    const host = kickCalls("App\\Events\\StreamHostEvent", { host_username: "Duda", number_viewers: 12 });
    expect(host.map((c) => c.reducer)).toEqual(["live_join", "live_cheer"]);
    const kicks = kickCalls("KicksGifted", { sender: { username: "Enzo" }, gift: { amount: 500 }, message: "valeu" });
    expect(kicks[0].args).toEqual(["kk-enzo", "Enzo", CHEER.gift, 5]);
    expect(kicks[1].reducer).toBe("live_say");
    expect(kickCalls("App\\Events\\ChatMessageEvent", "not json")).toEqual([]);
    expect(kickCalls("pusher:pong", {})).toEqual([]);
  });
  test("the realtime socket: address, hello, pings, connect and pushed chat", () => {
    expect(kickHello("c1").client).toEqual({ id: "c1", type: "web" });
    expect(kickSocketFrom({ data: { connections: [{ provider: "centrifugo", credentials: { url: "wss://x/ws" } }] } })).toBe("wss://x/ws");
    expect(kickSocketFrom({})).toBe(KICK_SOCKET);
    const chat = JSON.stringify({ push: { channel: "chatrooms.7.v2", pub: { data: { event: "App\\Events\\ChatMessageEvent", data: JSON.stringify({ content: "oi", sender: { username: "Ana", slug: "ana" } }) } } } });
    const got = kickFrames(`{"id":1,"connect":{"client":"x"}}\n{}\n${chat}\nlixo`);
    expect(got.connected).toBe(true);
    expect(got.pong).toBe(true);
    expect(got.calls).toEqual([{ reducer: "live_say", args: ["kk-ana", "Ana", "oi"] }]);
  });
});
