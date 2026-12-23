# Spec 013: Wallet Authentication

> **Objective:** Let a player log in by signing a message with a blockchain wallet (Polygon), without a password.

**Status:** Superseded by [038](../038-steam-login/spec.md)
**Reviewed against code:** 2026-12-23

> **Login is now by Steam account. The wallet prototype was deleted on 2026-12-23. The text below is history.**

## Current behaviour

There is no wallet login in the game. Nothing in the clients connects to MetaMask, Rabby or any other wallet, and no signature is requested or checked.

**What the player does instead.** The login page asks for an adventurer name ("Nome do aventureiro") and has one button, "Entrar no mundo". The name is the account key. The full login flow belongs to [spec 014](../014-player-identity/spec.md); in short:

- The name accepts letters, digits and `_`, up to 20 characters, and is converted to lower case.
- The client calls the `login` reducer. Its argument is still called `wallet_address`, but it receives the name. The `player.address` column holds that same name.
- The first login with a new name creates the player. A later login with the same name loads it.
- The connection itself uses an identity and token issued by SpacetimeDB. The Bevy client keeps them between sessions: in a file in the home folder on desktop, in the browser's local storage on the web. The game issues no session token or JWT of its own.
- There is no "log out" or "change account" button. The `logout` reducer exists, but the game clients do not call it; the server marks the player offline when the connection closes.

**Leftover of the wallet idea on screen.** The debug panel (F1, or Z by default) shows the prefix "wallet" before the account key when the player has no display name and the key starts with `0x` and has more than 10 characters. It is only a text rule; no wallet is involved.

**Code that exists but is not wired.**

| Code | What it has | Used by the game? |
|---|---|---|
| `wallet_auth.rs` in `idlecore-core` | In-memory prototype: 32-byte random nonce (64 hex characters) valid for 300 s, session valid for 86,400 s (24 h), limit of 5 login attempts per address that never resets. The signature step and the session token are placeholders, not real cryptography or a real JWT. | No: only its own unit tests |
| `auth.rs` in `idlecore-chain` | `verify_signature`: recovers the signer of a 65-byte Ethereum signature over a 32-byte hash and compares it with an address | No: no other crate depends on `idlecore-chain`, and it has no test |
| `lib.rs` and `transaction.rs` in `idlecore-chain` | Client for the Polygon Amoy test network (chain id 80002). `call_contract` and `ContractCall::encode` are empty stubs | No |

**Money.** The game's `usdt` field is a number in the game database, not linked to a blockchain. New players start with 0 and no reachable action gives the first units. The contracts in `contracts/` are not called by the game either; see [spec 012](../012-smart-contracts-anchor/spec.md).

## Where it lives

- Login page: `crates/idlecore-client/src/net/login.rs` (`LoginPlugin`, `LoginPage`)
- Login request: `crates/idlecore-client/src/net/plugin/mod.rs` (`Net::request_login`, `Net::send_login`, `Net::connect`)
- Saved SpacetimeDB token: `crates/idlecore-client/src/net/plugin/token.rs`
- Debug panel text: `crates/idlecore-client/src/net/hud.rs`
- Reducers `login`, `logout`, `client_disconnected`: `crates/idlecore-server/src/lib.rs`
- Account creation and loading: `crates/idlecore-server/src/player.rs` (`login`, `resolve_login`, `logout`)
- Unwired prototype: `crates/idlecore-core/src/wallet_auth.rs` (`WalletAuth`)
- Unwired chain code: `crates/idlecore-chain/src/auth.rs`, `lib.rs`, `transaction.rs`

## Differences from the original spec

| Original requirement | Today |
|---|---|
| FR1 Connect wallet (MetaMask, Rabby) | Never built; the player types a name |
| FR2 Random nonce on login request | Rule exists in core, not wired |
| FR3 Verify wallet signature | Never built in the login; a check exists in `idlecore-chain`, not wired |
| FR4 Create player on first login | Works, keyed by name instead of wallet address |
| FR5 Return session token / JWT | Changed: SpacetimeDB's own connection token is used; the core session is not wired |
| FR6 Handle wallet disconnection | Never built; only the network disconnection is handled (player goes offline) |
| FR7 Show the connected wallet address | Never built; only the debug text described above |
| NFR1 Signature check under 100 ms | Not applicable: no signature is checked, nothing was measured |
| NFR2 No password storage | True: the game has no passwords |
| NFR3 Several wallet providers | Never built |
| NFR4 Secure nonce generation | Prototype uses the `rand` crate's thread generator; not wired |
| Limit of login attempts | Prototype only (5 per address), not wired |

