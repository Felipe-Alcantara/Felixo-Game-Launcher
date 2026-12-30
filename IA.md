# IA.md — Linha do tempo de decisões

> **O que é:** o registro cronológico das decisões, dos motivos e das validações do projeto, escrito para quem (pessoa ou agente) chegar depois.
> **Regra:** este arquivo é **append-only**. Acrescente entradas novas no fim, datadas, com contexto, motivo e validação. Nunca reescreva nem apague uma entrada antiga; se uma decisão mudar, registre a mudança em uma entrada nova que explique o porquê.

---

## 📊 Estado atual (resumo vivo)

<!--
  EXCEÇÃO à regra de só acrescentar: esta seção é um resumo reescrevível de onde o projeto está AGORA.
  Atualize a cada mudança de estado. As entradas datadas abaixo continuam intocáveis.
-->

Última atualização: 30/12/2026

- **Fase:** 2 feita no código (Steam, Epic, GOG, jogos avulsos, abertura híbrida), agora com logs, avisos traduzidos, pasta ignorável e testes da tela; a Release mais recente é a v0.1.0 (só Steam).
- **Em andamento:** pendências da Fase 2 e documentação; as tarefas no Notion são a fonte.
- **Próximo passo:** nova Release (a conferência automática do binário roda ao fim dela) e teste do botão Jogar de ponta a ponta; depois, fontes da Fase 3.
- **Decisão de produto pendente:** como o executável dos jogos sem launcher é escolhido (hoje, automático).
- **Risco aberto:** Epic e GOG nunca conferidas contra instalação real; Steam nunca aberta de ponta a ponta.
- **Risco aberto:** a biblioteca gravada pela `main` (esquema v4) não abre na v0.1.0.
- **Risco aberto:** o workflow de conferência do binário só se prova depois de uma tag; o botão **Ignorar**, o rodapé dos logs e o seletor de pasta não foram clicados no aplicativo real.

**Compactação sem perda:** quando este arquivo passar de 500 linhas, mover as entradas datadas mais antigas, na íntegra e sem editar, para `docs/ia-archive/IA-ARCHIVE-<ano>.md` e deixar aqui um ponteiro datado. Mover, nunca apagar.

---

## 05/11/2026 — Fundação do projeto e decisões da v1

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Contexto:** pedido de um repositório open source, no padrão de qualidade Felixo, para um launcher que reúne jogos de qualquer loja ou launcher instalados no computador. Antes de qualquer código houve um questionário de 19 perguntas.
- **Mudança:** documentos de [escopo e roadmap](docs/ESCOPO-E-ROADMAP.md) e de [decisões da v1](docs/DECISOES.md).
- **Motivo:** fixar o que já foi decidido para que o próximo agente ou contribuidor não reabra o assunto, e separar a v1 em fases que terminam em algo que roda.
- **Premissa a confirmar:** a resposta sobre contas e rede foi aberta ("open source, rodando local, baixado em release, busca e adiciona automaticamente em qualquer sistema"). Foi interpretada como *sem login em loja e sem rede obrigatória*; capas online e chave de API ficaram como evolução.
- **Validação:** só documentação; os links são conferidos pelo verificador descrito na entrada "Verificação de links internos".
- **Limitação:** o escopo da v1 é grande (todas as fontes, apagar arquivos, varredura e observador). A ordem das fases é uma proposta.

---

## 05/11/2026 — Levantamento das fontes de jogos e arquitetura-alvo

- **Mudança:** [fontes de jogos](docs/FONTES-DE-JOGOS.md) e [arquitetura-alvo](docs/ARQUITETURA.md).
- **Motivo:** dar à Fase 1 um contrato de fonte estável (a evolução prevista são adaptadores da comunidade) e registrar as armadilhas já medidas.
- **O que foi medido:** em um computador com Windows, a leitura de manifestos da Steam e da Epic, as entradas de desinstalação do registro, os atalhos do Menu Iniciar e a busca por marcadores de arquivo acharam jogos instalados fora de qualquer launcher. A varredura de vários discos levou minutos; bibliotecas apontavam para unidades ausentes; havia pastas de jogo sem manifesto.
- **O que é suposição:** os argumentos de abertura de Riot, Ubisoft, Battle.net, EA e Microsoft Store, e as fontes de Linux e macOS. Estão marcados **a verificar** na tabela.
- **Limitação:** a arquitetura é uma proposta; as travas 3 a 5 das ações no disco ainda não foram aprovadas por quem mantém o projeto.

---

## 05/11/2026 — README em português e inglês

- **Mudança:** [README.md](README.md) e [README.en.md](README.en.md).
- **Motivo:** a decisão 17 pede português e inglês; o README é a porta de entrada para quem não conhece o projeto.
- **Cuidado:** o texto diz com todas as letras que **ainda não há aplicativo para baixar**; o que existe é a base do projeto.
- **Limitação:** a documentação detalhada (`docs/`) está só em português; o README em inglês aponta para ela e avisa.

---

## 05/11/2026 — Guias para agentes e contribuição

- **Mudança:** [AGENTS.md](AGENTS.md), [CLAUDE.md](CLAUDE.md) e [CONTRIBUTING.md](CONTRIBUTING.md); o README passa a ligar para o guia de contribuição.
- **Motivo:** agentes e pessoas precisam do mesmo mapa de leitura e das mesmas regras (git, gate, segurança), sem reler o repositório inteiro. Segue o padrão Felixo.
- **Validação:** links conferidos pelo verificador de links.

---

## 05/11/2026 — Ambiente Python com ruff, pytest e lockfile

- **Mudança:** `pyproject.toml` e `uv.lock`.
- **Motivo:** o padrão pede dependências fixadas, com lockfile. O menu `start_app.py` não tem dependências; só o desenvolvimento usa `ruff` e `pytest`, com versões exatas.
- **Decisão pequena:** `uv` (já usado nos outros projetos do autor), com `package = false` porque não há pacote Python a publicar.
- **Validação:** `uv sync --locked` reproduz o ambiente a partir do lockfile.
- **Limitação:** não há dependência de execução para auditar. A auditoria de dependências entra quando o aplicativo (Fase 1) trouxer pacotes de Rust e de Node.

