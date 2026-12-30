#!/usr/bin/env python3
"""Menu de entrada do Felixo Game Launcher.

Porta de entrada única do projeto: ``python start_app.py``. Roda em Windows, Linux e macOS.

No terminal interativo o menu é por setas (``questionary`` e ``rich``, que o próprio script instala
em ``.venv`` na primeira execução). Sem isso, cai num menu numérico só com a biblioteca padrão.
"""

from __future__ import annotations

import importlib.util
import json
import os
import platform
import shutil
import signal
import socket
import subprocess
import sys
import tomllib
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

RAIZ = Path(__file__).resolve().parent
NOME_APP = "felixo-game-launcher"
IDIOMA_PADRAO = "pt-BR"
IDIOMAS = {"pt-BR": "Português (Brasil)", "en": "English"}
URL_PRE_REQUISITOS = "https://tauri.app/start/prerequisites/"
# Ferramentas para construir o aplicativo (Tauri): executável -> nome legível.
FERRAMENTAS = {"git": "Git", "node": "Node.js", "npm": "npm", "rustc": "Rust", "cargo": "Cargo"}
# Mesmos valores de src-tauri (tauri.conf.json, Cargo.toml e lib.rs) e do vite.config.ts.
NOME_EXE = "felixo-game-launcher"
NOME_PRODUTO = "Felixo Game Launcher"
ID_APP = "io.github.felipe-alcantara.game-launcher"
VARIAVEL_DADOS = "FELIXO_GAME_LAUNCHER_DADOS"
PORTA_PADRAO = 1420
VARIAVEL_REINICIADO = "FELIXO_START_APP_REINICIADO"
# Chave do WebView2 Runtime no registro, documentada pela Microsoft.
WEBVIEW2 = r"Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"