## Acceptance criteria

- [ ] Wallet connection works (MetaMask): never built
- [ ] Login uses a secure 32-byte nonce: not wired (core tests `test_generate_nonce`, `test_nonce_uniqueness`)
- [ ] Signature is verified at login: never built
- [x] First login creates the player, by name (server test `creation_from_wallet_address_works`)
- [ ] Game session token returned at login: not wired (core test `test_create_session`)
- [ ] Wallet disconnection handled: never built
- [ ] UI shows the connected wallet address: never built

## Dúvidas

**D1. O jogo ainda vai ter login com carteira cripto?**
Hoje não tem: o jogador digita um nome e entra. Criar a carteira exige tela nova, uma extensão ou aplicativo do jogador e uma etapa de assinatura no servidor.
- a) (recomendado) Não como login principal. A carteira vira algo opcional para o futuro, se houver compras com dinheiro real, e este spec fica guardado até lá.
- b) Sim, a carteira passa a ser a única forma de entrar.
- c) Desistir de vez da carteira e marcar este spec como removido.

**Resposta:** a). Não como login. O login planejado é pela Steam (D2). _(2026-12-22)_

**D2. Se a carteira não for o login principal, como o jogador deve entrar na conta?**
Hoje a conta é escolhida só pelo nome. Com progressão de meses, vale decidir a forma definitiva de conta. A resposta também vale para o spec 014.
- a) (recomendado) Entrar com uma conta que o jogador já tem (Google, Discord ou parecido).
- b) E-mail com um código enviado a cada novo aparelho.
- c) Nome e senha próprios do jogo.
- d) Manter só o nome, como hoje.

**Resposta:** por enquanto só o nome, como hoje. A forma definitiva será a conta da Steam, em um spec próprio (038, ainda não escrito). _(2026-12-22)_

**D3. O que acontece com as contas que já existem quando a forma de entrar mudar?**
Hoje cada conta é identificada pelo nome digitado, e todo o progresso está ligado a esse nome.
- a) (recomendado) Manter o progresso: cada jogador liga a conta atual à nova forma de entrar, com você conferindo os casos duvidosos.
- b) Começar do zero, avisando os jogadores antes.

**Resposta:** a). Quem já jogou neste aparelho liga o personagem à conta da Steam no primeiro login, sem perder nada. _(2026-12-23)_

**D4. O que fazer com o código de carteira que está parado?**
Há um protótipo de login com carteira e um pacote de conexão com a rede Polygon. Nenhum dos dois é usado pelo jogo.
- a) (recomendado, se a resposta de D1 for "a" ou "c") Apagar os dois; o histórico do projeto guarda uma cópia.
- b) Deixar como está, para aproveitar no futuro.

**Resposta:** b). Fica guardado, porque a blockchain continua no plano ([012, D1](../012-smart-contracts-anchor/spec.md)). _(2026-12-22)_ Mudou em 2026-12-23: apagado, junto com o resto da parte de criptomoedas.

**D5. Como entra quem joga pelo navegador ou pelo celular, se a conta for da Steam?**
Dentro da Steam, o jogo pode confirmar a conta sozinho. Fora dela, o jogador precisa abrir a página de login da Steam no navegador e voltar para o jogo.
- a) (recomendado) Conta da Steam em todas as plataformas; no navegador e no celular, pelo site da Steam.
- b) Steam no computador e outra forma de entrar (Google ou Apple) no celular, com opção de ligar as duas contas.
- c) Só o nome no navegador e no celular, sem ligação com a conta da Steam.

**Resposta:** a). Steam em todas as plataformas, pelo site da Steam. _(2026-12-23)_