---

## 05/11/2026 — Menu de entrada start_app.py

- **Mudança:** `start_app.py` e `tests/test_start_app.py`.
- **Motivo:** o padrão Felixo exige um menu interativo como porta de entrada de todo programa. Menu mínimo: Iniciar, Instalar/Setup, Configurar e Status/Sair.
- **Decisões:** usa só a biblioteca padrão, para rodar antes de qualquer instalação; textos em pt-BR e en (decisão 17); configuração em JSON na pasta de configuração de cada sistema, gravada por arquivo temporário para nunca ficar pela metade; fim da entrada (Ctrl+D ou Ctrl+C) encerra sem erro.
- **O que a execução real achou:** rodando o menu por pipe no PowerShell 5.1, a primeira linha chegou com um BOM (`﻿`) e a opção válida foi recusada. Os testes unitários não pegavam isso. A leitura de entrada foi centralizada em `Contexto.perguntar`, que descarta o BOM, e ganhou teste de regressão.
- **Limitação declarada (shortcut):** "Iniciar" só avisa que o aplicativo não existe; deve ser ligado ao `npm run tauri dev` na Fase 1.
- **Validação:** testes automatizados do menu, da configuração e dos caminhos por sistema (Windows, macOS e Linux simulados). O CI nos três sistemas entra na entrada "CI em Windows, Linux e macOS".

---

## 05/11/2026 — Verificação de links internos

- **Mudança:** `scripts/qualidade/verificar_links.py` e `tests/test_verificar_links.py`.
- **Motivo:** o critério de pronto do padrão inclui "links internos válidos". Com tanta documentação ligada entre si, conferir à mão não escala.
- **Decisão:** ignora links externos, âncoras puras e qualquer coisa dentro de código; todo o resto que parece link precisa apontar para um arquivo que exista.
- **Validação:** testes cobrindo link bom, quebrado (com arquivo e linha), âncora, código e pastas ignoradas; rodado sobre o próprio repositório.
- **Limitação:** não confere se a âncora (`#secao`) existe dentro do arquivo.

---

## 05/11/2026 — CI em Windows, Linux e macOS

- **Mudança:** `.github/workflows/ci.yml`.
- **Motivo:** o padrão exige multiplataforma, e há histórico de testes que só passavam no Windows (decisão 14). É gratuito em repositório público.
- **O que roda:** `ruff`, `pytest` e a verificação de links, em Ubuntu, Windows e macOS, com Python 3.11 e 3.13. Ações fixadas por versão principal, `persist-credentials: false` e permissão mínima (`contents: read`).
- **Limitação:** o CI ainda não gera binários nem Release; isso entra com o aplicativo (Fases 1 e 2). O resultado da primeira execução será registrado em entrada própria, depois do push.

---

