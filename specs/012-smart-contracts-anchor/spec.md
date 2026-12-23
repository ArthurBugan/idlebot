# Spec 012: Smart Contracts (Solana / Anchor)

> **Objective:** On-chain programs for template marketplace sales, a premium subscription and USDT transfers, written with Anchor on Solana.

**Status:** Removed
**Reviewed against code:** 2026-12-23

> **The contracts, `idlecore-chain` and the Solana Docker setup were deleted on 2026-12-23. The git history keeps them. The text below is history.**

## Current behaviour

### What a player can do today

Nothing on-chain. No server reducer or client screen calls a contract, an RPC node or `idlecore-chain`.

- The `usdt` field of a player is a number in the game database, not a token balance. It starts at 0 and no reachable action funds it: the only faucet function, `grant_faucet_usdt`, has no caller. So nothing priced in USDT can be bought. The balance is shown only in the debug panel (F1, `net/hud.rs`).
- The GitHub-template marketplace on the server is separate from these contracts and has no client screen. See [spec 011](../011-marketplace/spec.md).
- Premium subscription does not exist in the game. The 50/500 template limits exist only in the contracts.
- Login and wallet: see [spec 014](../014-player-identity/spec.md) and [spec 013](../013-wallet-auth/spec.md).

### What the Solana source contains

One Anchor program, `idlebot_program` (not separate programs), with 11 instructions. It uses Anchor 0.30 and the classic SPL Token program, with amounts at 6 decimals. The rules below are what the source says; none of it was run in this review.

**Marketplace** (one shared account, PDA seed `marketplace`)

| Instruction | Rule |
|---|---|
| `init_marketplace` | Creates the account, sized for `MAX_LISTINGS` = 100 listings of `LISTING_SPACE` = 389 bytes (38,976 bytes in total) |
| `publish_listing` | Unique id chosen by the caller; price at least 0.01 USDT (`MIN_PRICE_USDT` = 10,000); costs 50 USDT (`PUBLISHING_FEE_USDT`); refused if the address is already a seller or buyer in any stored listing; emits `ListingCreated` |
| `purchase_listing` | Listing must be unsold and not the buyer's own; the price goes through the marketplace token account, then 5% (`PLATFORM_FEE_BPS` = 500) to the platform account and 95% to the seller in the same transaction; emits `ListingSold` |
| `withdraw_listing` | Seller only, on a sold listing; withdrawal of proceeds, after which the listing is back on sale |
| `get_listing` | Only checks that the id exists; returns no data |
| `cleanup_expired` | Marks unsold listings older than 30 days as sold. Runs only when someone calls it |

Listings are never removed, so an address can publish only once. Text lengths (title 64, URL 96, description 128) only size the account; they are not validated.

**Subscription** (one account per owner, PDA seeds `subscription` + owner)

| Instruction | Rule |
|---|---|
| `init_subscription` | Creates a free account with limit 50 (`FREE_LIMIT`) |
| `purchase_subscription` | 1 USDT for 30 days, limit 500 (`PREMIUM_LIMIT`); buying again while active adds 30 days; emits `SubscriptionPurchased` |
| `refund_subscription` | While active: returns 1 USDT, even if several periods were bought, and resets to free; emits `SubscriptionRefunded` |
| `withdraw_subscription` | While active: returns the price in proportion to the time left and resets to free; emits `SubscriptionRefunded` |
| `cancel_subscription` | Only when expired: resets to free, no payment; emits `SubscriptionRefunded` |

The stored limit stays at 500 after expiry until one of the reset instructions is called.

**Token helpers:** `has_enough_balance`, `get_balance`, `transfer_usdt`, `transfer_usdt_with_signer`. The `USDT_MINT` constant is a placeholder (the wrapped SOL address) and is not used by any instruction; the mint is passed in as an account.

### Other contract code

- `contracts/solidity/` holds the original Polygon versions of the marketplace and subscription. They have no build setup, tests or deployment script. They differ from Solana: no publishing fee, no expiry, no refund.
- `contracts/token/USDTInterface.rs` and `contracts/solana/token/USDTInterface.rs` belong to no crate. The first only prints messages and returns `true`.
- `crates/idlecore-chain` is a Polygon/Ethereum helper (Alloy), not Solana. It is a workspace member that no other crate depends on. `ChainProvider::call_contract` and `ContractCall::encode` are stubs that return empty values.

### Build, test and deployment

- Config targets devnet (`Anchor.toml`). `Dockerfile.solana` and the `solana` and `contract` services of `docker-compose.yml` describe a local validator and a test run.
- The tree has no deployable program, generated interface (IDL) or generated types. The test setup is incomplete: `Anchor.toml` has no test script, `package.json` has no test runner, and `programs/Cargo.toml` lacks the `idl-build` feature that Anchor 0.30 uses to generate the interface the tests import.
- There is no CI workflow in the repository.
- The contracts have no recorded audit. They need a full review before any use with real funds.

## Where it lives

- `contracts/solana/programs/src/lib.rs`: `idlebot_program` and all account structs
- `contracts/solana/programs/src/marketplace.rs`, `subscription.rs`, `token_utils.rs`: rules, constants, events, errors
- `contracts/solana/tests/`: `marketplace.ts`, `subscription.ts`, `token_utils.ts`
- `contracts/solana/Anchor.toml`, `contracts/solana/scripts/anchor-test.sh`, `Dockerfile.solana`, `docker-compose.yml`
- `contracts/solidity/`: `TemplateMarket.sol`, `Subscription.sol`, `USDTInterface.sol`
- `crates/idlecore-chain/src/`: `ChainProvider`, `ContractCall`, `auth::verify_signature` (no callers)

## Differences from the original spec

