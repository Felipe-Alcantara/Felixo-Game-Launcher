# 🎮 Felixo Game Launcher

<div align="center">

[![CI](https://github.com/Felipe-Alcantara/Felixo-Game-Launcher/actions/workflows/ci.yml/badge.svg)](https://github.com/Felipe-Alcantara/Felixo-Game-Launcher/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-1.85%2B-orange?style=for-the-badge&logo=rust&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8D8?style=for-the-badge&logo=tauri&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-7-3178C6?style=for-the-badge&logo=typescript&logoColor=white)
![Licença](https://img.shields.io/badge/Licen%C3%A7a-MIT-green?style=for-the-badge)

**Os jogos instalados no seu computador, de várias lojas e pastas, num só lugar.**

[Read in English](README.en.md) · [Como usar](#-como-usar) · [Limites](#-limites-conhecidos) · [Roadmap](docs/ESCOPO-E-ROADMAP.md) · [Contribuir](#-contribuições)

</div>

---

## 📋 Índice

- [Sobre o projeto](#-sobre-o-projeto)
- [Estrutura do projeto](#-estrutura-do-projeto)
- [Funcionalidades](#-funcionalidades)
- [Documentação](#-documentação)
- [Como usar](#-como-usar)
- [Limites conhecidos](#-limites-conhecidos)
- [Licença](#-licença)
- [Autor](#-autor)
- [Contribuições](#-contribuições)

---

## 📋 Sobre o projeto

Os jogos costumam ficar espalhados: uma biblioteca em cada loja, outros instalados à mão, alguns em discos diferentes. O Felixo Game Launcher procura o que já está instalado, mostra numa biblioteca única e tenta abrir o jogo com um clique. Tudo roda no seu computador, sem login em loja e sem enviar dados para a internet.

Ele **não instala nem atualiza** jogos: isso continua sendo da loja.

**Estado:** em desenvolvimento. Há um pré-lançamento (v0.1.0) só com a Steam; o código da branch `main` já tem Epic, GOG, jogos avulsos e abertura híbrida, ainda com os [limites](#-limites-conhecidos) abaixo.

## 📁 Estrutura do projeto

```
Felixo-Game-Launcher/
├── 📁 crates/            # Núcleo em Rust
│   ├── 📁 fontes/        # Uma fonte por loja (Steam, Epic, GOG, avulsos)
│   ├── 📁 biblioteca/    # Biblioteca local em SQLite
│   └── 📁 ipc/           # Contrato com a interface
├── 📁 src-tauri/         # Aplicativo Tauri (borda entre interface e núcleo)
├── 📁 ui/                # Interface web em TypeScript, pt-BR e en
├── 📁 docs/              # Decisões, arquitetura, fontes e roadmap
├── 📁 scripts/           # Ícones e verificação de links
├── 📁 tests/             # Testes dos scripts em Python
├── IA.md                 # Memória técnica do projeto
├── start_app.py          # Menu de entrada
└── README.md             # Este arquivo
```

## 🚀 Funcionalidades

O que existe hoje no código:

| Funcionalidade | Situação |
| --- | --- |
| Steam: lista os jogos instalados e abre pela Steam | Detecção conferida numa instalação real no Windows; a abertura ainda não foi testada de ponta a ponta |
| Epic Games: lê os manifestos e abre pelo launcher da Epic | **Não conferida** contra uma instalação real |
| GOG: lê o registro do Windows e abre pelo executável | Só Windows; **não conferida** contra uma instalação real |
| Jogos avulsos: cada jogo dentro das pastas que você indicar | Conferido no Windows |
| Abertura híbrida: pelo launcher e, se ele faltar ou falhar, pelo executável | Conferida no Windows com um jogo sem launcher |
| Biblioteca local com busca, ordenação (inclusive por tamanho) e atualização ao abrir | Implementada |
| Interface em português e inglês | Implementada |

## 📖 Documentação

- [Escopo e roadmap](docs/ESCOPO-E-ROADMAP.md)
- [Decisões da v1](docs/DECISOES.md)
- [Fontes de jogos](docs/FONTES-DE-JOGOS.md)
- [Arquitetura](docs/ARQUITETURA.md)
- [Criando uma fonte](docs/CRIANDO-UMA-FONTE.md): como adicionar uma loja ou launcher
- [Desenvolvimento: compilar, testar e depurar](docs/DESENVOLVIMENTO.md)
- [IA.md](IA.md): estado atual e linha do tempo de decisões

## 🎯 Como usar

### Opção 1: baixar o pré-lançamento

A [Release v0.1.0](https://github.com/Felipe-Alcantara/Felixo-Game-Launcher/releases/tag/v0.1.0) é um **pré-lançamento sem assinatura de código** e **só traz a Steam**.

| Sistema | Arquivo | Situação |
| --- | --- | --- |
| Windows | `Felixo.Game.Launcher_0.1.0_x64-setup.exe` ou `..._x64_en-US.msi` | O executável do `.msi` foi aberto e listou os jogos da Steam. |
| Linux | `.AppImage`, `.deb` ou `.rpm` | O pacote é gerado pelo CI, mas ninguém o abriu ainda. |
| macOS (Apple Silicon) | `.dmg` | O pacote é gerado pelo CI, mas ninguém o abriu ainda. Não há build para Mac com Intel. |

Como não há assinatura, o Windows pode mostrar o aviso do SmartScreen e o macOS pode pedir para abrir pelo menu de contexto (botão direito, Abrir). A assinatura está em avaliação.

**Conferir o download:** a partir da próxima versão, cada Release traz um `SHA256SUMS.txt`. Baixe-o para a mesma pasta do instalador e compare:

```bash
sha256sum --ignore-missing -c SHA256SUMS.txt   # Linux
shasum -a 256 <arquivo>                        # macOS
```

```powershell
Get-FileHash <arquivo>                         # Windows
```

No macOS e no Windows, compare o resultado com a linha do arquivo no `SHA256SUMS.txt`.

### Opção 2: rodar pelo código (tem as novidades da `main`)

Requisitos: Git, Node.js 22 ou mais novo, Rust e as ferramentas de compilação do seu sistema, descritas em [Desenvolvimento](docs/DESENVOLVIMENTO.md).

```bash
git clone https://github.com/Felipe-Alcantara/Felixo-Game-Launcher.git
cd Felixo-Game-Launcher
npm ci
npm run tauri -- dev
```

Com Python 3.11 ou mais novo, `python start_app.py` abre um menu por setas: **Iniciar** (o aplicativo instalado ou o modo de desenvolvimento), **Instalar/Setup** (confere as ferramentas e instala as dependências), **Configurar** e **Status**. Na primeira execução ele cria um `.venv` com o que precisa. Detalhes em [Desenvolvimento](docs/DESENVOLVIMENTO.md#menu-de-entrada).

## 🚧 Limites conhecidos

- O botão Jogar ainda não foi testado de ponta a ponta com a Steam, a Epic nem a GOG.
- Epic e GOG foram escritas a partir de documentação e testadas só com dados fabricados.
- Nos jogos avulsos, launchers e ferramentas dentro da pasta podem aparecer como jogos, que dá para tirar com o botão **Ignorar** (e desfazer no painel de pastas).
- Riot, Ubisoft, Battle.net, Rockstar, EA, Microsoft Store, Minecraft, Roblox, osu! e emuladores ainda não têm fonte própria.
- Mover, apagar, duplicados, favoritos, histórico de uso e varredura em segundo plano ainda não existem.
- A `main` grava a biblioteca num formato mais novo: depois de usá-la, a v0.1.0 se recusa a abrir essa biblioteca.

## 📝 Licença

[MIT](LICENSE).

## 👤 Autor

**Felipe Alcantara** · [@Felipe-Alcantara](https://github.com/Felipe-Alcantara)

## 🤝 Contribuições

O projeto é aberto a quem quiser entrar. Algumas ideias: criar a fonte de uma loja nova, conferir a Epic ou a GOG no seu computador e contar o que viu, abrir os pacotes de Linux ou macOS. Comece pelo [guia de contribuição](CONTRIBUTING.md) e pelas [ideias do roadmap](docs/ESCOPO-E-ROADMAP.md).

---

⭐ Curtiu? Deixe uma estrela no repositório.