## 05/11/2026 — Primeira execução do CI

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Contexto:** primeiro envio da `main` (10 commits). O GitHub recusou a primeira tentativa porque o token do `gh` não tinha o escopo `workflow`, exigido para enviar arquivos de `.github/workflows/`. O mantenedor concedeu o escopo e o envio foi refeito.
- **Resultado medido:** execução [42055149702](https://github.com/Felipe-Alcantara/Felixo-Game-Launcher/actions/runs/42055149702) no commit `c5415f4`, com 6 de 6 jobs verdes (Ubuntu, Windows e macOS, com Python 3.11 e 3.13), em cerca de 10 minutos.
- **O que isso prova:** `ruff`, os 28 testes e a verificação de links passam nos três sistemas. Os testes de caminho de configuração, que simulam cada sistema, passaram também em cada sistema real.
- **Limitação:** o CI valida o menu e a documentação; o aplicativo (Fase 1) ainda não existe, então ainda não há o que testar além disso.

---

## 05/11/2026 — Premissa e travas adotadas; início da Fase 1

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Contexto:** com o CI verde, o mantenedor respondeu "Pode ir fazendo tudo" ao resumo de pendências (Fase 1, premissa da decisão 2, travas 3 a 5 das ações no disco e registro no Notion).
- **Decisão:** a premissa da decisão 2 e as travas 3 a 5 viram regras do projeto, e o início da Fase 1 está autorizado.
- **Motivo:** as travas só restringem (agir dentro da pasta de instalação, bloquear em disco ausente, testar em pastas temporárias), então adotá-las é o caminho conservador.
- **Limitação:** a aprovação veio em bloco, não item a item. Para afrouxar uma trava, o mantenedor precisa dizer isso explicitamente.

---

## 05/11/2026 — Núcleo Rust: fonte Steam

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** workspace Cargo e `crates/fontes` (contrato `Fonte`, leitor VDF, fonte Steam e o exemplo `detectar`). O `Cargo.lock` passa a ser versionado, por ser um aplicativo.
- **Decisões:** `detectar` devolve `Deteccao { jogos, avisos }` e nunca falha, para que um disco ausente ou um manifesto corrompido não derrube os demais jogos. `abrir` recebe só o identificador dentro da fonte; a proposta da arquitetura usava o `Jogo` inteiro e uma lista de plataformas, que ficam para quando houver a segunda fonte. A arquitetura foi atualizada no mesmo passo.
- **Validação de fronteira:** o `appid` só aceita dígitos (ele vira URL) e o `installdir` não pode ter separador nem `..` (será a base das ações no disco).
- **Medido:** 24 testes verdes e `clippy -D warnings` limpo. Contra uma instalação real da Steam, o exemplo achou 30 jogos, os mesmos de um levantamento feito à mão, e transformou a biblioteca de um disco ausente em aviso.
- **Achado de ambiente:** o toolchain `gnu` do Rust com o gcc do MSYS2 falha ao linkar quando o diretório de build tem acento no caminho: o `ld.exe` não encontra os objetos. Definir `CARGO_TARGET_DIR` num caminho ASCII resolve.
- **Limitação:** a abertura (`steam://rungameid/...`) só foi testada com identificadores inválidos; a abertura de verdade depende do aplicativo.

---

## 05/11/2026 — Biblioteca local em SQLite

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** `crates/biblioteca`, a camada que guarda os jogos detectados.
- **Decisões:** o esquema é versionado por `PRAGMA user_version`, e um banco criado por versão mais nova é recusado sem tocar no arquivo. A sincronização roda numa transação só. O banco usa WAL e espera até 5 s por trava, porque a varredura e o observador gravam ao mesmo tempo. A busca trata `%` e `_` digitados como texto, e o `ORDER BY` vem de um enum, nunca de texto do usuário.
- **Regra central, testada:** jogo que some da detecção fica indisponível e guarda a última vez em que foi visto; nunca é removido. Sincronizar uma fonte não mexe nas outras.
- **Medido:** 14 testes verdes (incluindo reabrir o arquivo, duas conexões gravando e versão futura) e `clippy -D warnings` limpo no workspace.
- **Limitações:** o `LIKE` do SQLite ignora maiúsculas só em ASCII, então a busca sem acento fica para depois. Caminhos que não são UTF-8 são gravados com perda.

---

## 05/11/2026 — Interface web em TypeScript

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** `ui/` (Vite e TypeScript), `package.json` com versões exatas e `package-lock.json`. A tela lista os jogos, com busca, ordenação por nome ou tamanho, botões Atualizar e Jogar, em português e inglês.
- **Decisões:** o nome do jogo vem do disco, então entra sempre como texto e nunca como HTML. A camada `api.ts` fala com o shell Tauri e, só em desenvolvimento no navegador, com dados simulados que o build de produção descarta. A paridade dos textos entre idiomas é garantida pelo compilador (`Record<Chave, string>`) e por um teste dos `{marcadores}`.
- **Bug achado por teste:** `ehChave("toString")` devolvia verdadeiro porque o operador `in` enxerga propriedades herdadas; corrigido com `Object.hasOwn`.
- **Achado de acessibilidade:** a borda dos campos e botões tinha 1,4:1 a 1,6:1 de contraste, abaixo dos 3:1 exigidos para elementos de interface. Ganhou um token próprio (`--borda-controle`, acima de 4,4:1). Os textos ficaram entre 7,3:1 e 18,4:1. As razões foram calculadas, não estimadas.
- **Medido:** checagem de tipos limpa, 18 testes, build de produção (JS de cerca de 8 kB) e `npm audit` sem vulnerabilidades. No navegador, com a simulação: busca, ordenação (tamanho desconhecido por último), troca de idioma, 0 campos sem rótulo, 0 botões sem nome acessível, foco visível e nenhum erro no console. Um nome de jogo com `<img onerror=…>` apareceu como texto e a página ficou com 0 imagens.
- **Limitações:** os avisos da detecção chegam em português do núcleo (marcado como `shortcut` no código). A tela ainda não rodou dentro do Tauri. O leiaute estreito (celular) foi escrito em CSS mas não foi testado em tela pequena.

---

## 05/11/2026 — Abrir jogo pela biblioteca

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** `Biblioteca::abrir_jogo` e os erros `JogoNaoEncontrado`, `JogoIndisponivel`, `FonteDesconhecida` e `Fonte`.
- **Decisão:** a regra "jogo indisponível não abre" mora na biblioteca, não no shell do Tauri. A arquitetura diz que a borda não tem regra de negócio, e assim a regra é testável com uma fonte falsa, sem abrir janela. Abrir um jogo de disco ausente faria o launcher original tentar reinstalá-lo ou falhar de forma confusa.
- **Medido:** 19 testes na biblioteca (5 novos, incluindo o que garante que a fonte não é chamada quando o jogo está indisponível) e `clippy -D warnings` limpo.

---

## 05/11/2026 — Ícone do aplicativo gerado por script

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** `scripts/icones/gerar_icone.py` (só biblioteca padrão), o ícone-fonte em `assets/` e os formatos gerados pelo Tauri CLI em `src-tauri/icons/` (o Tauri exige o `.ico` para compilar no Windows).
- **Motivo:** um ícone próprio e reproduzível, sem baixar arte de terceiros nem depender de licença alheia. Os formatos de Android, iOS e da Microsoft Store foram descartados: o aplicativo é só para desktop.
- **Medido:** 3 testes (PNG válido com CRC correto, cantos transparentes, play branco sobre fundo em degradê); o ícone de 1024 pixels sai em cerca de 4 s.

---

## 05/11/2026 — Detecção da Steam em paralelo e com uma sondagem por disco

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **O que aconteceu:** ao rodar o aplicativo de verdade, a tela ficou em "Atualizando…" e o banco com 0 jogos. Os testes de unidade não pegavam isso. Cronometrada sozinha, a detecção levava **28,9 s**; cada acesso ao leitor de cartão vazio custava cerca de 4,7 s, e o código sondava a unidade ausente várias vezes (verificar, canonicalizar e ler).
- **Mudança:** cada biblioteca é sondada uma única vez (`read_dir`) e todas são lidas ao mesmo tempo (`std::thread::scope`), mesclando o resultado na ordem do VDF para continuar determinístico. A comparação de pastas deixou de usar `canonicalize` (que consulta o disco) e passou a normalizar o texto.
- **Medido:** a detecção contra a mesma instalação real caiu de 28,9 s para **2,2 s**, com o mesmo resultado (30 jogos e o mesmo aviso do disco ausente). 29 testes nas fontes, 4 novos (grafias do registro e do VDF, várias bibliotecas e ordem dos avisos).
- **Limitação:** links simbólicos não são resolvidos na comparação de pastas; dois links para a mesma biblioteca só repetem avisos (marcado como `shortcut` no código).

---

## 05/11/2026 — Aplicativo Tauri e contrato com a interface

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** `src-tauri` (Tauri 2, três comandos, CSP restritiva e permissões mínimas) e `crates/ipc` (`ErroApp` e `Atualizacao`). A biblioteca ganhou testes do formato JSON de `Jogo` e de `Ordem`.
- **Decisão:** os tipos do contrato ficam fora do shell. Motivo medido: o executável de teste de um crate Tauri não abre no Windows (`0xC0000139`, falta o manifesto do Common Controls v6), o que vale também para o toolchain MSVC. O shell não tem testes de unidade (`test = false`, com o motivo escrito no manifesto) e o que dá para testar mora em `ipc`, `biblioteca` e `fontes`.
- **Verificado rodando o aplicativo de verdade** (janela do WebView2 inspecionada por depuração remota, banco limpo antes): a tela chegou a "Biblioteca atualizada: 30 detectados, 30 novos", com 30 linhas, o aviso do disco ausente e 30 jogos no SQLite. A captura da janela real mostrou os tamanhos corretos.
- **Medido:** `clippy -D warnings` limpo no workspace; 21 testes na biblioteca, 29 nas fontes e 5 no contrato.
- **Achados de ambiente:** com o toolchain `gnu` do Rust e o MSYS2, o `windres` não abre o ícone quando o caminho **do código** tem acento (antes, o `ld.exe` já falhava com acento no caminho do build). O `tauri-build` canonicaliza o caminho, então nem uma junção resolve; compilei por um espelho em caminho ASCII. Isso não afeta o CI do GitHub.
- **Limitações:** o botão Jogar foi testado só com identificadores inválidos e pelas regras da biblioteca; abrir um jogo de verdade não foi feito, porque lançaria um jogo no computador de quem testou. Linux e macOS ficam por conta do CI.

---

## 05/11/2026 — Guia de desenvolvimento

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** `docs/DESENVOLVIMENTO.md` (requisitos por sistema, comandos do dia a dia e as armadilhas medidas), ligado do README, do `CONTRIBUTING.md` e do `AGENTS.md`, que também ganharam o gate do Rust e da interface.
- **Correção de uma afirmação minha:** o guia dizia, no começo do dia, que o acento só atrapalhava no diretório de build. A medição seguinte mostrou que o `windres` também falha quando a pasta do código tem acento, e o guia foi corrigido antes de ser commitado.
- **Medido x suposto:** as duas falhas por acento foram observadas; a alternativa com o Build Tools da Microsoft (MSVC) é o caminho oficial do Tauri, mas não foi exercitada neste computador, que não tem o Build Tools.

---

## 05/11/2026 — Correção de uma afirmação sobre o executável de teste do Tauri

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Correção:** a entrada "Aplicativo Tauri e contrato com a interface" diz que o executável de teste de um crate Tauri não abre no Windows "também com o toolchain MSVC". Isso **não foi medido**: o erro `0xC0000139` foi observado só com o toolchain GNU. Com o MSVC é um problema conhecido do Tauri, mas não foi reproduzido aqui. Os documentos de desenvolvimento e de arquitetura foram ajustados; esta entrada preserva o registro anterior, como manda a regra de só acrescentar.
- **Efeito prático:** nenhum. O shell tem `test = false`, então o CI do Windows não tenta abrir esse executável de qualquer forma.

---

## 05/11/2026 — CI com Rust e interface nos três sistemas

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** o CI ganha o job `interface` (tipos, testes, build e `npm audit` com Node 22) e o job `rust` em Ubuntu, Windows e macOS: `cargo fmt --check`, `clippy -D warnings` e testes em todo o workspace, com `--locked`. O Tauri embute a interface já compilada, então o job compila a interface antes do `cargo`. No Linux instala os pacotes do WebKitGTK.
- **Motivo:** o shell Tauri só compila de verdade nos três sistemas, e a promessa do README de testar nos três precisa ser verdade para o Rust também.
- **Limitação:** este job nunca rodou fora do computador do autor, que usou o toolchain GNU; o MSVC, o Linux e o macOS são exercitados pela primeira vez no GitHub. O resultado será registrado em entrada própria.

---

## 05/11/2026 — Release por tag

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** `.github/workflows/release.yml`: ao enviar uma tag `v*`, compila o aplicativo em Windows, Ubuntu 22.04 e macOS com `tauri-apps/tauri-action` e publica os instaladores numa Release marcada como pré-lançamento. Só o job de publicação tem permissão de escrita.
- **Decisões:** pré-lançamento porque os binários **não têm assinatura de código**: o Windows pode mostrar o SmartScreen e o macOS pode pedir para abrir pelo menu de contexto. O macOS é o `macos-latest`, que hoje é Apple Silicon: não há build para Mac com Intel ainda.
- **Limitação:** o workflow nunca rodou. Ele só será exercitado quando a primeira tag for enviada; o resultado entra em entrada própria.

---

## 05/11/2026 — Versão 0.1.0

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** a versão do aplicativo (`tauri.conf.json`, `src-tauri/Cargo.toml`, `package.json` e os lockfiles) passa de 0.0.0 para 0.1.0. Os crates internos continuam em 0.0.0, porque não são publicados.
- **Motivo:** os instaladores da Release herdam a versão do `tauri.conf.json`; uma tag `v0.1.0` com binários chamados 0.0.0 confundiria quem baixa.

---

## 05/11/2026 — Estado da Fase 1 no README e no roadmap

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** o README (em português e em inglês) passa a dizer o que o aplicativo já faz, sem prometer instalador, e o roadmap ganha a coluna "Estado": Fase 0 feita, Fase 1 em andamento, as demais por fazer.
- **Cuidado:** o texto diz com todas as letras que o botão Jogar ainda não foi testado de ponta a ponta e que não há instalador para baixar. Isso muda quando a primeira Release existir e for conferida.

---

## 05/11/2026 — Resultado do CI do Rust e da interface

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Resultado medido:** execução [42063499358](https://github.com/Felipe-Alcantara/Felixo-Game-Launcher/actions/runs/42063499358) no commit `a54f754`: **10 de 10 jobs verdes**. São os 6 de qualidade (Python 3.11 e 3.13), a interface (tipos, testes, build e `npm audit`) e o Rust em Ubuntu, Windows e macOS (`fmt`, `clippy -D warnings` e testes, com `--locked`).
- **O que isso prova:** o aplicativo Tauri compila e passa no `clippy` nos três sistemas, e o Windows do GitHub usa o toolchain MSVC, que não existe no computador do autor. Até aqui o Rust só tinha rodado com o toolchain GNU.
- **O que não prova:** abrir um jogo de verdade, nem que os instaladores sejam gerados; o `cargo` do CI não empacota. O shell tem `test = false`, então a suposição de que o executável de teste do Tauri também quebra no MSVC continua não medida.
- **Próximo:** a tag `v0.1.0` foi enviada para exercitar o workflow de Release pela primeira vez; o resultado entra em entrada própria.

---

## 05/11/2026 — Release v0.1.0 publicada e conferida no Windows

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Resultado medido:** a [Release v0.1.0](https://github.com/Felipe-Alcantara/Felixo-Game-Launcher/releases/tag/v0.1.0) saiu da execução `42064331955`, com os três jobs verdes (Windows, Ubuntu 22.04 e macOS), como pré-lançamento. Arquivos: `.exe` e `.msi` (Windows, 2,6 e 3,8 MB), `.deb`, `.rpm` e `.AppImage` (Linux) e `.dmg` e `.app.tar.gz` (macOS, Apple Silicon).
- **Conferido de verdade:** o `.msi` foi baixado numa pasta vazia, extraído com `msiexec /a` (sem instalar; SHA-256 `5BCFFA5C6742CBAD2CDB7D227C977257E95A884B62F0B754E1DE8E83FE1A7FC7`) e o executável de produção (MSVC, 10,4 MB) foi rodado com a janela inspecionada por depuração remota. A página era `http://tauri.localhost/`, sem servidor de desenvolvimento; a tela mostrou 30 jogos, o aviso do disco ausente, o CSS carregado sob a CSP e o console vazio; o banco ficou com 30 jogos.
- **Não conferido:** os pacotes de Linux e macOS não foram abertos por ninguém, só gerados. Não há build para Mac com Intel. O botão Jogar segue sem teste de ponta a ponta.
- **Correção de uma suposição:** a entrada "Release por tag" dizia que o workflow nunca tinha rodado e que o MSVC era um risco; agora o MSVC compilou o shell no CI e gerou um executável que funciona.

---

## 05/11/2026 — Levantamento de pendências contra os guias do padrão

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Contexto:** o mantenedor pediu para ler todos os guias do Felixo System Design e organizar as pendências, melhorias e próximas fases na base de tarefas dele.
- **O que foi lido:** os documentos obrigatórios inteiros (guia mínimo de qualidade, padrões obrigatórios, política de git, guia do `start_app.py`, guia de README, guia de backend, seções 9 e 10 do guia de frontend e o template do `IA.md`) e o propósito de cada guia de domínio. **Aplicam-se** ao launcher o painel de coleção com filtros, o onboarding, o heatmap de atividade e a integração com a API do GitHub. Não se aplicam: CPF, cifra, scraping, Railway, calendário, partículas, árvores e componentes em React.
- **Resultado:** 41 tarefas novas, organizadas por fase e por tema: 20 de produto (Fases 2 a 6), 15 de adequação ao padrão, 2 funcionalidades (atualização e primeira abertura), 2 ideias para quem quiser contribuir e 2 de ambiente e organização. Ligações: 29 (25 entre tarefas irmãs e 4 de dependência). Há ainda uma tarefa de melhoria da ferramenta de importação, aberta no repositório dela.
- **Lacunas do projeto contra o padrão, medidas:** o `start_app.py` é um menu numérico e o “Iniciar” não inicia nada; o README não tem 5 das seções obrigatórias do guia; o `IA.md` não tem o resumo vivo do template; `docs/` está só em português, contra a decisão 17; a auditoria de dependências cobre só o `npm`; não há nenhum log; a busca não tem limite de tamanho; `ui/src/main.ts` tem 0 teste; nada confere automaticamente o binário publicado; a versão é alterada à mão em vários arquivos; o perfil de comunidade do GitHub está em 57%.
- **Como foi feito:** o comando `importar-tarefas` da CLI de Notion do autor já valida o lote contra o schema, resolve as citações em links, liga as relações e gera a seção de tarefas relacionadas; foi estendido o uso dele, em vez de escrever outro script. A importação foi idempotente: uma falha de rede no meio foi completada repetindo o comando, sem duplicar nada (46 títulos únicos).
- **Exceção manual registrada:** em 2 páginas a seção “Tarefas relacionadas” foi escrita à mão, porque o importador a pula quando o corpo já cita a tarefa irmã; a correção virou uma tarefa na ferramenta.
- **Limitação:** o campo Repositório do Notion é um select fechado sem a opção do launcher e foi deixado em branco, em vez de alterar o schema da base sem pedir.

---

## 05/11/2026 — Revisão das tarefas contra os cinco guias lidos por inteiro

- **Agente:** Buscar por jogos (Claude) · **Repositório:** Felixo-Game-Launcher
- **Contexto:** o levantamento anterior só folheou quatro guias de domínio. O mantenedor aprovou ler por inteiro os cinco que as tarefas citam ou que tocam o trabalho (painel de coleção com filtros e views, onboarding e ajuda, heatmap de atividade, integração com a API do GitHub e Notion como base de dados) e corrigir o que divergisse.
- **Divergências corrigidas no texto das tarefas:** (1) Atualização atribuía ao guia a regra "sem token no cliente"; o guia guarda o token no navegador para repositórios privados, e não usar token é decisão do launcher. (2) Histórico de uso previa gravar só o último clique; o heatmap do guia agrega uma lista de sessões, então passou a ser uma linha por abertura, e o último jogado sai da mesma tabela. (3) Atualização mandava ler `releases/latest`, que devolve 404 enquanto todas as Releases forem pré-lançamento (medição abaixo).
- **Medido, sem token, em 05/11/2026:** a v0.1.0 tem `prerelease = true`; `GET .../releases/latest` devolveu 404, `GET .../releases` devolveu a v0.1.0 e `GET .../releases/tags/v0.1.0` devolveu 200. Sem `User-Agent` a API respondeu 403; com ele, o limite sem token era de 60 por hora. Vale para a futura implementação em Rust: o cliente precisa mandar o próprio `User-Agent`.
- **Lacunas acrescentadas em seções "Revisão contra o guia" (5 tarefas):** filtros (semântica OU para a loja, que é valor único, contra o E das tags do guia; validação também no Rust; `aria-pressed` e `aria-expanded`; estado vazio; prefixo nas chaves do `localStorage`), histórico (métrica de aberturas por dia, fuso local, agregação no SQLite, sem `date-fns`, `react-tooltip` nem `lucide-react`), onboarding (passo único antes do tour; chave com versão; conteúdo como texto por causa da CSP; diálogo, foco e `prefers-reduced-motion`, que o código do guia não cobre), atualização (403 sem nova tentativa; chamada no lado Rust por causa do `connect-src`) e Avulsos (a citação do guia ganhou o motivo).
- **Guia do Notion:** nenhuma tarefa o cita. O que foi feito no Notion nesta sessão já segue o que ele pede (importação idempotente por título, tipos corretos, relações em vez de fusão, mudança reversível); nenhuma divergência encontrada.
- **Pendência da entrada anterior resolvida:** com aprovação do mantenedor, a opção `Felixo-Game-Launcher` foi criada no select Repositório mantendo as 39 existentes (cópia antes e mesmos ids conferidos depois) e preenchida nas 46 tarefas. Releitura das 2.601 linhas: nenhuma sumiu e só as 46 mudaram. Falta a coluna Projeto, que depende do sincronizador do GitHub.
- **Limites:** a comparação foi entre o texto dos guias e o texto das tarefas; nenhum código do launcher mudou. A recusa sem `User-Agent`, o limite de 60 por hora e o 404 do `latest` foram medidos; o uso do 429 pelo GitHub vem da documentação da API, não de medição nem do guia.
---

## 21/12/2026 — Fase 2: Epic, GOG, abertura híbrida e jogos avulsos

- **Agente:** Launcher de jogos (Claude) · **Repositório:** Felixo-Game-Launcher · **Início:** 08:17 · **Registro:** 08:45
- **Contexto:** o mantenedor pediu "siga os guias e vá fazendo tudo até a fase 4". Esta entrada cobre a Fase 2; as Fases 3 e 4 têm entradas próprias.
- **O que entrou:** abertura híbrida (o jogo ganha `executavel`; a biblioteca abre pelo launcher e, se a fonte responde `SemLauncher` ou falha, pelo executável); reconhecimento da pasta de um jogo (executável principal por pontuação, tamanho, marcadores); fontes Epic Games e GOG; jogos avulsos por pasta com a configuração no SQLite (esquema v3: `pastas_avulsas` e `ajustes`); `detectar_todas`, que roda as fontes ao mesmo tempo e descarta o jogo de fonte genérica que está dentro da pasta de um jogo de loja; painel de pastas na tela, com seletor de pasta do sistema; `vite` 8.3.6 → 8.4.5. O idioma pt-BR e en da Fase 2 já existia desde a Fase 1.
- **Medido (testes):** 33 na biblioteca, 89 em fontes, 6 no ipc, 22 na interface, 31 em Python; `clippy -D warnings`, `rustfmt`, `ruff` e verificação de links limpos. `npm audit` passou de 1 vulnerabilidade crítica (vite 8.3.6, GHSA-p4f5-76q4-ffq7, no servidor de desenvolvimento) para 0; o problema era anterior a esta sessão e deixaria o job da interface do CI vermelho.
- **Medido (dados reais, só leitura):** a fonte de avulsos foi rodada nas pastas de jogos do computador (J:, H:, P:, C:, F:). Achou três defeitos que os testes sintéticos não pegavam, hoje com teste: (1) `TLauncher-Installer-1.9.5.1.exe` solto na raiz de `Jogos piratas` fez o contêiner virar um jogo, porque a lista de instaladores só olhava o começo do nome; (2) o Fortnite da Epic, que guarda o programa em `FortniteGame/Binaries/Win64`, virava dois jogos falsos (projeto e `Engine`); (3) pastas como `live` davam o nome `live` ao VALORANT. Depois da correção, 20 jogos de 6 pastas saíram com nome e executável certos em cerca de 2 s.
- **Medido (aplicativo real):** o app foi dirigido pelo protocolo de depuração do WebView2. Adicionar pasta, achar jogo dentro de contêiner, pasta inexistente e raiz de disco recusadas com a mensagem em português, remoção em dois cliques (2 jogos saíram da biblioteca, 0 arquivos apagados do disco) e o botão **Jogar** de um jogo sem launcher: um programa de teste gravou `cwd=` igual à pasta do jogo, provando a abertura híbrida e a pasta de trabalho.
- **Incidente, declarado:** o primeiro teste isolou o aplicativo só por `APPDATA` e `LOCALAPPDATA`, e isso não funciona no Windows: o Tauri pergunta a pasta ao sistema. O app gravou na biblioteca real (`%APPDATA%\io.github.felipe-alcantara.game-launcher`), que passou do esquema v1 para o v3. Conferido numa cópia: continuam as mesmas 30 jogos da Steam, nenhum avulso, nenhuma pasta; o banco era o artefato do teste da Release v0.1.0 (última gravação em 05/11). Efeito que fica: esse banco não abre mais na v0.1.0 (`VersaoFutura`). Correção: a variável `FELIXO_GAME_LAUNCHER_DADOS` troca a pasta de dados; foi verificado que a pasta nova é criada e que a biblioteca real não muda (tamanho e data iguais antes e depois).
- **Não conferido:** Epic e GOG contra uma instalação real (este computador não tem jogos delas; os testes usam manifestos e chaves fabricados). O botão "Procurar…" do seletor nativo (o diálogo do sistema não é dirigível por CDP; o caminho digitado foi testado). Linux e macOS: só pelo CI.
- **Decisões minhas, para revisão:** só `.exe` conta como programa no Windows; nomes genéricos de pasta usam o da pasta de cima; remover uma pasta tira da biblioteca os avulsos dela (decisão explícita do usuário, ao contrário do disco ausente, que só deixa o jogo indisponível).

---

## 29/12/2026 — README e roadmap na estrutura obrigatória

- **Agente:** documentação do launcher (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** README em português e inglês na ordem do guia de README (badges, índice, árvore, funcionalidades com a situação de cada uma, limites, autor, convite), com Epic, GOG, avulsos e abertura híbrida descritos com os limites reais; o roadmap ganhou "Ideias para quem quiser contribuir". O verificador de links passou a conferir âncoras, e dois testes que esperavam que âncoras fossem ignoradas mudaram junto.
- **Depende de outra entrega:** o trecho sobre `SHA256SUMS.txt` vale a partir da próxima Release.
- **Não conferido:** `npm ci` e `npm run tauri -- dev` do README não foram executados nesta mudança; a renderização no GitHub (badges e âncoras) também não.

---

## 29/12/2026 — Guia para criar uma fonte

- **Agente:** documentação do launcher (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** `docs/CRIANDO-UMA-FONTE.md` com contrato, passo a passo e checklist, e uma fonte de brinquedo em `crates/fontes/examples/fonte_exemplo.rs`, ligados a partir do CONTRIBUTING, dos READMEs e da arquitetura.
- **Não conferido:** o exemplo foi escrito a partir do código atual e **não foi compilado, formatado com `rustfmt` nem executado** (pouca memória no computador). O `clippy --all-targets` do CI o compila.

---

## 29/12/2026 — Resumo vivo e regra de compactação

- **Agente:** documentação do launcher (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** seção "Estado atual (resumo vivo)" no topo, como no template de contexto, e limite de 500 linhas para mover o histórico antigo para `docs/ia-archive/`. Nada foi movido nem alterado nas entradas antigas.

---

## 29/12/2026 — Dependências auditadas, arquivos de comunidade, somas da Release e script de versão

- **Agente:** dependências e CI do launcher (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** actions fixadas por SHA; job `auditoria` (pip-audit e cargo audit), Dependabot mensal e política de atualização; código de conduta, templates e `SECURITY.md`; `SHA256SUMS.txt` e notas geradas em cada Release; `scripts/versao/subir_versao.py`, com `--conferir` no CI e na Release.
- **Validação:** testes em Python; `npm audit` sem vulnerabilidades; o script subiu a versão numa cópia com npm e cargo reais, mudando só as linhas de versão; cada SHA conferido contra a tag oficial.
- **Não conferido:** os jobs `conferir` e `somas e notas` só rodam numa tag `v*`. O `SECURITY.md` aponta para o aviso privado de vulnerabilidades do GitHub, que precisa ser ligado nas configurações do repositório.

---

## 29/12/2026 — Menu de entrada por setas, com as quatro ações funcionando

- **Agente:** menu do launcher (Claude) · **Repositório:** Felixo-Game-Launcher
- **Motivo:** o menu numérico não cumpria o guia do `start_app.py`: Iniciar não iniciava, Instalar só listava e Configurar só trocava o idioma.
- **Decisões:** `questionary` e `rich` instalados pelo próprio script em `.venv`; menu numérico só com a biblioteca padrão quando não há terminal interativo; porta diferente de 1420 passada ao `tauri dev` por `--config`; parar o aplicativo pede confirmação e, no Windows, não força o encerramento.
- **Dependência:** `pytest` 9.0.3, que corrige PYSEC-2026-1845.
- **Validação:** 64 testes; no Windows, status, saída redirecionada e primeira execução (com e sem `uv`) rodados de verdade.
- **Não conferido:** `tauri dev`, abrir e parar o aplicativo e `npm ci` pelo menu (só com dublê); Linux e macOS ficam para o CI.

---

## 29/12/2026 — Segurança do IPC, abertura pelo executável e amostras das fontes

- **Agente:** Rust do launcher (Claude) · **Repositório:** Felixo-Game-Launcher
- **Mudança:** dependências com falha conhecida atualizadas (`serde_json`, `url`, `cookie` e `libsqlite3-sys`, pelo `rusqlite` 0.41); a interface tratada como fronteira de confiança, com busca limitada a 256 bytes e caminho a 4096, e permissões da janela reduzidas; erro de banco chega à tela só como `biblioteca`.
- **Decisão:** o executável só é aberto se ficar dentro da pasta do jogo depois de resolvidos os links; a GOG ignora caminho de fora e a Epic recusa `InstallLocation` suspeito. Um jogo cujo executável é um link para fora da própria pasta passa a ser recusado.
- **Amostras:** em `crates/fontes/amostras/`, a Steam com o formato real e valores inventados, e a Epic pela documentação, ainda não conferida contra arquivo real.
- **Validação:** testes dos três crates, `clippy` com avisos como erro e `fmt` no Windows; 22 testes da interface; mutação no bit de "instalado" e no limite de tamanho reprovada pelos testes.
- **Não conferido:** o aplicativo aberto (tela e seletor de pasta) e Linux e macOS, que ficam para o CI.

---

## 30/12/2026 — Mensagens próprias para cada falha ao abrir um jogo

- **Motivo:** os erros da abertura chegavam à tela como texto em português vindo do núcleo, mesmo com a interface em inglês, e um arquivo sem permissão de execução era anunciado como inexistente.
- **Mudança:** `ErroApp` ganhou um código por causa (sumido, fora da pasta, sem permissão, bloqueado por antivírus ou política, sem launcher); a tela traduz.
- **Decisão pendente (de produto):** como o executável é escolhido. Hoje é automático, por pontuação (`pasta_de_jogo.rs`), sem pedir confirmação. Alternativas: (a) manter; (b) o usuário confirma ou troca o programa uma vez e o launcher lembra, o que pede coluna nova no banco e tela; (c) perguntar só quando houver mais de um candidato com pontuação próxima.
- **Não conferido:** bloqueio real por antivírus (os códigos 225, 226 e 1260 vêm da documentação do Windows) e a permissão negada no Linux e no macOS, que só o CI compila e testa.

---

## 30/12/2026 — Ignorar uma pasta achada por engano nos jogos avulsos

- **Mudança:** botão **Ignorar** nos jogos avulsos, lista "Pastas ignoradas" com **Voltar a mostrar** e tabela `pastas_ignoradas` (esquema v4). Nada é apagado do disco.
- **Decisão:** o descarte fica em `sincronizar`, não na fonte: um único lugar, que também vale para uma detecção que já estava em andamento. O total "detectados" passou a contar o que foi gravado. Ignorar vale para a pasta e o que está dentro dela.
- **Validação:** testes da biblioteca (sobrevive a reabrir, desfaz, recusa jogo de loja, não toca no disco) e da tela com a simulação.
- **Não conferido:** o botão no aplicativo real. Uma biblioteca no esquema v4 não abre em versões anteriores.

---

## 30/12/2026 — Testes da tela no DOM, acessibilidade e leiaute estreito

- **Mudança:** `main.test.ts` carrega o HTML real com os dados simulados (lista, indisponível, nome com HTML, idioma, busca, ignorar, `axe-core` nos dois idiomas, coluna da loja a 1024 e 375 px); `contraste.test.ts` calcula as razões dos tokens nos dois temas. Rodam no `npm test`, que o CI já executa.
- **Dependências novas (só de desenvolvimento):** `happy-dom` e `axe-core`.
- **Validação:** tirar o `label` da busca reprovou o `axe`; mudar a largura da regra `@media` reprovou o teste de 375 px.
- **Limites:** a regra de contraste do `axe` fica desligada (o DOM de teste não desenha) e nada prova que o conteúdo cabe em 375 px; isso continua sendo conferência visual.

---

## 30/12/2026 — Registros em arquivo, com rotação

- **Mudança:** `felixo_ipc::registro` grava atualizações, tempo por fonte e por biblioteca, avisos e erros; caminho no rodapé da janela (com botão para abrir a pasta) e no **Status** do menu.
- **Decisão:** sem `tracing` nem plugin. A tarefa sugeria `tracing`, mas o `tracing-appender` não gira por tamanho; um módulo curto, com a biblioteca padrão, faz o que foi pedido e é testável fora do shell. Rever se aparecer necessidade de níveis por módulo ou de eventos de dependências.
- **Privacidade:** a pasta do usuário vira `~` (também com acento e em outra caixa); nomes de jogos e conteúdo de manifesto não são gravados.
- **Validação:** testes de rotação, nível, ocultação e de um disco ausente numa Steam de mentira, com o tempo e sem o conteúdo do manifesto.
- **Não conferido:** o arquivo e o botão no aplicativo real, e a pasta de logs no Linux e no macOS.

---

## 30/12/2026 — Avisos da detecção como códigos

- **Mudança:** `Deteccao::avisos` passou de texto a `Aviso` (código e dados); a ponte acrescenta o id da fonte e a tela traduz. Resolve o atalho registrado em 05/11/2026.
- **Decisão:** o texto do erro de formato (JSON ou VDF) não segue adiante, porque pode citar trecho do manifesto; só o nome do arquivo. A falha de leitura leva a mensagem do sistema, no idioma do sistema.
- **Validação:** testes das fontes pelos códigos e da tela trocando o idioma com o aviso de disco ausente.
- **Não conferido:** o aviso no aplicativo real com uma unidade ausente de verdade.

---

## 30/12/2026 — Conferência automática do binário publicado

- **Mudança:** `FELIXO_STEAM_DIR`, `scripts/release/conferir_binario.mjs` e o workflow `conferir-release.yml`, chamado ao fim da Release e disponível para disparo manual.
- **Decisão:** só Windows; no Linux e no macOS o WebView não oferece a depuração remota usada, e a conferência fica manual.
- **Validação:** o script foi rodado neste computador contra um executável compilado aqui (`tauri build --debug`, toolchain GNU): passou com os jogos de mentira e falhou quando a lista não os trouxe.
- **Não conferido:** o workflow em si, que só se prova depois de um push e de uma tag; o executável MSVC extraído do `.msi` com o script; a v0.1.0 não entende `FELIXO_STEAM_DIR`, então conferi-la com este script falha.

---

## 30/12/2026 — `@tauri-apps/api` na mesma minor do crate `tauri`

- **Problema:** o crate `tauri` estava em 2.13.1 e o pacote `@tauri-apps/api` em 2.12.4 desde a atualização de dependências de 29/12. O `tauri build` recusa essa diferença, então a próxima Release falharia; o CI não via, porque só roda o `cargo`.
- **Mudança:** `@tauri-apps/api` 2.13.0. O `tauri build` voltou a passar neste computador.
- **Não conferido:** nada no CI confere esse alinhamento; vale uma verificação no `--conferir` das versões.
