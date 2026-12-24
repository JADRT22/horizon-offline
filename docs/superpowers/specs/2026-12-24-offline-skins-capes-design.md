# Skin e capa personalizadas para contas offline — desenho

Data: 2026-12-24
Repositório: `horizon-offline-repo`

## Intenção e por quê

O jogador usa uma conta offline (`jarh5x`) no Horizon e quer usar a própria skin e a própria capa, guardadas no computador, sem Microsoft, sem Ely.by e sem internet. Ele quer trocar skin e capa pelo próprio launcher, de forma simples, e não dentro do jogo.

Hoje o jogo (cliente Horizon) já aplica uma skin e uma capa locais ao próprio jogador offline quando o launcher passa os caminhos por variáveis de ambiente:

- `HORIZON_OFFLINE_SKIN` — caminho de um PNG (64×64 ou 64×32), lido uma vez na inicialização.
- `HORIZON_OFFLINE_SKIN_MODEL` — `classic` ou `slim`.
- `HORIZON_OFFLINE_CAPE` — caminho de um PNG (até 64×32), lido uma vez na inicialização.

O launcher não preenche nenhuma dessas variáveis, não guarda imagens por conta offline e não oferece escolha na interface nem na CLI. O trabalho é todo no launcher (`launcher/`), em 5 arquivos e testes.

## Objetivos

- Escolher a skin e a capa de cada conta offline no cartão **Offline (cracked) accounts** das Configurações, com o diálogo de arquivos do sistema.
- Guardar uma cópia das imagens na pasta de dados do launcher, uma por conta, para o arquivo original poder ser movido ou apagado.
- Validar a imagem na hora da escolha, com mensagem clara quando não serve.
- Passar os caminhos ao jogo ao clicar em Jogar, tanto pela janela quanto pela CLI (`play`).
- Comandos de CLI para definir, limpar e listar skin, capa e modelo.
- Trocar o modelo (clássico/slim) de uma conta já existente, pela interface e pela CLI.

## Não-objetivos

- Mostrar a skin/capa para outros jogadores em LAN ou servidor. Continua valendo só para o cliente de quem joga.
- Elytra, capa em movimento customizada ou modelo 3D.
- Aplicar a troca com o jogo aberto. O jogo lê as imagens uma vez ao iniciar; a troca vale na próxima vez que abrir o jogo (o aviso na interface diz isso).
- Tela dentro do jogo.
- Escolher imagens de dentro do jogo ou baixar de algum site.

## Restrições

- Tudo local. Nenhuma chamada de rede para skins, capas ou contas.
- O launcher não deve depender do jogo para validar: usa o crate `image` já presente (como `heads.rs` faz).
- O arquivo `offline-accounts.json` existente precisa continuar lendo sem erro (campos novos com `default`).
- O jogo só lê as variáveis quando nenhuma conta Microsoft ou perfil de servidor fornece a textura daquele jogador; a conta offline não tem perfil, então o jogo aplica a skin/capa locais.
- Se o arquivo guardado sumir ou estiver corrompido, o jogo ignora e mostra a skin padrão; o launcher não deve travar.

## Abordagens consideradas

| # | Abordagem | Prós | Contras | Escolha |
|---|---|---|---|---|
| 1 | Tudo pelo launcher: botões no cartão de contas offline + CLI; launcher copia os PNGs para a pasta de dados e passa os caminhos ao jogo por variável de ambiente | Pouco código, reusa o que o jogo já faz, troca antes de entrar no jogo, valida na hora | Trocar com o jogo aberto pede reiniciar | **Escolhida pelo jogador** |
| 2 | Tela dentro do jogo | Trocar sem sair da partida | Exige tela nova, seletor de arquivos manual e mudar o carregamento da textura no jogo para recarregar em tempo real ou esperar o próximo início | Descartada |
| 3 | Só uma pasta com arquivos de nome fixo (`jarh5x.png`, `jarh5x-capa.png`) | Nada para clicar | Precisa achar a pasta e acertar o nome; sem validação nem aviso de erro | Descartada |

## Desenho

### 1. Dados da conta (`launcher/src/offline_accounts.rs`)

`OfflineAccount` ganha dois campos opcionais, gravados no mesmo `offline-accounts.json`:

- `skin: Option<String>` — nome do arquivo copiado dentro de `offline-looks/` (ex.: `jarh5x-skin.png`).
- `cape: Option<String>` — nome do arquivo copiado dentro de `offline-looks/` (ex.: `jarh5x-cape.png`).

Só o nome do arquivo entra no JSON, nunca o caminho absoluto, para a pasta de dados poder mudar de lugar. Campos ausentes (arquivo antigo) viram `None`.

Métodos novos em `OfflineAccounts`:

- `set_skin(name, png_path) -> Result<(), String>` e `set_cape(name, png_path) -> Result<(), String>`: leem o PNG, validam dimensões, copiam para `offline-looks/<nome>-skin.png` (ou `-cape.png`) de forma atômica (tmp + rename, igual ao `save_to`), gravam o nome no campo.
- `clear_skin(name)` / `clear_cape(name)`: limpam o campo e apagam o arquivo copiado, ignorando se já não existe.
- `set_model(name, "classic" | "slim")`: valida e troca o modelo.
- `remove(name)` também apaga os arquivos de skin e capa da conta.
- `look_file(field)` (auxiliar): monta `data_dir()/offline-looks/<arquivo>` a partir do campo.

