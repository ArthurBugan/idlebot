# Spec 038: Steam login

> **Objective:** One account per Steam user, on desktop and web, without passwords.

**Status:** Implemented
**Reviewed against code:** 2026-12-25

The code is complete. A server only asks for Steam after its operator turns it on (see "Turning it on"); until then the old name login stays open. The trip through the real Steam site has not been tested yet.

## Current behaviour

### What the player does

- With Steam on, the login page shows one button, "Entrar com a Steam", and no name field.
- **Desktop:** the button opens the browser at the login service. After Steam confirms, the browser hands the ticket back to the game on `127.0.0.1`; the game waits up to 5 minutes.
- **Web:** the page goes to Steam and comes back to the game.
- **First time:** if this device already played with a name that belongs to no Steam account, that hero is linked and keeps all progress. Otherwise the player picks a name (3 to 20 letters, digits or `_`), which must be free.
- **Next times:** the game enters by itself while the session is valid (30 days, renewed at each entry).
- One Steam account has one hero. "Sair da conta" in Opções ends the session on this device and goes back to the login page ([014](../014-player-identity/spec.md)). "Apagar conta" also unlinks the Steam account, which can then start a new hero.

### Rules

| Rule | Value |
|---|---|
| Ticket | `steamid.identity.expires.signature`, signed with Ed25519 by the login service |
| Ticket life | 5 minutes, valid only for the SpacetimeDB identity that asked for it |
| Session | 30 days per identity (`steam_session`, private table) |
| Account link | `steam_account` (private table), one hero per Steam id and one Steam id per hero |
| Name login | refused as soon as `auth_key` has a row; actions without a valid session are refused too |

The service checks the Steam answer with Steam itself (OpenID 2.0 `check_authentication`). It asks Steam only for the account number.

### Turning it on

1. Deploy the web service with `PUBLIC_URL` (its public https address) and `STEAM_TICKET_SEED`. `bun docker/steam.ts` prints a new seed and its public key. The seed is a secret.
2. Insert one row in `auth_key` with the public key and the same address in `url`.

Deleting the row turns name login back on.

## Where it lives

- Service: `docker/steam.ts`, routes in `docker/server.ts`
- Ticket rules: `crates/idlecore-core/src/ticket.rs`
- Server: `crates/idlecore-server/src/steam.rs`; reducers `login_steam`, `resume`, `logout` in `lib.rs`; tables in `types/theme_tables.rs`
- Client: `crates/idlecore-client/src/net/plugin/steam.rs`, page in `net/login.rs`

## Acceptance criteria

- [x] Only tickets signed by the service open an account (`only_the_real_key_opens_the_door`, `changing_anything_breaks_the_signature`)
- [x] Expired tickets and tickets of another device are refused (tests in `ticket.rs`)
- [x] The service refuses forged Steam answers (`docker/steam.test.ts`)
- [x] The desktop game accepts the ticket only with the secret of that trip (`the_browser_hands_the_ticket_back_to_the_game`)
- [ ] Full trip through the real Steam site, on desktop and on web

## Dúvidas

**D1. O jogo precisa de um botão para sair ou trocar de conta?**
Hoje não existe. A conta fica ligada ao aparelho por 30 dias.
- a) (recomendado) Sim, nas Opções.
- b) Não.

**Resposta:** b). Não. _(2026-12-24)_

**D2. Quando o jogo for vendido na loja da Steam, o login deve ser automático?**
Hoje sempre passa pelo navegador. Dentro da Steam dá para entrar sem clicar em nada, mas isso exige o cadastro do jogo na Steam.
- a) (recomendado) Sim, quando houver a página na loja.
- b) Manter só o navegador.

**Resposta:** a). Sim, quando houver a página na loja. _(2026-12-24)_

**D3. Os amigos da Steam que jogam devem aparecer na lista de amigos?**
Hoje a lista de amigos do jogo começa vazia, mesmo quando o jogador tem amigos na Steam que já jogam. Para isso o jogo precisaria pedir a lista de amigos à Steam, que só responde quando o perfil do jogador permite.
- a) (recomendado) Sugerir os amigos da Steam que jogam, e o jogador aceita cada um.
- b) Adicionar todos sozinho.
- c) Não usar a lista da Steam.

**Resposta:**
