# Live do TikTok no Windows

Gerar o pacote numa máquina Windows com Rust e Bun instalados:

```powershell
powershell -ExecutionPolicy Bypass -File live\windows\build.ps1
```

A pasta `dist\idlebot-live` fica com:
- `idlebot-live.exe`: o jogo já no modo live (o nome com "live" liga o modo)
- `idlebot-live-bridge.exe`: lê o chat do TikTok; o jogo abre e fecha sozinho
- `assets\`: imagens e sons

Copie a pasta inteira para a máquina da live e abra `idlebot-live.exe`. Na tela de admin, informe o canal do TikTok e o endereço do servidor SpacetimeDB e clique em Entrar na live. Não há personagem do streamer: o jogo entra com uma câmera invisível e só os personagens do chat aparecem.

No Mac, `live/live.sh windows` gera o pacote inteiro (precisa de `brew install mingw-w64` e `rustup target add x86_64-pc-windows-gnu`) em `dist/idlebot-live-windows.zip`.

Para usar o servidor do Mac: `live/live.sh start` mostra o endereço da rede local (por exemplo `http://192.168.0.10:3200`). Coloque esse endereço no campo Servidor do jogo no Windows. A janela abre em pé (9:16), do tamanho da tela.
