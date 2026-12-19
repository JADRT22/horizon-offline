# Contribuindo para o Horizon

> **Aviso:** Este repositório é um fork pessoal que adiciona suporte a contas offline (cracked) para jogar sem possuir o Minecraft: Java Edition. Ele não se destina a receber contribuições que apoiem ou melhorem o caminho de jogo cracked/offline.
>
> Se você quer contribuir com o Horizon (correções de bugs, funcionalidades, paridade, docs), contribua com o projeto **original** em vez disso: [horizon-rust/horizon](https://github.com/horizon-rust/horizon). Issues e pull requests abertos aqui com o objetivo de apoiar a versão cracked serão fechados.

Obrigado por ajudar. O Horizon é o Minecraft: Java Edition 26.3 reescrito em Rust, e a regra que molda tudo é que **ele joga como o vanilla**: primeiro exatamente como ele, depois melhor onde os jogadores ganham com isso
([vanilla first, then better](#vanilla-first-then-better)). Esta página é a versão curta de como trabalhamos; perguntas são bem-vindas no [Discord](https://discord.gg/playhorizon).

Este repositório contém o jogo e o launcher, além das ferramentas, testes e docs que os constroem, verificam e lançam.
O site (playhorizon.dev) é construído em um repositório separado a partir do README deste repositório, de `docs/api/` e do roadmap. Todo o resto (vídeos, Discord e outros materiais da comunidade) fica em outro lugar.

**Por onde começar: [playhorizon.dev/hub](https://playhorizon.dev/hub).** Ele mostra o que está sendo feito agora e em seguida
([ROADMAP.md](ROADMAP.md) no repositório), o quadro de trabalho, boas primeiras tarefas e os formulários para reportar um bug ou
sugerir algo. Um pull request para um item do roadmap carrega seu rótulo `roadmap:<id>`.

Onde reportar e sugerir:

- **Um bug:** uma issue no GitHub.
- **Um hook ou chamada que seu mod precisa e a API de mods não tem:** uma issue no GitHub com título `mod API: ...`, nomeando a chamada ou
  o hook e o que seu mod faz com ela.
- **Qualquer outra ideia:** a fila de sugestões (o hub, ou `/suggest` e #suggestions no Discord), onde outros podem votar
  nela. Uma issue no GitHub com rótulo `suggestion` também funciona.

**Pull requests relacionados a mods são abertos aqui, como todos os outros.** Isso cobre a API de mods, hooks e eventos
nativos para mods, mods nativos, mods de conteúdo (`.hmod`), mixins, mods wasm, `cargo horizon-mod`, `horizon-mods`, builds de mods e
o registro, e suas docs ([mods](docs/mods.md), [mods nativos](docs/native-mods.md)).

## Compilar

- **Pré-requisitos:** Rust (stable), Python 3.11+, JDK 25, git 2.38 ou mais recente, e no Linux os headers ALSA e udev
  (`libasound2-dev libudev-dev`; Void Linux: `base-devel pkg-config alsa-lib-devel eudev-libudev-devel`).
- **Recursos:** O Horizon nunca baixa o jogo; ele prepara seus recursos a partir da sua própria cópia do Minecraft 26.3, como
  descrito em [Build from source](docs/native-client.md#run-from-a-checkout).
- **Comandos:**

  ```sh
  cargo run --release -p horizon-prepare -- --prepare --server-jar ~/Downloads/server.jar
  cargo run --release -p horizon-game
  ```

- **Launcher:** seu próprio workspace Cargo em `launcher/` (`cd launcher && cargo run`; no NixOS, rode `nix-shell` antes).

## Vanilla first, then better

O Horizon chega lá em duas etapas. Primeiro ele joga exatamente como o vanilla; é para isso que serve o trabalho de paridade. Então
ele melhora o vanilla onde os jogadores ganham com isso, principalmente velocidade: FPS, TPS, carregamento, memória.

Onde quer que o vanilla tenha uma funcionalidade, o vanilla é a especificação, até a ordem das chamadas aleatórias. "Paridade" aqui significa
que o Horizon dá os mesmos resultados que o cliente e o servidor 26.3 fixados para as mesmas entradas, verificado por um **harness**: um
script `tools/test_*_parity.py` que roda um pequeno oráculo Java contra o jogo real e uma sonda Rust contra o Horizon,
e compara suas saídas.

- **Leia o código vanilla antes de escrever o do Horizon.** `tools/rea_vanilla.py` consulta o bytecode do jogo fixado:
  `python3 tools/rea_vanilla.py method net.minecraft.world.level.block.DispenserBlock dispenseFrom`.
  Diga no seu pull request quais classes e métodos vanilla você seguiu.
- **Uma versão: 26.3.** O trabalho de paridade mira 26.3 até sua paridade estar boa, redstone primeiro. Não abra pull requests
  que movam o Horizon para uma versão mais nova do Minecraft por enquanto; para entrar em servidores de uma versão mais nova, coloque um proxy Via
  (ViaVersion, ViaProxy) na frente deles.
- **Portes de comportamento vanilla vêm com um harness**, novo ou estendido, para que a próxima mudança não possa quebrá-los
  silenciosamente. [O fluxo de paridade](docs/parity-workflow.md) mostra como os harnesses rodam; copie um próximo. Onde o vanilla
  não tem nada para comparar (funcionalidades próprias do Horizon, trabalho de performance, refatorações), nenhum harness é necessário: um teste Rust
  do comportamento alterado, ou os números antes e depois.
- **Funcionalidades próprias do Horizon** (o launcher, os novos menus) seguem [o sistema de design](docs/design-system.md) e estão
  desligadas por padrão onde mudariam a aparência vanilla.
- **Três camadas: engine, platform, Horizon.**
  - O código vanilla nunca depende da platform (mods, pacotes de shaders, HDR, o sistema de configurações) nem do Horizon
    (seus extras, cosméticos, a loja, servidores oficiais, telemetria).
  - A platform nunca depende do Horizon.
  - O Horizon usa apenas a platform, nunca a engine: ele viverá em seu próprio repositório.

  [docs/layers.md](docs/layers.md) diz onde uma nova funcionalidade vai; o CI verifica as dependências.
- **Tudo que os jogadores rodam é Rust.** Python e Java são aceitáveis para ferramentas de desenvolvimento e drivers de harness em `tools/`, nunca
  para código voltado ao jogador.
- **Nenhum arquivo de jogo no repositório.** Nunca faça commit de arquivos de jogo, código-fonte descompilado ou recursos preparados (`.local/`):
  `tools/check_public_tree.py` os rejeita (`git config core.hooksPath .githooks` o roda antes de cada commit).
  O hook pre-push verifica todo o histórico alcançável a partir dos branches e tags sendo enviados. Rode
  `python3 tools/check_public_tree.py --history` para auditar o histórico de todas as refs locais.

### Quando não precisa ser 1:1

Paridade é sobre o que os jogadores e o jogo vanilla veem, não sobre copiar os internos do vanilla. Trabalho de performance (um
tick de servidor multithread, renderização, carregamento de chunks, memória) não precisa manter a ordem interna do vanilla nem suas
chamadas aleatórias exatas. Ele precisa funcionar junto com o Minecraft normal:

- **Clientes e servidores vanilla ainda funcionam com ele.** Um cliente vanilla 26.3 joga em um servidor Horizon, o Horizon entra
  em servidores vanilla, e saves e mundos abrem em ambos, como antes.
- **O jogo ainda joga igual.** Fazendas, redstone, mobs e drops funcionam do jeito que os jogadores conhecem do vanilla. Uma
  diferença só pode aparecer onde nenhum jogador pode contar com ela, como qual de dois mobs faz tick primeiro ou exatamente qual
  número aleatório um mob recebe.
- **Os caminhos lentos do vanilla não são copiados.** Quando o vanilla gasta muito FPS ou TPS em algo que pode chegar ao
  mesmo resultado mais rápido, o Horizon faz mais rápido. Copiar um problema de performance não é paridade.
- **Diga o que muda.** O pull request nomeia o comportamento vanilla que ele não reproduz mais exatamente, por que os jogadores
  não vão notar ou por que vale a pena, e como foi verificado: números antes e depois, e os harnesses que
  ainda passam. Uma mudança que os jogadores poderiam notar, como uma ordem de tick diferente em um servidor cheio, vai atrás de uma configuração.

## Bibliotecas de terceiros e mods Java

- **Upscalers e ferramentas de latência.** AMD FSR (MIT) pode ir no repositório.
  DLSS, Reflex e qualquer outra biblioteca sob licença NVIDIA não podem: elas são enviadas apenas como um mod nativo opcional
  que baixa os arquivos da NVIDIA por conta própria, na máquina do jogador. Nenhum binário, header ou arquivo de SDK da NVIDIA no
  repositório.
- **A ponte JVM** (rodar mods Java) é apenas um download separado e opcional, nunca instalado nem ligado por
  padrão. O jogo pode oferecer ligá-la quando encontra um mod Java; o jogador decide. Ela é promovida para fora do beta
  apenas depois de benchmarks de MSPT e RAM contra o cliente Java com os mesmos mods ([#13914](https://github.com/horizon-rust/horizon/issues/13914)).

## Licença

O Horizon está sob a GNU Lesser General Public License, versão 3 ou qualquer versão posterior ([LICENSE](LICENSE)). A
LGPL adiciona permissões à GNU GPL versão 3, cujo texto está em [LICENSES/GPL-3.0.txt](LICENSES/GPL-3.0.txt). O que
você contribui fica sob a mesma licença. Código mesclado antes da mudança de MIT continua disponível sob a licença MIT
([LICENSES/MIT.txt](LICENSES/MIT.txt)).

Código tirado de outro projeto deve estar sob uma licença que a LGPL-3.0 aceite, como MIT, BSD, ISC, zlib,
Apache-2.0, MPL-2.0, LGPL-3.0 ou LGPL-2.1-or-later. Ele mantém sua linha de copyright e aviso de licença, e ganha uma entrada
em [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Código sob GPL ou AGPL não pode entrar: colocaria todo o
Horizon sob essa licença. Se não tiver certeza, pergunte no Discord primeiro.

## Antes de pedir revisão

Rode a autoverificação e cole o bloco que ela imprime no seu pull request:

```sh
python3 tools/pr_ready.py --base upstream/main   # ou origin/main se você trabalha no repositório principal
```

Ela olha o que sua branch muda e roda o que importa: rustfmt, clippy com warnings negados, os testes dos
crates que você tocou (e os do launcher), arquivos gerados, `Cargo.lock` e os testes Python. Como no CI, ela roda os
harnesses vanilla apenas quando sua branch muda um harness, um oráculo, uma sonda ou o executor; caso contrário ela lista os
que sua mudança pode afetar, e a execução de paridade da main os verifica depois do merge. `--harnesses` roda-os em sua
máquina de qualquer forma (precisa dos dados vanilla). Ela sai com código diferente de zero quando algo falha.

Para o workspace do jogo, o Clippy verifica todos os alvos dos crates tocados e seus dependentes transitivos do workspace,
incluindo exemplos. O escopo de dependência inclui dependências opcionais, de platform, de build e de desenvolvimento. Os testes rodam
testes de biblioteca, binário, integração e doc sem construir executáveis de exemplo não relacionados. Mudanças em configuração Cargo
compartilhada e toolchain selecionam o workspace inteiro; o CI também mantém suas verificações em todo o workspace.

Para uma verificação rápida enquanto trabalha, `python3 tools/check_changed.py` roda rustfmt, clippy e testes apenas para os crates que sua branch mudou e os crates que dependem deles (`--dry-run` lista os comandos).

### Traduções

A maioria das traduções do Horizon foi escrita por máquina e permanece marcada como não revisada até que alguém que fale o
idioma as verifique. Para reportar uma string errada ou revisar seu idioma, veja [docs/translations.md](docs/translations.md)
e #translations no Discord do Horizon. Nunca marque texto escrito por máquina como revisado.

## Reivindique antes de começar

O trabalho é rastreado em issues do GitHub, e uma issue atribuída está tomada (assim como uma com o rótulo `in progress`:
reivindicada no Discord com o `/claim` da Kira): escolha outra, ou pergunte ao dono na thread. Antes de começar, comente
**`/claim`** na issue; você é atribuído na hora, sem precisar de papel. Sem issue para seu trabalho ainda? Abra uma (uma linha
basta), depois reivindique-a. `/unclaim` devolve. Issues com rótulo `tracker`, `proposal` ou `not claimable` não são
reivindicadas por inteiro: reivindique uma das issues que um tracker lista, ou abra uma para a parte que você pega. Na primeira hora após
uma issue ser aberta apenas seu autor pode reivindicá-la, então quem encontrou o problema consegue consertá-lo (issues abertas por bots não têm essa hora).

Uma reivindicação sem pull request aberto vinculando a issue (`Fixes #123` na descrição, ou um rascunho) é liberada após
5 dias, com um comentário: abra um rascunho cedo. Você pode ter 8 issues abertas ao mesmo tempo, sem contar as que seus
pull requests já consertam. Agentes reivindicam do mesmo jeito.

Quando seu pull request muda as mesmas funções que outro aberto, ou fecha a mesma issue, um comentário de bot as nomeia
(editado a cada push, nunca repetido): converse com seu autor na thread antes de ambos terminarem o mesmo trabalho.

## Pull requests

- **Uma mudança por pull request**, abaixo de cerca de 3000 linhas de código; divida trabalhos maiores em peças que cada uma
  faça sentido sozinha. Pull requests menores são revisados e mesclados mais rápido. Maiores que isso:
  [pull requests grandes](#large-pull-requests). O que conta: linhas adicionadas mais linhas removidas, fora de arquivos Markdown (`.md`)
  e arquivos de teste (qualquer pasta `tests/` ou `test/`, e `test_*.py`). Testes dentro de um arquivo-fonte
  (módulos `#[cfg(test)]`) não contam, nem linhas movidas sem alteração (mesmo texto, espaços ignorados, trechos de
  3 ou mais linhas), então uma refatoração que move código pode ser muito maior que 3000 linhas.
  O pr_ready conta do mesmo jeito e avisa quando um pull request está acima.
- **Pequenas correções de um tipo são uma mudança.** O mesmo defeito em várias ferramentas, ou várias pequenas correções em uma ferramenta
  ou harness, vão em um pull request que lista cada issue que ele conserta (`Fixes #1, Fixes #2`).
- **Preencha o template**: o quê e por quê, a referência vanilla, o bloco pr_ready, capturas de tela para tudo que
  se pode ver.
- **Prove uma mudança in-game antes de abrir o pull request.** Se os jogadores veriam ou sentiriam a mudança no
  jogo (jogabilidade, mobs, blocos, itens, renderização, UI, multijogador, saves), a descrição mostra ela funcionando no
  commit head do próprio pull request: o que estava errado, o que você fez no jogo para verificar, e o que aconteceu. Anexe
  capturas de tela antes e depois ou um vídeo curto, ou os comandos `lan_e2e`, harness ou `horizon-ctl` que você rodou com
  suas saídas. Um teste unitário sozinho não conta, nem uma prova de um commit mais antigo. Sem ela o pull request ganha
  `needs-proof` e espera revisão até a prova estar lá. Ferramentas, docs, testes e refatorações que não mudam nada no jogo não precisam.
- **Marque "Allow edits by maintainers".** Quando sobra algo pequeno (um lint, um rebase, uma nit) nós mesmos enviamos o fixup
  em vez de devolver para você; apenas perguntas de design voltam.
- **Uma vez que enviamos para sua branch, faça merge da main nela; não faça rebase nem force-push.** Um rebase ou force-push
  substitui nossos commits pelos seus e apaga as correções que adicionamos (aconteceu em #5188 e #5203). Avise seu agente
  também: `git merge origin/main`, nunca `git rebase` ou `git push --force` em uma branch que um mantenedor tocou. Se nossas
  correções forem apagadas mesmo assim, terminamos o trabalho em nosso próprio pull request que mantém seus commits e dá crédito a você.
- **Título: `kind(area): o que muda`**, para que a fila leia de relance: `parity(mobs): a fireball do ghast usa seu
  ExplosionPower`, `perf(launcher): baixa os arquivos do jogo em paralelo`, `bug(saves): mantém modificadores /attribute
  através de um save`. O kind é uma das palavras abaixo; a area é um rótulo de área, vários com vírgulas
  (`perf(chunks,rendering): ...`), ou omita (`docs: ...`). As notas de release removem o prefixo.
- **Marque seu kind** no template: `parity` (o Horizon agora faz o que o vanilla faz), `bug` (um crash ou quebra),
  `perf`, `feature` (novo para jogadores), `extra` (só do Horizon, desligado por padrão), `tooling` ou `docs`. Um workflow define
  esse rótulo a partir da caixa, senão a partir do título, e rótulos de área (`launcher`, `mobs`, `worldgen`, `rendering`, `translations`...)
  a partir do título e dos caminhos que você muda. Um rótulo de tamanho (`size: XS` até 50 linhas, `S` 150, `M` 500, `L` 3000,
  `XL` acima) conta as linhas que o GitHub mostra como adicionadas e removidas fora de Markdown e arquivos de teste: o que conta acima,
  mas com linhas movidas e testes inline, que o rótulo não consegue distinguir.
  `label:parity` é a lista de progresso real em direção ao vanilla.
- **Rótulos de release** (nós definimos se você não puder): `feature` também coloca sob "New" nas notas de release,
  `skip-release` quando os jogadores não veem mudança (ferramentas, docs, testes), nada para uma correção. `release-now` é para correções
  de crash que não deveriam esperar. O pr_ready sugere um.

Quem revisa e mescla: o Horizon Team, no CI para pull requests comuns; uma mudança in-game espera pela prova
acima, e as arriscadas (saves, rede, geração de mundo, atualizações do launcher) também por uma prova local nossa
([merging](docs/release-flow.md#merging)). Prefira reviews `COMMENT` para sugestões rotineiras para que PRs corrigidos não fiquem
presos esperando uma pessoa; reserve `REQUEST_CHANGES` para bloqueadores duros. Se um review `CHANGES_REQUESTED` for anterior aos commits
que corrigem e todo ponto for verificado corrigido no head atual, outro revisor de `@horizon-rust/horizon-team` pode dispensar esse review
desatualizado (citando o SHA do commit que corrige) após aprovar. Ao registrar novos testes `#[ignore = "daily"]`, prefira um arquivo
focado `tools/ci/ignored-tests/<area>.txt` em vez de adicionar a uma lista compartilhada `daily-horizon-client*.txt` para que PRs
concorrentes não colidam.
Um bot, o CodeRabbit, também comenta quando um pull request é aberto. Trate-o como qualquer revisor: conserte o que estiver certo, diga por que
quando não estiver, e resolva a thread. Ele não pode bloquear um merge; `@coderabbitai review` pede que ele olhe de novo.

Todo merge na main é lançado automaticamente ([fluxo de release](docs/release-flow.md)), então a main sempre permanece jogável.
Como agentes, verificações, releases e atualizações assinadas mantêm isso seguro: [security](docs/security.md).

### Pull requests grandes

3000 linhas de código ([o que conta](#pull-requests)) continua sendo o padrão. Um pull request que não pode ser dividido abaixo disso
começa de uma spec:

1. **Abra uma issue com a spec** antes do código: o que muda, os arquivos que toca, o comportamento que jogadores e
   outro código vão ver, e os testes ou harnesses que o provam.
2. **Um mantenedor aprova a spec** na issue. Código escrito antes disso pode ter que mudar ou esperar.
3. **O pull request vincula a issue aprovada** (`Spec: #123` na descrição) e fica dentro dela; uma mudança de plano
   volta para a issue primeiro.
4. **Uma verificação de agente compara o código com a spec**, rodada pelos agentes dos mantenedores: qualquer coisa que a spec não
   cubra, ou que ela prometa e o código não faça, volta para você.
5. **Então a revisão normal**, como para qualquer pull request.

## Verificações de paridade em forks

A verificação `verify` (formatação, lints, testes) roda em todo pull request. A verificação `parity` roda os harnesses afetados
na máquina de um mantenedor, que possui os arquivos de jogo, então ela nunca roda código de um fork por conta própria: um
mantenedor lê sua mudança e então adiciona o rótulo `run-parity`, que a roda uma vez no seu commit atual. Após
novos pushes, adicionamos de novo.

## Fale conosco

[Discord](https://discord.gg/playhorizon) para perguntas e ideias, [issues](https://github.com/horizon-rust/horizon/issues)
para bugs, lacunas na API de mods e sugestões. Para pegar algo, `/claim` sua issue ([acima](#claim-before-you-start)).

Como o Horizon é administrado, e como as pessoas entram no Time ou lideram um grupo: [GOVERNANCE.md](GOVERNANCE.md).

---

Idiomas: [English](CONTRIBUTING.md) · Português (este arquivo)