| Original requirement | Today |
|---|---|
| On-chain automation for the game's marketplace and subscription | Never wired: contracts and game are independent |
| Separate Marketplace and Subscription programs with shared authorities | Changed: one program with two modules and separate PDAs |
| SPL Token 2022 | Changed: classic SPL Token program |
| `market_authority` is a PDA | Changed: it stores the wallet that ran `init_marketplace`; no instruction reads it |
| Purchase subscription only when not already active | Changed: buying while active extends it |
| `cancel_subscription` refunds the signer | Changed: refunds nothing |
| `get_listing` returns the listing or none | Changed: succeeds or fails, returns no data |
| `cleanup_expired_listings` handler | Changed: named `cleanup_expired`, called by hand, not scheduled |
| `USDTImpl` wrapper, `get_user_balance`, `withdraw` | Changed: plain helper functions in the program; the original names exist only in the uncompiled interface file |
| Padding in `MarketplaceAccount` | Dropped |
| EVM-compatible wallet interaction | Never built for Solana; the Solidity versions and `idlecore-chain` are unused |
| Tests passing on devnet, compute use under 50k units | No evidence in the repository |

## Acceptance criteria

- [x] Source exists for marketplace, subscription and token helpers
- [x] Marketplace fee of 5% is coded (`purchase_listing`; test written: "purchases a listing (5% platform fee)", not run)
- [x] Subscription purchase at 1 USDT for 30 days is coded (test written: "purchases premium for 1 USDT / 30 days", not run)
- [x] Subscription refund and cancel are coded (tests written, not run)
- [x] The four events are declared and emitted (no test covers them)
- [ ] Program builds with Anchor without warnings (not verified)
- [ ] Anchor tests pass on localnet or devnet (test setup incomplete)
- [ ] Marketplace create-and-buy flow verified on a validator
- [ ] Token transfers verified on a validator
- [ ] Compute use below 50k units (never measured)
- [ ] Program deployed, with its address recorded
- [ ] Game server or client uses the program

## Dúvidas

**D1. O jogo ainda vai usar blockchain?**
Hoje os contratos existem só como código: nada no jogo conversa com eles, e o jogo virou um RPG de ação e exploração.
- a) (recomendado) Congelar: manter o código guardado, marcar como fora do plano atual e tirar da descrição do jogo.
- b) Remover contratos, a crate `idlecore-chain` e o saldo de USDT.
- c) Retomar e ligar ao jogo, depois de uma revisão completa dos contratos.

**Resposta:** a). O jogo vai usar blockchain no futuro, mas não é o foco agora. O código fica guardado. _(2026-12-22)_

**D2. Se continuar, qual rede: Solana ou Polygon?**
Hoje há duas versões dos contratos (Solana e Polygon), com regras diferentes, e a parte do projeto que fala com blockchain só conhece Polygon.
- a) (recomendado) Escolher uma só e apagar a outra. Solana tem o código mais completo, mas a integração teria de ser feita do zero.
- b) Ficar com Polygon e completar as regras que faltam nela.
- c) Manter as duas, com o dobro de trabalho e manutenção.

**Resposta:** suspensa até a blockchain voltar a ser foco (D1).

**D3. O que seria vendido com dinheiro real?**
Hoje o contrato vende links de projetos do GitHub, ideia da versão antiga do jogo.
- a) (recomendado) Nada por enquanto: o comércio entre jogadores fica só em ouro.
- b) Só itens visuais, sem vantagem no jogo.
- c) Itens do jogo entre jogadores.
- d) Manter a venda de projetos do GitHub.

**Resposta:** suspensa até a blockchain voltar a ser foco (D1).

**D4. A assinatura premium continua? O que ela daria?**
Hoje ela só existe no contrato: 1 USDT por 30 dias, aumentando o limite de 50 para 500 "templates", algo que o jogo não usa.
- a) (recomendado) Retirar a assinatura do plano.
- b) Manter, trocando o benefício por conforto ou visual, sem vantagem em combate.
- c) Manter como está.

**Resposta:** suspensa até a blockchain voltar a ser foco (D1).

**D5. Se a venda continuar, quais as regras de publicação e pagamento?**
Hoje o contrato cobra 50 USDT para publicar, aceita uma única publicação por carteira e paga o vendedor na hora. O servidor do jogo tem outra regra: 50 de ouro para publicar e pagamento retido por 48 horas.
- a) (recomendado) Seguir a regra do servidor: custo baixo, várias publicações e pagamento retido por 48 horas.
- b) Seguir a regra do contrato.

**Resposta:** suspensa até a blockchain voltar a ser foco (D1).

**D6. Se a assinatura continuar, como fica o reembolso?**
Hoje existem duas opções ao mesmo tempo: devolver 1 USDT (o preço de um mês) em qualquer momento antes de vencer, ou devolver só a parte dos dias que faltam.
- a) (recomendado) Só a parte dos dias que faltam.
- b) Valor cheio apenas nos primeiros dias.
- c) Sem reembolso.

**Resposta:** suspensa até a blockchain voltar a ser foco (D1).

**D7. Como juntar a Steam com a blockchain?**
Você quer login pela Steam e blockchain no futuro. As [regras da Steam](https://partner.steamgames.com/doc/gettingstarted/onboarding) proíbem publicar jogos em blockchain que emitem ou permitem trocar criptomoedas ou NFTs.
- a) (recomendado) A versão da Steam não tem nada de blockchain; se ela vier, fica só em uma versão fora da Steam (web), com contas e economia separadas.
- b) Usar blockchain só para registro, sem moeda nem item negociável, e confirmar com a Valve antes de construir.
- c) Desistir da Steam como loja e usar só o login dela no site.

**Resposta:** suspensa. A parte de criptomoedas saiu do projeto; a Steam é só o login. _(2026-12-23)_
