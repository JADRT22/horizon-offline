# Horizon (Fork Offline)

Idiomas: [English](README.md) · Português (este arquivo)

**Minecraft 26.4, reescrito do zero em Rust.**
Jogue em mundos e servidores existentes — online ou offline.

[Repositório](https://github.com/JADRT22/horizon-offline) · [Releases](https://github.com/JADRT22/horizon-offline/releases)

Idiomas: [English](README.md) · Português (este arquivo)

---

## O que é isso?

Este é um fork do [Horizon](https://github.com/horizon-rust/horizon) com **suporte a contas offline (cracked)**.

O launcher original do Horizon exige uma conta Microsoft que possua o Minecraft: Java Edition para jogar. Este fork adiciona a possibilidade de jogar **offline** sem possuir o jogo, usando contas offline (cracked).

### Novas funcionalidades

- **Contas offline (cracked)**: crie, liste, remova e selecione contas offline com nome de jogador e modelo de skin (classic ou slim).
- **Skin e capa personalizadas, totalmente offline**: escolha um PNG local de skin (64x64 ou 64x32) e de capa (até 64x32) para cada conta offline em Configurações -> Contas, ou pela CLI. O launcher copia as duas imagens para `offline-looks/` na pasta de dados dele e as passa ao jogo ao iniciar. Só você vê, e a troca vale quando o jogo for aberto de novo.
- **Bypass de jogo offline**: quando não há conta Microsoft que possua o Minecraft, o launcher inicia o jogo em modo offline em vez de recusar a inicialização.
- **Interface glass**: um card em Configurações para gerenciar contas offline diretamente na janela do launcher.
- **Comandos de CLI**: suporte completo via linha de comando para gerenciar contas offline (`offline-account add/list/remove/select/skin/cape/model`).
- **Modo offline do desenvolvedor**: o caminho de jogo do desenvolvedor também funciona com contas offline.

### Por que este fork?

Este fork existe por um motivo: **jogar Minecraft offline sem possuir o jogo (com os arquivos do jogo ja preparados)**.

Comparado a outros launchers offline:
- **Simples**: skin e capa são arquivos PNG locais que você escolhe no launcher, sem conta online e sem seleção manual de .jar.
- **Focado**: só o bypass de jogo offline e as skins locais offline são adicionados. O jogo, o servidor e o comportamento vanilla não são alterados.
- **Documentado**: comandos CLI claros, card na UI e este README em inglês e português.

Se você precisar de seleção manual de .jar, considere outros forks (ex: gerdaroot/Horizon-Offline-Launcher).

### Como funciona

1. Adicione uma conta offline via CLI ou pela página de Configurações:

   ```
   horizon-launcher offline-account add Steve --model classic
   ```

2. Selecione a conta:

   ```
   horizon-launcher offline-account select Steve
   ```

3. Opcional: em Configurações -> Contas, na linha da conta offline, clique em **Skin…** e escolha um PNG 64x64 ou 64x32, e em **Capa…** e escolha um PNG de capa (até 64x32). Use o **×** para remover e o botão **Modelo** para alternar entre clássico e slim.
4. Clique em **Jogar** no launcher — o jogo inicia offline como "Steve" sem exigir conta Microsoft, com sua skin e capa no seu próprio jogador.

A conta offline tem prioridade sobre contas Microsoft e o modo offline do desenvolvedor quando selecionada.

### Aviso de segurança

Este repositório é mantido por uma única pessoa. Os binários pré-compilados nas Releases são compilados pelo mantenedor e **não foram auditados independentemente**.

Para máxima segurança:
- **Compile a partir do código-fonte** em vez de baixar binários: `cd launcher && cargo build --release`.
- Revise as mudanças deste fork em relação ao upstream: [horizon-rust/horizon](https://github.com/horizon-rust/horizon).
- O bypass toca apenas na autenticação de contas — não modifica lógica do jogo, rede ou renderização.

### Limitações

- O **download/preparação** do Minecraft ainda exige uma conta Microsoft que possua o jogo. Apenas **jogar** funciona offline.
- **Skin e capa personalizadas** são aplicadas só ao seu próprio jogador, no seu cliente. Os outros jogadores continuam vendo a skin padrão, e a troca vale na próxima vez que o jogo abrir.
- Contas offline usam um UUID determinístico derivado do nome do jogador.

### Referência da CLI

```
horizon-launcher offline-account list                        # Lista as contas offline (mostra skin/capa quando definidas)
horizon-launcher offline-account add <nome>                  # Adiciona uma conta (--model classic|slim)
horizon-launcher offline-account remove <nome>               # Remove uma conta (e a skin e a capa copiadas)
horizon-launcher offline-account select <nome>               # Seleciona uma conta para jogar
horizon-launcher offline-account skin <nome> <png>           # Define a skin (PNG 64x64 ou 64x32); --clear remove
horizon-launcher offline-account cape <nome> <png>           # Define a capa (PNG de até 64x32); --clear remove
horizon-launcher offline-account model <nome> classic|slim   # Troca o modelo da skin
```

### Capturas de tela

Card de contas offline em Configurações:

![Card de contas offline](docs/media/readme/offline-accounts-card.png)

Banner de jogo offline mostrado quando não há conta Microsoft que possua o Minecraft:

![Banner de jogo offline](docs/media/readme/offline-play-banner.png)

---

## Funcionalidades originais do Horizon

- **Minecraft vanilla**: sobrevivência, criativo e hardcore em todas as dimensões, com o mesmo terreno, mobs, aldeões e redstone. Seus saves abrem como estão.
- **Multijogador**: jogue em servidores vanilla e Horizon ou via LAN, ou compartilhe seu mundo com amigos por código de convite.
- **Mods**: sistema de mods próprio do Horizon, com mods como zoom e minimapa, e pacotes de shaders.
- **Além do vanilla**: terreno até 1.024 chunks de distância, HDR, suporte a controle, presets gráficos e luzes dinâmicas.
- **Servidor dedicado**: software de servidor para alto desempenho, baixo uso de memória e inicialização quase instantânea.

## O que você precisa

- **Windows, macOS ou Linux**: Windows em x64 ou ARM64, macOS 12 ou posterior, Linux em x86-64.
- Para baixar/preparar o Minecraft: sua própria cópia do Minecraft: Java Edition.
- Apenas para jogo offline: nenhuma compra do Minecraft necessária.

## Compilar

```bash
cd launcher
cargo build --release
```

O binário ficará em `launcher/target/release/horizon-launcher`.

## Licença

Este fork herda a licença original do Horizon (GNU LGPL v3 ou posterior). Veja [LICENSE](LICENSE).

NÃO É UM PRODUTO OFICIAL DO MINECRAFT. NÃO É APROVADO POR OU ASSOCIADO A MOJANG OU MICROSOFT. Minecraft é uma marca registrada da Mojang Synergies AB.
