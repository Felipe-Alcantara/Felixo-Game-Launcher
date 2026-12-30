# Desenvolvimento

> **O que é:** como preparar o computador, compilar, testar e rodar o projeto.
> **Quando usar:** antes de contribuir com código. Para escolher o que fazer, veja [ESCOPO-E-ROADMAP.md](ESCOPO-E-ROADMAP.md); para entender as camadas, [ARQUITETURA.md](ARQUITETURA.md).

## O que instalar

| Ferramenta | Versão | Para quê |
| --- | --- | --- |
| Rust | estável (mínimo 1.85) | núcleo e shell Tauri |
| Node.js | 22 ou mais novo | interface web |
| Python e [uv](https://docs.astral.sh/uv/) | 3.11 ou mais novo | menu `start_app.py` e verificações de qualidade |
| Git | recente | — |

O menu `python start_app.py` confere o que está faltando (veja [Menu de entrada](#menu-de-entrada)).

**Por sistema:**

- **Windows:** o caminho recomendado é o toolchain `msvc` do Rust, que exige o *Visual Studio Build Tools* com a carga "Desenvolvimento para desktop com C++". O WebView2 já vem no Windows 11.
- **Linux:** pacotes do WebKitGTK e afins. Em Ubuntu e Debian: `libwebkit2gtk-4.1-dev libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev`.
- **macOS:** as ferramentas de linha de comando do Xcode (`xcode-select --install`).

### Windows sem o Build Tools (alternativa GNU)

Se não dá para instalar o Build Tools, o toolchain `gnu` com o `gcc` do MSYS2 (UCRT64) compila e testa o projeto:

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal
rustup component add clippy rustfmt --toolchain stable-x86_64-pc-windows-gnu
$env:PATH = "C:\msys64\ucrt64\bin;" + $env:PATH
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
$env:CARGO_TARGET_DIR = "C:\tmp\fgl-target"   # precisa ser um caminho sem acento
```

Sem acento porque as ferramentas do MSYS2 não lidam com caracteres como `ç` ou `ã` no caminho, e isso aparece em **dois** lugares, ambos medidos:

- **Pasta de build** (`CARGO_TARGET_DIR`): o `ld.exe` não encontra os objetos que o `rustc` acabou de criar e a ligação falha com "No such file or directory".
- **Pasta do código**: o `windres` não abre o `icon.ico` ("Invalid argument") ao compilar o aplicativo Tauri. O `tauri-build` canonicaliza o caminho, então uma junção (link de diretório) não resolve.

Se a sua cópia do repositório estiver num caminho com acento, compile a partir de uma cópia em caminho ASCII:

```powershell
robocopy . C:\tmp\fgl-src /MIR /XD .git node_modules .venv target /NFL /NDL /NJH /NJS /NP
cd C:\tmp\fgl-src; cargo build -p felixo-game-launcher
```

Nada disso afeta o toolchain MSVC nem o CI do GitHub.

## Menu de entrada

```bash
python start_app.py
```

| Opção | O que faz |
| --- | --- |
| Iniciar | abre o aplicativo instalado, se houver, ou sobe o modo de desenvolvimento (`npm run tauri -- dev`; Ctrl+C volta ao menu) |
| Instalar/Setup | confere Git, Node.js, npm, Rust, Cargo e o WebView2, roda `npm ci` e prepara o `.venv` |
| Configurar | idioma, pasta de dados (`FELIXO_GAME_LAUNCHER_DADOS`) e porta do servidor de desenvolvimento |
| Status | ferramentas, dependências, aplicativo aberto, porta e biblioteca; permite parar o aplicativo, com confirmação |

- **Primeira execução:** num terminal interativo sem `questionary` e `rich`, o script cria o `.venv` (com `uv sync` ou, sem o `uv`, com `venv` e `pip`) e reabre o menu. Se falhar, segue o menu numérico.
- **Sem terminal interativo:** com a entrada vinda de um pipe, o menu é numérico e usa só a biblioteca padrão; o fim da entrada encerra. Com a saída redirecionada e o teclado ligado, ele avisa e sai, em vez de esperar uma tecla que ninguém sabe que deve apertar.
- **Porta diferente de 1420:** o menu passa ao `tauri dev` um `--config` que troca a `devUrl` e a porta do Vite, sem editar arquivo do repositório. Vale só para o que é iniciado por ele.
- **Aplicativo instalado:** é procurado nos destinos padrão dos instaladores (Windows e macOS) e no `PATH` (Linux). Um AppImage não é encontrado.

## Comandos do dia a dia

```bash
npm ci                          # dependências da interface (uma vez)
npm run dev                     # só a interface, no navegador, com dados simulados
npm run tauri -- dev            # o aplicativo completo, com recarga ao vivo
cargo test --workspace          # testes do núcleo e do shell
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
npm run typecheck && npm test   # interface
uv run ruff check . && uv run pytest -q && uv run python -m scripts.qualidade.verificar_links
```

Os testes da interface (`ui/src/*.test.ts`) incluem a tela inteira num DOM de teste (`main.test.ts`, com `happy-dom` e `axe-core`) e o contraste dos tokens de cor (`contraste.test.ts`). O DOM de teste aplica as regras `@media` mas não desenha: o leiaute estreito prova o que some, não o que cabe.

O Tauri embute a interface já compilada. Se `cargo` reclamar de `../dist`, rode `npm run build` antes.

Para ver o que a fonte da Steam detecta neste computador, sem abrir o aplicativo:

```bash
cargo run -p felixo-fontes --example detectar
```

## Rodar o aplicativo sem tocar na sua biblioteca

O aplicativo guarda a biblioteca em `%APPDATA%\io.github.felipe-alcantara.game-launcher` (no Windows). Para testar sem mexer nela, aponte outra pasta com a variável `FELIXO_GAME_LAUNCHER_DADOS`:

```powershell
$env:FELIXO_GAME_LAUNCHER_DADOS = "C:\tmp\fgl-dados"   # a pasta é criada se não existir
$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS = "--remote-debugging-port=9223"   # opcional: inspecionar a tela por CDP
npm run dev   # num terminal; o app em modo debug carrega http://localhost:1420
cargo run -p felixo-game-launcher   # em outro
```

Uma biblioteca de esquema mais novo é recusada por versões antigas do aplicativo (`VersaoFutura`), então um teste que grave na biblioteca de verdade a deixa fechada para a versão publicada.

## Registros (logs)

O aplicativo grava `launcher.log` na pasta de logs do sistema (no Windows, `%LOCALAPPDATA%\io.github.felipe-alcantara.game-launcher\logs`); com `FELIXO_GAME_LAUNCHER_DADOS` definida, em `logs` dentro dela. O caminho aparece no rodapé da janela, que tem o botão **Abrir pasta de logs**, e em **Status** no menu.

- Entram: início e fim de cada atualização, o tempo por fonte e por biblioteca, os avisos da detecção e os erros dos comandos.
- Não entram: nomes de jogos e conteúdo de manifestos. A pasta do usuário é gravada como `~`; os demais caminhos ficam, porque são o que permite diagnosticar.
- Ao passar de 512 KB o arquivo gira; ficam três (`launcher.log`, `launcher.1.log`, `launcher.2.log`).
- `FELIXO_GAME_LAUNCHER_LOG` escolhe o nível: `erro`, `aviso` ou `info` (padrão).

## Conferir um instalador sem instalar

Para ver se o binário publicado numa Release funciona, sem mexer no sistema, num diretório novo e vazio:

```powershell
gh release download v0.1.0 --pattern "*x64_en-US.msi" --dir C:\tmp\conferir
msiexec /a C:\tmp\conferir\Felixo.Game.Launcher_0.1.0_x64_en-US.msi /qn TARGETDIR=C:\tmp\conferir\extraido
```

Desde a versão seguinte à v0.1.0, o CI faz isso sozinho no Windows depois de cada Release (`.github/workflows/conferir-release.yml`, que também pode ser disparado à mão com uma tag). Ele roda `node scripts/release/conferir_binario.mjs <executável>`: cria uma Steam de mentira numa pasta temporária, aponta `FELIXO_STEAM_DIR` para ela, abre o aplicativo e falha se a janela não aparecer em 60 s, se os jogos de mentira não forem listados ou se houver erro no console. No Linux e no macOS a conferência segue manual, porque o WebView deles não oferece essa depuração remota.

`FELIXO_STEAM_DIR` também serve a quem instalou a Steam num lugar que o aplicativo não acha: caminho completo da pasta que contém `steamapps`. Valor que não é uma pasta existente é ignorado.

À mão:

O `msiexec /a` só extrai os arquivos. Para inspecionar a janela, inicie o executável com `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9223` e conecte por CDP em `http://127.0.0.1:9223/json`. Em produção a página é `http://tauri.localhost/`; se aparecer `localhost:1420`, o app está carregando o servidor de desenvolvimento.

## Armadilhas já medidas

- **`APPDATA` não isola o aplicativo no Windows.** O Tauri pergunta a pasta de dados ao sistema, não à variável de ambiente. Medido: um teste "isolado" só por `APPDATA` e `LOCALAPPDATA` gravou na biblioteca real (esquema v1 passou para v3). Use `FELIXO_GAME_LAUNCHER_DADOS`, e confira que a pasta nova foi criada e que a biblioteca real não mudou.
- **O Bloco de Notas do Windows 11 não serve de programa de teste.** O `notepad.exe` é um stub que repassa para o app da Loja: copiado para outra pasta, sai na hora com código 0, mesmo rodado fora do aplicativo. Para provar que um executável rodou e em que pasta, compile um programa mínimo que grave o diretório atual num arquivo.
- **PowerShell 5.1 e pipes.** Ele antepõe um BOM (`\ufeff`) à primeira linha enviada por pipe a um programa nativo. O menu `start_app.py` já descarta esse caractere.
- **PowerShell 5.1 e arquivos.** `Set-Content -Encoding utf8` grava UTF-8 *com* BOM e quebras CRLF. O repositório usa UTF-8 sem BOM e LF (`.editorconfig` e `.gitattributes`); grave com `[IO.File]::WriteAllText` e `UTF8Encoding($false)`.
- **Testes do shell Tauri.** O executável de teste de um crate Tauri não abre no Windows (`0xC0000139`, falta o manifesto do Common Controls v6). Foi medido com o toolchain GNU; é um problema conhecido do Tauri também com o MSVC, mas não foi reproduzido aqui. Por isso o shell não tem testes de unidade e o contrato com a interface vive em `crates/ipc`.
- **Disco ausente é lento.** Uma unidade ausente leva vários segundos para falhar em cada acesso; veja [FONTES-DE-JOGOS.md](FONTES-DE-JOGOS.md).
- **Mover e apagar arquivos.** Os testes dessas ações usam só pastas temporárias, nunca jogos reais. Veja as travas em [ARQUITETURA.md](ARQUITETURA.md).

## Dependências: auditoria e atualização

O CI falha com vulnerabilidade conhecida nas três linguagens: `npm audit --audit-level=high` (job `interface`), `pip-audit` sobre o `uv.lock` e `cargo audit` sobre o `Cargo.lock` (job `auditoria`). No Python e no Rust qualquer severidade reprova; no Rust, avisos informativos (crate sem manutenção) só aparecem no log. Para repetir aqui:

```bash
npm audit --audit-level=high
uv export --locked --all-groups --no-emit-project --format requirements-txt -o requisitos.txt
uvx pip-audit@2.10.1 -r requisitos.txt --require-hashes --disable-pip   # apague o requisitos.txt depois
cargo install cargo-audit --version 0.23.0 --locked && cargo audit
```

**Como ler um achado.** Siga a árvore (`cargo tree -i <crate>`, `npm ls <pacote>`) e anote se o código do aplicativo chega ao trecho vulnerável (explorável) ou não (teórico), e se é só dependência de desenvolvimento.

**Como atualizar.** O Dependabot abre os PRs uma vez por mês:

- **Patches:** em lote, com o gate verde.
- **Minors:** por grupo coeso, lendo o changelog. Em versões `0.x`, trate a minor como major.
- **Majors:** uma de cada vez.
- **Tauri:** os crates e os pacotes `@tauri-apps/*` sobem juntos, na mesma versão minor, mesmo que cheguem em PRs separados.

Cada lote só entra depois do gate completo **e** de abrir o aplicativo em cada sistema entregue (o SQLite embutido do `rusqlite` é compilado por sistema), conferindo o tamanho do pacote e o tempo de abertura. Antes de uma Release, o CI do commit que vai receber a tag precisa estar verde.

**Adiamento.** Registre no `IA.md`: o que ficou para trás, o motivo, o risco aceito e quando rever. Ignorar um aviso no `cargo audit` ou no `pip-audit` exige o mesmo registro, com o identificador.

## Release: somas e notas

A tag `v*` publica os instaladores; depois que os três sistemas terminam, o job `somas e notas` anexa o `SHA256SUMS.txt` e escreve o texto da Release com os commits desde a tag anterior e os títulos novos do `IA.md`. Para ver as notas antes de criar a tag, troque-a por `HEAD`: `uv run python -m scripts.versao.notas_versao HEAD`.

Para conferir um download, compare o arquivo com o `SHA256SUMS.txt` da mesma Release: `sha256sum --ignore-missing -c SHA256SUMS.txt` (Linux), `shasum -a 256 <arquivo>` (macOS) ou `Get-FileHash <arquivo>` (Windows). A soma mostra que o arquivo é o que o CI publicou; não substitui a assinatura de código.

## Subir a versão

A versão vive em `package.json`, `package-lock.json`, `src-tauri/tauri.conf.json`, `src-tauri/Cargo.toml` e `Cargo.lock`. Não edite à mão:

```bash
uv run python -m scripts.versao.subir_versao 0.2.0     # grava em todos (precisa do npm e do cargo)
uv run python -m scripts.versao.subir_versao --conferir   # o CI roda isto
```

Se algo falhar no meio, os arquivos voltam ao que eram. O `cargo update` roda com `--offline`; se faltar o índice, rode `cargo fetch` antes.

Para publicar: suba a versão, registre no `IA.md`, faça o commit, espere o CI verde e só então envie a tag `v<versão>`. A Release para antes de compilar se a tag não bater com os arquivos.