TEXTOS = {
    "pt-BR": {
        "subtitulo": "Todos os seus jogos, de qualquer loja, num só lugar.",
        "op_1": "Iniciar         — abre o launcher instalado ou o modo de desenvolvimento",
        "op_2": "Instalar/Setup  — instala as dependências e diz o que falta",
        "op_3": "Configurar      — idioma, pasta de dados e porta",
        "op_4": "Status          — o que está instalado e rodando; parar o aplicativo",
        "op_0": "Sair",
        "voltar": "Voltar",
        "escolha": "Escolha uma opção",
        "invalida": "Opção inválida: {valor!r}. Digite um dos valores do menu.",
        "interrompido": "Interrompido. De volta ao menu.",
        "erro": "Não deu certo: {erro}",
        "rodando": "Rodando: {comando}",
        "falhou": "O comando terminou com código {codigo}: {comando}",
        "iniciar_qual": "O que iniciar?",
        "ini_instalado": "Aplicativo instalado",
        "ini_dev": "Modo de desenvolvimento (compila o código deste repositório)",
        "aberto": "Aplicativo aberto.",
        "dev_sem_npm": "Não achei o npm. Instale o Node.js 22 ou mais novo: {url}",
        "dev_pendente": "Falta: {lista}. A opção Instalar/Setup do menu resolve ou explica.",
        "porta_ocupada": "A porta {porta} já está em uso; o servidor de desenvolvimento não sobe.",
        "tentar": "Tentar mesmo assim",
        "dev_aviso": "A primeira compilação demora. Ctrl+C encerra e volta ao menu.",
        "tudo_ok": "Todas as ferramentas para construir o aplicativo estão instaladas.",
        "faltam": "Faltam ferramentas: {lista}.\nGuia de instalação: {url}",
        "webview2_falta": "Falta o WebView2 Runtime. Baixe em {url}",
        "pronto": "Tudo pronto: use Iniciar.",
        "pendencias": "Setup incompleto: resolva o que está acima e rode Instalar de novo.",
        "cfg_qual": "O que configurar?",
        "cfg_idioma": "Idioma",
        "cfg_dados": "Pasta de dados (onde fica a biblioteca)",
        "cfg_porta": "Porta do servidor de desenvolvimento",
        "idioma_prompt": "Idioma",
        "idioma_salvo": "Idioma salvo: {nome}.",
        "idioma_invalido": "Idioma não reconhecido: {valor!r}. Nada foi alterado.",
        "dados_prompt": "Caminho completo da pasta (vazio volta ao padrão): ",
        "dados_invalida": "Use o caminho completo de uma pasta. Nada foi alterado.",
        "porta_prompt": "Porta, de 1024 a 65535 (vazio volta a {padrao}): ",
        "porta_invalida": "Porta inválida: {valor!r}. Nada foi alterado.",
        "salvo": "Configuração salva.",
        "erro_salvar": "Não consegui salvar a configuração em {pasta}: {erro}",
        "st_sistema": "Sistema",
        "st_python": "Python",
        "st_ferramentas": "Ferramentas",
        "st_deps": "Dependências da interface",
        "st_instalado": "Aplicativo instalado",
        "st_aberto": "Aplicativo aberto",
        "st_porta": "Porta {porta}",
        "st_banco": "Biblioteca",
        "st_logs": "Registros (logs)",
        "st_config": "Configuração",
        "st_idioma": "Idioma",
        "em_uso": "em uso",
        "livre": "livre",
        "existe": "existe",
        "nao_existe": "ainda não existe",
        "sim": "sim",
        "nao": "não",
        "parar_qual": "O aplicativo está aberto (PID {pids}).",
        "parar": "Parar o aplicativo",
        "parado": "Pedido de encerramento enviado.",
        "bootstrap": "Primeira execução: preparando o ambiente do menu em .venv…",
        "bootstrap_falhou": "Não consegui preparar o ambiente; segue o menu numérico.",
        "sem_terminal": "Sem terminal interativo: rode `python start_app.py` num terminal.",
        "ok": "ok",
        "falta": "falta",
    },
    "en": {
        "subtitulo": "All your games, from any store, in one place.",
        "op_1": "Start           — opens the installed launcher or development mode",
        "op_2": "Install/Setup   — installs dependencies and tells what is missing",
        "op_3": "Settings        — language, data folder and port",
        "op_4": "Status          — what is installed and running; stop the app",
        "op_0": "Quit",
        "voltar": "Back",
        "escolha": "Choose an option",
        "invalida": "Invalid option: {valor!r}. Type one of the menu values.",
        "interrompido": "Interrupted. Back to the menu.",
        "erro": "That did not work: {erro}",
        "rodando": "Running: {comando}",
        "falhou": "The command exited with code {codigo}: {comando}",
        "iniciar_qual": "What should start?",
        "ini_instalado": "Installed application",
        "ini_dev": "Development mode (builds the code in this repository)",
        "aberto": "Application opened.",
        "dev_sem_npm": "npm not found. Install Node.js 22 or newer: {url}",
        "dev_pendente": "Missing: {lista}. The Install/Setup menu option fixes or explains it.",
        "porta_ocupada": "Port {porta} is already in use; the development server will not start.",
        "tentar": "Try anyway",
        "dev_aviso": "The first build takes a while. Ctrl+C stops it and returns to the menu.",
        "tudo_ok": "All the tools needed to build the app are installed.",
        "faltam": "Missing tools: {lista}.\nInstallation guide: {url}",
        "webview2_falta": "The WebView2 Runtime is missing. Download it from {url}",
        "pronto": "All set: use Start.",
        "pendencias": "Setup incomplete: fix what is listed above and run Install again.",
        "cfg_qual": "What should change?",
        "cfg_idioma": "Language",
        "cfg_dados": "Data folder (where the library lives)",
        "cfg_porta": "Development server port",
        "idioma_prompt": "Language",
        "idioma_salvo": "Language saved: {nome}.",
        "idioma_invalido": "Unknown language: {valor!r}. Nothing changed.",
        "dados_prompt": "Full folder path (empty restores the default): ",
        "dados_invalida": "Use the full path of a folder. Nothing changed.",
        "porta_prompt": "Port, 1024 to 65535 (empty restores {padrao}): ",
        "porta_invalida": "Invalid port: {valor!r}. Nothing changed.",
        "salvo": "Settings saved.",
        "erro_salvar": "Could not save the settings in {pasta}: {erro}",
        "st_sistema": "System",
        "st_python": "Python",
        "st_ferramentas": "Tools",
        "st_deps": "Interface dependencies",
        "st_instalado": "Installed application",
        "st_aberto": "Application running",
        "st_porta": "Port {porta}",
        "st_banco": "Library",
        "st_logs": "Logs",
        "st_config": "Settings",
        "st_idioma": "Language",
        "em_uso": "in use",
        "livre": "free",
        "existe": "exists",
        "nao_existe": "not created yet",
        "sim": "yes",
        "nao": "no",
        "parar_qual": "The application is running (PID {pids}).",
        "parar": "Stop the application",
        "parado": "Asked the application to close.",
        "bootstrap": "First run: preparing the menu environment in .venv…",
        "bootstrap_falhou": "Could not prepare the environment; using the numbered menu.",
        "sem_terminal": "No interactive terminal: run `python start_app.py` in a terminal.",
        "ok": "ok",
        "falta": "missing",
    },
}