Validação:

- O arquivo precisa abrir como PNG (assinatura e decodificação pelo `image`).
- Skin: exatamente 64×64 ou 64×32. Cape: largura ≤ 64 e altura ≤ 32 (aceita as capas antigas 22×17 e a padrão 64×32).
- Erro devolve uma frase específica em inglês na origem (`"not a PNG"`, `"skin must be 64×64 or 64×32 (got W×H)"`, `"cape must be at most 64×32 (got W×H)"`), que a CLI imprime e a interface mostra traduzida ou como está.

`OfflineAccount` e `OfflineAccounts` continuam `serde` com `#[serde(default)]` nos campos novos.

### 2. Passar ao jogo (`launcher/src/developer_play.rs` e `launcher/src/backend/developer_play.rs`)

Nos dois pontos onde a conta offline selecionada vira `--name`, aplicar a mesma função auxiliar:

```
apply_offline_looks(cmd, &acc, &data_dir) -> Option<String> // aviso, se algum arquivo faltar
```

Ela faz:

- Se `acc.skin` existe e o arquivo está lá: `cmd.env("HORIZON_OFFLINE_SKIN", caminho_absoluto)` e `cmd.env("HORIZON_OFFLINE_SKIN_MODEL", &acc.model)`.
- Se `acc.cape` existe e o arquivo está lá: `cmd.env("HORIZON_OFFLINE_CAPE", caminho_absoluto)`.
- Se o campo está preenchido mas o arquivo sumiu: não define a variável e devolve um aviso; o aviso entra no `found.notice` (janela) ou num `eprintln!` (CLI).

Nada muda no caminho de conta Microsoft, de sessão de servidor ou de conta offline de desenvolvedor.

### 3. CLI (`launcher/src/cli.rs`)

Novos subcomandos de `offline-account`:

```
horizon-launcher offline-account skin <name> <png>        # define a skin
horizon-launcher offline-account skin <name> --clear      # remove a skin
horizon-launcher offline-account cape <name> <png>        # define a capa
horizon-launcher offline-account cape <name> --clear      # remove a capa
horizon-launcher offline-account model <name> classic|slim
```

`list` passa a mostrar o que está definido: `* jarh5x  (classic, skin, cape)`; `list --json` inclui `"skin": true|false`, `"cape": true|false`.

### 4. Interface (`launcher/src/glass_account.rs` e `launcher/src/main.rs`)

No cartão **Offline (cracked) accounts**, cada linha de conta mostra:

- nome, modelo e dois estados (`Skin` / `Capa`: definida ou não);
- botão **Skin…** (ou **Trocar skin…** quando já há uma) e um **×** para limpar;
- botão **Capa…** (ou **Trocar capa…**) e um **×** para limpar;
- botão **Clássico/Slim** para alternar o modelo;
- **Play as** / **Selected** e **Remove** como hoje.

Os botões usam `cx.prompt_for_paths` (já usado em `themes_page.rs` e outros) com `files: true`, `directories: false`, `multiple: false`, filtro não disponível na API — a validação ocorre depois da escolha. O nome da conta é capturado no closure. Em caso de erro (PNG inválido, dimensão errada), o texto aparece numa linha de erro no próprio cartão; nada é trocado. A linha some na próxima escolha bem-sucedida.

Um aviso fixo no rodapé do cartão: a troca de skin/capa vale quando o jogo for aberto de novo.

Campos novos em `App`: `offline_look_error: Option<String>`. As strings visíveis novas entram em `lang/en.json` e `lang/pt-br.json`; as do cartão offline que já existiam e faltam no `pt-br.json` são adicionadas junto.

### 5. Documentação (`README.md`, `README.pt.md`)

Trocar a limitação "skins personalizadas não são suportadas" pela descrição dos botões, dos comandos novos e da regra de que a skin/capa aparece só para o próprio jogador e só depois de reabrir o jogo.

### 6. Testes (`launcher/src/offline_accounts.rs` e testes de unidade do launcher)

- `set_skin` copia 64×64 e 64×32, grava o nome e o arquivo aparece em `offline-looks/`.
- `set_skin` recusa PNG 32×32, arquivo que não é PNG e caminho inexistente, sem mudar o valor anterior.
- `set_cape` aceita 64×32 e 22×17; recusa 64×64.
- `clear_skin` / `clear_cape` apagam arquivo e campo; toleram arquivo já apagado.
- `remove` apaga skin e capa da conta.
- `load_from` lê JSON antigo sem `skin`/`cape` (compatibilidade).
- `apply_offline_looks` (função auxiliar pura sobre um `Command`): define as três variáveis com o modelo certo; não define nada sem skin/capa; devolve aviso quando o arquivo falta.
- `set_model` valida classic/slim e grava.

Não precisa de teste de tela nem do jogo: a leitura das variáveis no jogo já tem testes em `crates/horizon-client-render/src/skins.rs` (`offline_skins_read_like_downloaded_ones`) e o uso em `crates/horizon-client/src/game/network/remote/skins.rs`.

## O que fica para quem constrói

- Escolher os nomes finais das strings da interface e completar os dois arquivos de idioma.
- Ajustar o layout da linha do cartão para os botões novos caberem na largura do cartão (pode quebrar em duas linhas).
- Manter o formato dos erros da CLI parecido com os das outras mensagens existentes.
- No commit, seguir a regra do projeto: só os arquivos deste trabalho; sem arquivos do Mojang.
