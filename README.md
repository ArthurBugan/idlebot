# IdleBot

RPG de ação e exploração, online e em mundo compartilhado, com visual em pixel art. Roda no computador e no navegador.

**O que se faz:** explorar, lutar, coletar, fabricar, construir a própria casa e melhorar o mundo junto com os outros jogadores.

## O jogo

- **Mundo:** o mapa da Terra em blocos, com regiões de níveis diferentes, vilas, santuários de viagem, cavernas, ruínas e covis
- **Combate em tempo real:** armas com estilos próprios, esquiva, habilidades em Q, E e R, elites e chefes
- **Corrupção:** regiões são tomadas aos poucos e os jogadores as purificam juntos
- **Profundezas:** cavernas sem fim, mais difíceis a cada andar, com ranking da semana
- **Constelação:** depois do nível 60, a experiência vira estrelas com bônus permanentes
- **Vilas que crescem:** todos doam ouro e materiais para as obras de cada vila
- **Casas:** construção bloco a bloco, com telhado, móveis e baús, cores à escolha, quintal e fazenda com máquinas
- **Ofícios:** coleta, plantio, pesca, culinária e fabricação por descoberta
- **Equipamento:** aprimoramento de +1 a +15
- **Missões, coleção, grupos e mercado de receitas em ouro**
- **Teclado e mouse, controle e toque**

## Tecnologia

| Parte | Tecnologia |
|---|---|
| Cliente | Bevy 0.20 (Rust), nativo e web (WebGPU) |
| Servidor | SpacetimeDB 2.19 |
| Site e login | Bun, com login pela Steam |

```
crates/
├── idlecore-core/      regras compartilhadas, sem depender do cliente nem do servidor
├── idlecore-server/    módulo do SpacetimeDB; decide tudo o que acontece no jogo
└── idlecore-client/    o jogo: telas, desenho, som e controles
docker/                 serve a versão web e faz o login pela Steam
specs/                  como cada sistema funciona hoje
```

## Desenvolvimento

É preciso ter Rust estável, o alvo `wasm32-unknown-unknown` e a CLI do SpacetimeDB 2.x.

```bash
# servidor local
spacetime start
cargo build -p idlecore-server --release --target wasm32-unknown-unknown
spacetime publish -s local -b target/wasm32-unknown-unknown/release/idlecore_server.wasm nestfeed

# jogo ligado ao servidor local
IDLEBOT_SERVER=http://127.0.0.1:3000 cargo run -p idlecore-client --bin idlecore-client

# jogo com velocidade de release, sem esperar o build final de release
IDLEBOT_SERVER=http://127.0.0.1:3000 cargo run --profile fast -p idlecore-client --bin idlecore-client

# testes
cargo test -p idlecore-core
cargo test -p idlecore-server
cargo test -p idlecore-client --bins
bun test docker
```

Sem `IDLEBOT_SERVER`, o jogo entra no servidor público.

### Versão web

```bash
docker compose up -d client   # http://localhost:3012
```

### Login pela Steam

O servidor aceita entrar só com um nome até receber uma chave. Para ligar a Steam, siga o [spec 038](specs/038-steam-login/spec.md). `STEAM_TICKET_SEED` é segredo e nunca vai para o repositório.

## Documentação

- [specs/README.md](specs/README.md): estado de cada sistema e dúvidas abertas
- [specs/constitution.md](specs/constitution.md): princípios do projeto
- [PROPOSAL.md](PROPOSAL.md): proposta original, só como histórico

## Licença

MIT