def pasta_config() -> Path:
    """Pasta de configuração do usuário, no padrão de cada sistema."""
    if sys.platform == "win32":
        base = Path(os.environ.get("APPDATA") or Path.home() / "AppData" / "Roaming")
    elif sys.platform == "darwin":
        base = Path.home() / "Library" / "Application Support"
    else:
        base = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config")
    return base / NOME_APP


def carregar_config(pasta: Path) -> dict:
    """Lê a configuração; arquivo ausente, corrompido ou com idioma desconhecido vira o padrão."""
    try:
        dados = json.loads((pasta / "config.json").read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {"idioma": IDIOMA_PADRAO}
    if not isinstance(dados, dict):
        return {"idioma": IDIOMA_PADRAO}
    idioma = dados.get("idioma")
    config: dict = {"idioma": idioma if idioma in IDIOMAS else IDIOMA_PADRAO}
    if porta_valida(dados.get("porta")):
        config["porta"] = dados["porta"]
    pasta_dados = dados.get("pasta_dados")
    if isinstance(pasta_dados, str) and Path(pasta_dados).is_absolute():
        config["pasta_dados"] = pasta_dados
    return config


def porta_valida(porta: object) -> bool:
    return type(porta) is int and 1024 <= porta <= 65535


def salvar_config(pasta: Path, config: dict) -> None:
    """Grava a configuração por arquivo temporário, para nunca deixar um JSON pela metade."""
    pasta.mkdir(parents=True, exist_ok=True)
    temporario = pasta / "config.json.tmp"
    temporario.write_text(json.dumps(config, ensure_ascii=False, indent=2), encoding="utf-8")
    os.replace(temporario, pasta / "config.json")


def ferramentas_ausentes() -> list[str]:
    """Nomes das ferramentas de build que não estão no PATH."""
    return [nome for exe, nome in FERRAMENTAS.items() if shutil.which(exe) is None]


def python_do_venv() -> Path:
    pasta, nome = ("Scripts", "python.exe") if os.name == "nt" else ("bin", "python")
    return RAIZ / ".venv" / pasta / nome


def porta_em_uso(porta: int) -> bool:
    # "localhost" cobre 127.0.0.1 e ::1; o Vite pode escutar em só um dos dois.
    try:
        with socket.create_connection(("localhost", porta), timeout=0.5):
            return True
    except OSError:
        return False


def pids_da_saida(saida: str, plataforma: str) -> list[int]:
    """Lê a lista de processos (``tasklist`` em CSV no Windows, ``ps -o pid=,comm=`` nos demais)."""
    pids = []
    for linha in saida.splitlines():
        if plataforma == "win32":
            campos = linha.split('","')
            if len(campos) > 1 and campos[0].strip('"').lower() == f"{NOME_EXE}.exe":
                pids.append(int(campos[1]))
            continue
        campos = linha.split(None, 1)
        # O Linux corta o nome do processo em 15 caracteres; o macOS devolve o caminho.
        if len(campos) == 2 and Path(campos[1].strip()).name in (NOME_EXE, NOME_EXE[:15]):
            pids.append(int(campos[0]))
    return pids


def pids_do_app() -> list[int]:
    if sys.platform == "win32":
        comando = ["tasklist", "/FI", f"IMAGENAME eq {NOME_EXE}.exe", "/FO", "CSV", "/NH"]
    else:
        comando = ["ps", "-A", "-o", "pid=,comm="]
    resultado = subprocess.run(
        comando, capture_output=True, text=True, errors="replace", stdin=subprocess.DEVNULL
    )
    return pids_da_saida(resultado.stdout, sys.platform)


def encerrar(pid: int) -> None:
    if sys.platform == "win32":
        # Sem /F: a janela recebe o pedido de fechar e o aplicativo encerra por conta própria.
        subprocess.call(["taskkill", "/PID", str(pid)], stdin=subprocess.DEVNULL)
    else:
        os.kill(pid, signal.SIGTERM)


def app_instalado() -> list[str] | None:
    """Comando que abre o aplicativo instalado por um pacote do projeto, se houver.

    shortcut: só os destinos padrão dos instaladores; AppImage e pasta escolhida à mão não são
    achados e caem no modo de desenvolvimento.
    """
    if sys.platform == "win32":
        for variavel in ("LOCALAPPDATA", "ProgramFiles"):
            base = os.environ.get(variavel)
            if base and (exe := Path(base) / NOME_PRODUTO / f"{NOME_EXE}.exe").is_file():
                return [str(exe)]
        return None
    if sys.platform == "darwin":
        for base in (Path("/Applications"), Path.home() / "Applications"):
            if (app := base / f"{NOME_PRODUTO}.app").is_dir():
                return ["open", str(app)]
        return None
    exe = shutil.which(NOME_EXE)
    return [exe] if exe else None


def webview2_instalado() -> bool:
    if sys.platform != "win32":
        return True
    import winreg

    for raiz, chave in (
        (winreg.HKEY_LOCAL_MACHINE, rf"SOFTWARE\WOW6432Node\{WEBVIEW2}"),
        (winreg.HKEY_LOCAL_MACHINE, rf"SOFTWARE\{WEBVIEW2}"),
        (winreg.HKEY_CURRENT_USER, rf"Software\{WEBVIEW2}"),
    ):
        try:
            with winreg.OpenKey(raiz, chave) as aberta:
                if winreg.QueryValueEx(aberta, "pv")[0] not in ("", "0.0.0.0"):
                    return True
        except OSError:
            continue
    return False


def interface_instalada() -> bool:
    return (RAIZ / "node_modules" / "@tauri-apps" / "cli").is_dir()


def pasta_de_dados(config: dict) -> Path:
    """A mesma pasta que o aplicativo usaria (ver ``pasta_de_dados`` em src-tauri/src/lib.rs)."""
    escolhida = config.get("pasta_dados") or os.environ.get(VARIAVEL_DADOS)
    if escolhida:
        return Path(escolhida)
    if sys.platform == "win32":
        base = Path(os.environ.get("APPDATA") or Path.home() / "AppData" / "Roaming")
    elif sys.platform == "darwin":
        base = Path.home() / "Library" / "Application Support"
    else:
        base = Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local" / "share")
    return base / ID_APP


def pasta_de_logs(config: dict) -> Path:
    """A mesma de ``pasta_dos_registros`` em src-tauri/src/lib.rs (``app_log_dir`` do Tauri)."""
    if config.get("pasta_dados") or os.environ.get(VARIAVEL_DADOS):
        return pasta_de_dados(config) / "logs"
    if sys.platform == "win32":
        base = Path(os.environ.get("LOCALAPPDATA") or Path.home() / "AppData" / "Local")
        return base / ID_APP / "logs"
    if sys.platform == "darwin":
        return Path.home() / "Library" / "Logs" / ID_APP
    return pasta_de_dados(config) / "logs"


def ambiente_do_app(config: dict) -> dict[str, str]:
    ambiente = dict(os.environ)
    if config.get("pasta_dados"):
        ambiente[VARIAVEL_DADOS] = config["pasta_dados"]
    return ambiente


def pintar(texto: str, codigo: str, ativo: bool) -> str:
    return f"\033[{codigo}m{texto}\033[0m" if ativo else texto


@dataclass
class Contexto:
    """O que as ações do menu precisam; a entrada e a saída são injetáveis para teste."""

    entrada: Callable[[str], str]
    saida: Callable[[str], None]
    pasta: Path
    config: dict = field(default_factory=lambda: {"idioma": IDIOMA_PADRAO})
    cor: bool = False
    setas: Any = None  # o módulo ``questionary``, quando o terminal permite

    def t(self, chave: str, **valores: object) -> str:
        return TEXTOS[self.config["idioma"]][chave].format(**valores)

    def perguntar(self, texto: str) -> str:
        # O PowerShell 5.1 antepõe um BOM à primeira linha enviada por pipe a um programa nativo.
        return self.entrada(texto).lstrip("\ufeff").strip()

    def escolher(self, pergunta: str, opcoes: dict[str, str]) -> str:
        """Menu por setas ou numerado. Devolve o valor escolhido; cancelar devolve "0"."""
        if self.setas is not None:
            try:
                itens = [self.setas.Choice(title=r, value=v) for v, r in opcoes.items()]
                resposta = self.setas.select(pergunta, choices=itens).ask()
                return "0" if resposta is None else resposta
            except Exception:  # noqa: BLE001 - console que o prompt_toolkit não sabe desenhar
                self.setas = None
        self.saida(pergunta)
        for valor, rotulo in opcoes.items():
            self.saida(f"  {pintar(valor, '1;33', self.cor)}) {rotulo}")
        return self.perguntar("> ")

    def submenu(self, pergunta: str, opcoes: dict[str, str]) -> str | None:
        """Submenu com "Voltar"; valor fora da lista é avisado e devolve ``None``."""
        valor = self.escolher(pergunta, {**opcoes, "0": self.t("voltar")})
        if valor in opcoes:
            return valor
        if valor != "0":
            self.saida(self.t("invalida", valor=valor))
        return None

    def executar(self, comando: list[str], **opcoes: Any) -> bool:
        """Roda um comando em primeiro plano, mostrando o que é e se deu certo."""
        texto = " ".join(comando)
        self.saida(self.t("rodando", comando=texto))
        # O caminho completo é o que faz o Windows achar o npm.cmd.
        programa = shutil.which(comando[0]) or comando[0]
        codigo = subprocess.call([programa, *comando[1:]], **{"cwd": RAIZ, **opcoes})
        if codigo:
            self.saida(self.t("falhou", codigo=codigo, comando=texto))
        return codigo == 0


def preparar_python(ctx: Contexto) -> bool:
    """Cria o ``.venv`` com as dependências: pelo ``uv`` ou, sem ele, por ``venv`` e ``pip``."""
    quieto = {"stdin": subprocess.DEVNULL}
    if shutil.which("uv"):
        return ctx.executar(["uv", "sync", "--frozen"], **quieto)
    python = str(python_do_venv())
    if not python_do_venv().exists() and not ctx.executar(
        [sys.executable, "-m", "venv", str(RAIZ / ".venv")], **quieto
    ):
        return False
    projeto = tomllib.loads((RAIZ / "pyproject.toml").read_text(encoding="utf-8"))["project"]
    # Um .venv criado pelo uv não traz o pip.
    return ctx.executar([python, "-m", "ensurepip", "--upgrade"], **quieto) and ctx.executar(
        [python, "-m", "pip", "install", *projeto["dependencies"]], **quieto
    )


def iniciar(ctx: Contexto) -> None:
    instalado = app_instalado()
    modo = "dev"
    if instalado:
        opcoes = {"1": ctx.t("ini_instalado"), "2": ctx.t("ini_dev")}
        escolha = ctx.submenu(ctx.t("iniciar_qual"), opcoes)
        if escolha is None:
            return
        modo = "instalado" if escolha == "1" else "dev"
    if modo == "instalado":
        solto: dict[str, Any] = (
            {"creationflags": subprocess.DETACHED_PROCESS | subprocess.CREATE_NEW_PROCESS_GROUP}
            if os.name == "nt"
            else {"start_new_session": True}
        )
        nulo = subprocess.DEVNULL
        subprocess.Popen(
            instalado,
            env=ambiente_do_app(ctx.config),
            stdin=nulo,
            stdout=nulo,
            stderr=nulo,
            **solto,
        )
        ctx.saida(ctx.t("aberto"))
        return
    iniciar_dev(ctx)


def iniciar_dev(ctx: Contexto) -> None:
    if not shutil.which("npm"):
        ctx.saida(ctx.t("dev_sem_npm", url=URL_PRE_REQUISITOS))
        return
    porta = ctx.config.get("porta", PORTA_PADRAO)
    avisos = []
    pendente = ["Cargo"] if not shutil.which("cargo") else []
    if not interface_instalada():
        pendente.append("node_modules")
    if pendente:
        avisos.append(ctx.t("dev_pendente", lista=", ".join(pendente)))
    if porta_em_uso(porta):
        avisos.append(ctx.t("porta_ocupada", porta=porta))
    if avisos and not ctx.submenu("\n".join(avisos), {"1": ctx.t("tentar")}):
        return
    comando = ["npm", "run", "tauri", "--", "dev"]
    if porta != PORTA_PADRAO:
        # A porta está fixa no tauri.conf.json e no vite.config.ts; aqui só se sobrepõe.
        arquivo = ctx.pasta / "tauri-dev.json"
        ctx.pasta.mkdir(parents=True, exist_ok=True)
        build = {
            "devUrl": f"http://localhost:{porta}",
            "beforeDevCommand": f"npm run dev -- --port {porta}",
        }
        arquivo.write_text(json.dumps({"build": build}), encoding="utf-8")
        comando += ["--config", str(arquivo)]
    ctx.saida(ctx.t("dev_aviso"))
    # Sem redirecionar a entrada: o Vite encerra quando ela fecha.
    ctx.executar(comando, env=ambiente_do_app(ctx.config))


def instalar(ctx: Contexto) -> None:
    ausentes = ferramentas_ausentes()
    if ausentes:
        ctx.saida(ctx.t("faltam", lista=", ".join(ausentes), url=URL_PRE_REQUISITOS))
    else:
        ctx.saida(ctx.t("tudo_ok"))
    certo = not ausentes
    if not webview2_instalado():
        ctx.saida(ctx.t("webview2_falta", url=URL_PRE_REQUISITOS))
        certo = False
    if ctx.config.get("pasta_dados"):
        Path(ctx.config["pasta_dados"]).mkdir(parents=True, exist_ok=True)
    if shutil.which("npm"):
        certo = ctx.executar(["npm", "ci"], stdin=subprocess.DEVNULL) and certo
    certo = preparar_python(ctx) and certo
    ctx.saida(ctx.t("pronto" if certo else "pendencias"))


def salvar(ctx: Contexto, chave: str, valor: object) -> bool:
    """Grava uma preferência (``None`` volta ao padrão). Diz se conseguiu."""
    if valor is None:
        ctx.config.pop(chave, None)
    else:
        ctx.config[chave] = valor
    try:
        salvar_config(ctx.pasta, ctx.config)
    except OSError as erro:
        ctx.saida(ctx.t("erro_salvar", pasta=ctx.pasta, erro=erro))
        return False
    return True


def configurar(ctx: Contexto) -> None:
    opcoes = {"1": ctx.t("cfg_idioma"), "2": ctx.t("cfg_dados"), "3": ctx.t("cfg_porta")}
    escolha = ctx.submenu(ctx.t("cfg_qual"), opcoes)
    if escolha == "1":
        valor = ctx.escolher(ctx.t("idioma_prompt"), IDIOMAS)
        if valor not in IDIOMAS:
            ctx.saida(ctx.t("idioma_invalido", valor=valor))
        elif salvar(ctx, "idioma", valor):
            ctx.saida(ctx.t("idioma_salvo", nome=IDIOMAS[valor]))
    elif escolha == "2":
        texto = ctx.perguntar(ctx.t("dados_prompt")).strip('"')
        caminho = Path(texto).expanduser()
        if texto and (not caminho.is_absolute() or caminho.is_file()):
            ctx.saida(ctx.t("dados_invalida"))
        elif salvar(ctx, "pasta_dados", str(caminho) if texto else None):
            ctx.saida(ctx.t("salvo"))
    elif escolha == "3":
        texto = ctx.perguntar(ctx.t("porta_prompt", padrao=PORTA_PADRAO))
        porta = int(texto) if texto.isdecimal() else None
        if texto and not porta_valida(porta):
            ctx.saida(ctx.t("porta_invalida", valor=texto))
        elif salvar(ctx, "porta", porta):
            ctx.saida(ctx.t("salvo"))


def status(ctx: Contexto) -> None:
    ausentes = set(ferramentas_ausentes())
    ctx.saida(f"{ctx.t('st_sistema')}: {platform.platform()}")
    ctx.saida(f"{ctx.t('st_python')}: {platform.python_version()}")
    ctx.saida(f"{ctx.t('st_ferramentas')}:")
    for nome in FERRAMENTAS.values():
        ctx.saida(f"  {nome}: {ctx.t('falta') if nome in ausentes else ctx.t('ok')}")
    porta = ctx.config.get("porta", PORTA_PADRAO)
    banco = pasta_de_dados(ctx.config) / "biblioteca.db"
    pids = pids_do_app()
    linhas = (
        (ctx.t("st_deps"), ctx.t("ok" if interface_instalada() else "falta")),
        (ctx.t("st_instalado"), ctx.t("sim" if app_instalado() else "nao")),
        (ctx.t("st_aberto"), ctx.t("sim" if pids else "nao")),
        (ctx.t("st_porta", porta=porta), ctx.t("em_uso" if porta_em_uso(porta) else "livre")),
        (ctx.t("st_banco"), f"{banco} ({ctx.t('existe' if banco.is_file() else 'nao_existe')})"),
        (ctx.t("st_logs"), pasta_de_logs(ctx.config)),
        (ctx.t("st_config"), ctx.pasta),
        (ctx.t("st_idioma"), IDIOMAS[ctx.config["idioma"]]),
    )
    for nome, valor in linhas:
        ctx.saida(f"{nome}: {valor}")
    if pids:
        pergunta = ctx.t("parar_qual", pids=", ".join(map(str, pids)))
        if ctx.submenu(pergunta, {"1": ctx.t("parar")}):
            for pid in pids:
                encerrar(pid)
            ctx.saida(ctx.t("parado"))


ACOES = {"1": iniciar, "2": instalar, "3": configurar, "4": status}


def executar_menu(
    entrada: Callable[[str], str] = input,
    saida: Callable[[str], None] = print,
    pasta: Path | None = None,
    cor: bool = False,
    setas: Any = None,
) -> int:
    """Laço do menu. Devolve o código de saída; fim da entrada (Ctrl+D/Ctrl+C) encerra sem erro."""
    pasta = pasta or pasta_config()
    ctx = Contexto(entrada, saida, pasta, carregar_config(pasta), cor, setas)
    while True:
        saida("")
        cabecalho(ctx)
        opcoes = {chave: ctx.t("op_" + chave) for chave in (*ACOES, "0")}
        try:
            escolha = ctx.escolher(ctx.t("escolha"), opcoes)
            if escolha == "0":
                return 0
            if escolha not in ACOES:
                saida(ctx.t("invalida", valor=escolha))
                continue
        except (EOFError, KeyboardInterrupt):
            saida("")
            return 0
        try:
            ACOES[escolha](ctx)
        except EOFError:
            return 0
        except KeyboardInterrupt:
            saida("")
            saida(ctx.t("interrompido"))
        except Exception as erro:  # noqa: BLE001 - o menu nunca morre com stack trace
            saida(ctx.t("erro", erro=erro))


def cabecalho(ctx: Contexto) -> None:
    if ctx.setas is not None and importlib.util.find_spec("rich"):
        from rich.console import Console
        from rich.panel import Panel

        painel = Panel.fit(ctx.t("subtitulo"), title=NOME_PRODUTO, border_style="cyan")
        Console().print(painel)
        return
    ctx.saida(pintar(NOME_PRODUTO, "1;36", ctx.cor))
    ctx.saida(ctx.t("subtitulo"))


def modo_do_terminal(entrada: Any, saida: Any) -> str:
    """``setas``, ``numerico`` ou ``sem_terminal`` (perguntar ali travaria sem ninguém ver)."""
    teclado = entrada is not None and entrada.isatty()
    tela = saida is not None and saida.isatty()
    if teclado and not tela:
        return "sem_terminal"
    return "setas" if teclado and os.environ.get("TERM") != "dumb" else "numerico"


def faltam_libs_do_menu() -> bool:
    return any(importlib.util.find_spec(nome) is None for nome in ("questionary", "rich"))


def venv_pronto() -> bool:
    python = python_do_venv()
    return python.exists() and not subprocess.call(
        [str(python), "-c", "import questionary, rich"], stderr=subprocess.DEVNULL
    )


def reiniciar_no_ambiente(config: dict, saida: Callable[[str], None]) -> int | None:
    """Sem as bibliotecas do menu, prepara o ``.venv`` e reabre o script dentro dele.

    Devolve o código de saída do menu reaberto, ou ``None`` para seguir neste processo.
    """
    if not faltam_libs_do_menu() or os.environ.get(VARIAVEL_REINICIADO):
        return None
    ctx = Contexto(input, saida, pasta_config(), config)
    try:
        if not venv_pronto():
            saida(ctx.t("bootstrap"))
            if not preparar_python(ctx):
                saida(ctx.t("bootstrap_falhou"))
                return None
        # Sem os.execv: no Windows ele devolve o terminal antes de o filho terminar.
        return subprocess.call(
            [str(python_do_venv()), str(Path(__file__).resolve())],
            env={**os.environ, VARIAVEL_REINICIADO: "1"},
        )
    except KeyboardInterrupt:
        return 0
    except Exception as erro:  # noqa: BLE001 - sem o ambiente, o menu numérico ainda funciona
        saida(ctx.t("erro", erro=erro))
        saida(ctx.t("bootstrap_falhou"))
        return None


def main() -> int:
    for fluxo in (sys.stdout, sys.stderr):
        if hasattr(fluxo, "reconfigure"):
            fluxo.reconfigure(encoding="utf-8", errors="replace")
    if os.name == "nt":
        os.system("")  # habilita sequências ANSI no console do Windows
    config = carregar_config(pasta_config())
    modo = modo_do_terminal(sys.stdin, sys.stdout)
    if modo == "sem_terminal":
        print(TEXTOS[config["idioma"]]["sem_terminal"], file=sys.stderr)
        return 0
    setas = None
    if modo == "setas":
        codigo = reiniciar_no_ambiente(config, print)
        if codigo is not None:
            return codigo
        if not faltam_libs_do_menu():
            import questionary as setas
    cor = modo == "setas" or (sys.stdout.isatty() and "NO_COLOR" not in os.environ)
    return executar_menu(cor=cor, setas=setas)


if __name__ == "__main__":
    sys.exit(main())
