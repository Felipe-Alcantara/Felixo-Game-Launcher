import asyncio  # noqa: F401 - no Windows ele herda de subprocess.Popen: importar antes dos dublês
import json
import subprocess
from pathlib import Path

import pytest

import start_app


@pytest.fixture(autouse=True)
def sem_efeitos_reais(monkeypatch):
    """Nenhum teste roda npm, abre o aplicativo ou encerra processo de verdade."""

    def proibido(*args, **kwargs):
        raise AssertionError(f"efeito real no teste: {args}")

    monkeypatch.setattr(start_app.subprocess, "call", proibido)
    monkeypatch.setattr(start_app.subprocess, "Popen", proibido)
    monkeypatch.setattr(start_app.os, "kill", proibido)
    # Em vários sistemas, platform.platform() abre um programa (ver, uname).
    monkeypatch.setattr(start_app.platform, "platform", lambda: "Sistema-de-teste")
    monkeypatch.setattr(start_app, "pids_do_app", lambda: [])
    monkeypatch.setattr(start_app, "porta_em_uso", lambda porta: False)
    monkeypatch.setattr(start_app, "app_instalado", lambda: None)
    monkeypatch.setattr(start_app, "webview2_instalado", lambda: True)


@pytest.fixture
def comandos(monkeypatch):
    """Dublê dos comandos em primeiro plano: guarda o que foi pedido e devolve sucesso."""
    feitos: list[tuple[list[str], dict]] = []

    def chamar(args, **kwargs):
        feitos.append(([str(a) for a in args], kwargs))
        return 0

    monkeypatch.setattr(start_app.subprocess, "call", chamar)
    monkeypatch.setattr(start_app.shutil, "which", lambda exe: exe)
    return feitos


def entradas(*valores: str):
    """Entrada simulada: devolve os valores em ordem e, no fim, simula Ctrl+D."""
    restantes = iter(valores)

    def _entrada(_prompt: str = "") -> str:
        try:
            return next(restantes)
        except StopIteration:
            raise EOFError from None

    return _entrada


def rodar(*valores: str, pasta: Path):
    linhas: list[str] = []
    codigo = start_app.executar_menu(entradas(*valores), linhas.append, pasta)
    return codigo, "\n".join(linhas)


def test_idiomas_tem_as_mesmas_chaves():
    assert set(start_app.TEXTOS["pt-BR"]) == set(start_app.TEXTOS["en"])


def test_config_padrao_quando_o_arquivo_nao_existe(tmp_path):
    assert start_app.carregar_config(tmp_path) == {"idioma": "pt-BR"}


def test_config_ignora_arquivo_corrompido(tmp_path):
    (tmp_path / "config.json").write_text("{isto nao e json", encoding="utf-8")
    assert start_app.carregar_config(tmp_path) == {"idioma": "pt-BR"}


def test_config_ignora_idioma_desconhecido(tmp_path):
    (tmp_path / "config.json").write_text('{"idioma": "klingon"}', encoding="utf-8")
    assert start_app.carregar_config(tmp_path) == {"idioma": "pt-BR"}


def test_salvar_e_carregar_config_cria_a_pasta(tmp_path):
    pasta = tmp_path / "ainda" / "nao" / "existe"
    start_app.salvar_config(pasta, {"idioma": "en"})
    assert start_app.carregar_config(pasta) == {"idioma": "en"}
    assert not (pasta / "config.json.tmp").exists()


def test_pasta_config_no_windows(monkeypatch, tmp_path):
    monkeypatch.setattr(start_app.sys, "platform", "win32")
    monkeypatch.setenv("APPDATA", str(tmp_path))
    assert start_app.pasta_config() == tmp_path / start_app.NOME_APP


def test_pasta_config_no_macos(monkeypatch, tmp_path):
    monkeypatch.setattr(start_app.sys, "platform", "darwin")
    monkeypatch.setattr(Path, "home", lambda: tmp_path)
    esperado = tmp_path / "Library" / "Application Support" / start_app.NOME_APP
    assert start_app.pasta_config() == esperado


def test_pasta_config_no_linux(monkeypatch, tmp_path):
    monkeypatch.setattr(start_app.sys, "platform", "linux")
    monkeypatch.setenv("XDG_CONFIG_HOME", str(tmp_path))
    assert start_app.pasta_config() == tmp_path / start_app.NOME_APP


def test_ferramentas_ausentes_usa_o_path(monkeypatch):
    monkeypatch.setattr(start_app.shutil, "which", lambda exe: None if exe == "rustc" else exe)
    assert start_app.ferramentas_ausentes() == ["Rust"]


def test_menu_sai_com_zero(tmp_path):
    codigo, texto = rodar("0", pasta=tmp_path)
    assert codigo == 0
    assert "Felixo Game Launcher" in texto


def test_menu_encerra_sem_erro_no_fim_da_entrada(tmp_path):
    codigo, _ = rodar(pasta=tmp_path)
    assert codigo == 0


def test_menu_opcao_invalida_avisa_e_continua(tmp_path):
    codigo, texto = rodar("x", "0", pasta=tmp_path)
    assert codigo == 0
    assert "Opção inválida: 'x'" in texto


def test_menu_ignora_o_bom_do_pipe_do_powershell(tmp_path):
    _, texto = rodar("﻿4", "0", pasta=tmp_path)
    assert "Opção inválida" not in texto
    assert "Sistema:" in texto


def preparar_interface(monkeypatch, tmp_path: Path) -> Path:
    raiz = tmp_path / "repo"
    (raiz / "node_modules" / "@tauri-apps" / "cli").mkdir(parents=True)
    (raiz / "src-tauri").mkdir()
    (raiz / "pyproject.toml").write_text(
        '[project]\ndependencies = ["questionary==1.0", "rich==2.0"]\n', encoding="utf-8"
    )
    monkeypatch.setattr(start_app, "RAIZ", raiz)
    return raiz


def test_iniciar_sobe_o_modo_de_desenvolvimento(monkeypatch, tmp_path, comandos):
    raiz = preparar_interface(monkeypatch, tmp_path)
    _, texto = rodar("1", "0", pasta=tmp_path)
    ((args, opcoes),) = comandos
    assert args == ["npm", "run", "tauri", "--", "dev"]
    assert opcoes["cwd"] == raiz
    # o Vite encerra quando a entrada padrão fecha: o servidor precisa herdá-la
    assert "stdin" not in opcoes
    assert "FELIXO_GAME_LAUNCHER_DADOS" not in texto


def test_iniciar_usa_a_porta_e_a_pasta_configuradas(monkeypatch, tmp_path, comandos):
    preparar_interface(monkeypatch, tmp_path)
    monkeypatch.delenv("FELIXO_GAME_LAUNCHER_DADOS", raising=False)
    dados = str(tmp_path / "dados")
    start_app.salvar_config(tmp_path, {"idioma": "pt-BR", "porta": 1500, "pasta_dados": dados})
    rodar("1", "0", pasta=tmp_path)
    ((args, opcoes),) = comandos
    assert args[:6] == ["npm", "run", "tauri", "--", "dev", "--config"]
    build = json.loads(Path(args[6]).read_text(encoding="utf-8"))["build"]
    assert build["devUrl"] == "http://localhost:1500"
    assert build["beforeDevCommand"] == "npm run dev -- --port 1500"
    assert opcoes["env"]["FELIXO_GAME_LAUNCHER_DADOS"] == dados


def test_iniciar_sem_dependencias_avisa_e_deixa_decidir(monkeypatch, tmp_path, comandos):
    raiz = preparar_interface(monkeypatch, tmp_path)
    (raiz / "node_modules" / "@tauri-apps" / "cli").rmdir()
    _, texto = rodar("1", "0", "0", pasta=tmp_path)
    assert "Instalar" in texto
    assert comandos == []
    rodar("1", "1", "0", pasta=tmp_path)
    assert len(comandos) == 1


def test_iniciar_sem_npm_nao_tenta_rodar(monkeypatch, tmp_path, comandos):
    preparar_interface(monkeypatch, tmp_path)
    monkeypatch.setattr(start_app.shutil, "which", lambda exe: None)
    _, texto = rodar("1", "0", pasta=tmp_path)
    assert "npm" in texto
    assert comandos == []


def test_iniciar_abre_o_aplicativo_instalado(monkeypatch, tmp_path):
    preparar_interface(monkeypatch, tmp_path)
    abertos = []
    monkeypatch.setattr(start_app, "app_instalado", lambda: ["/opt/fgl"])
    monkeypatch.setattr(start_app.subprocess, "Popen", lambda args, **kw: abertos.append(args))
    _, texto = rodar("1", "1", "0", pasta=tmp_path)
    assert abertos == [["/opt/fgl"]]
    assert "aberto" in texto


def test_erro_de_uma_acao_volta_ao_menu_sem_traceback(monkeypatch, tmp_path):
    preparar_interface(monkeypatch, tmp_path)
    monkeypatch.setattr(start_app.shutil, "which", lambda exe: exe)

    def quebra(*args, **kwargs):
        raise OSError("disco sumiu")

    monkeypatch.setattr(start_app.subprocess, "call", quebra)
    codigo, texto = rodar("1", "0", pasta=tmp_path)
    assert codigo == 0
    assert "disco sumiu" in texto
    assert "Traceback" not in texto


def test_ctrl_c_durante_o_desenvolvimento_volta_ao_menu(monkeypatch, tmp_path):
    preparar_interface(monkeypatch, tmp_path)
    monkeypatch.setattr(start_app.shutil, "which", lambda exe: exe)

    def interrompe(*args, **kwargs):
        raise KeyboardInterrupt

    monkeypatch.setattr(start_app.subprocess, "call", interrompe)
    codigo, texto = rodar("1", "4", "0", pasta=tmp_path)
    assert codigo == 0
    assert "Interrompido" in texto
    assert "Sistema:" in texto


def test_instalar_roda_npm_ci_e_prepara_o_python(monkeypatch, tmp_path, comandos):
    preparar_interface(monkeypatch, tmp_path)
    _, texto = rodar("2", "0", pasta=tmp_path)
    assert [args for args, _ in comandos] == [["npm", "ci"], ["uv", "sync", "--frozen"]]
    assert all(kw["stdin"] == subprocess.DEVNULL for _, kw in comandos)
    assert "Tudo pronto" in texto


def test_instalar_sem_uv_cria_o_venv_e_usa_o_pip(monkeypatch, tmp_path, comandos):
    raiz = preparar_interface(monkeypatch, tmp_path)
    monkeypatch.setattr(start_app.shutil, "which", lambda exe: None if exe == "uv" else exe)
    rodar("2", "0", pasta=tmp_path)
    python = str(start_app.python_do_venv())
    assert [args for args, _ in comandos][1:] == [
        [start_app.sys.executable, "-m", "venv", str(raiz / ".venv")],
        [python, "-m", "ensurepip", "--upgrade"],
        [python, "-m", "pip", "install", "questionary==1.0", "rich==2.0"],
    ]


def test_instalar_diz_o_que_falta_e_o_que_fazer(monkeypatch, tmp_path, comandos):
    preparar_interface(monkeypatch, tmp_path)
    monkeypatch.setattr(start_app.shutil, "which", lambda exe: None)
    monkeypatch.setattr(start_app, "webview2_instalado", lambda: False)
    _, texto = rodar("2", "0", pasta=tmp_path)
    assert "Faltam ferramentas" in texto and "Rust" in texto
    assert start_app.URL_PRE_REQUISITOS in texto
    assert "WebView2" in texto
    assert "Tudo pronto" not in texto
    assert ["npm", "ci"] not in [args for args, _ in comandos]


def test_instalar_informa_quando_o_npm_ci_falha(monkeypatch, tmp_path):
    preparar_interface(monkeypatch, tmp_path)
    monkeypatch.setattr(start_app.shutil, "which", lambda exe: exe)
    monkeypatch.setattr(start_app.subprocess, "call", lambda args, **kw: 1)
    _, texto = rodar("2", "0", pasta=tmp_path)
    assert "código 1" in texto
    assert "Tudo pronto" not in texto


def test_configurar_troca_o_idioma_e_persiste(tmp_path):
    _, texto = rodar("3", "1", "en", "0", pasta=tmp_path)
    assert start_app.carregar_config(tmp_path) == {"idioma": "en"}
    assert "Quit" in texto  # o menu seguinte já aparece em inglês


def test_configurar_rejeita_idioma_invalido(tmp_path):
    _, texto = rodar("3", "1", "xx", "0", pasta=tmp_path)
    assert "Nada foi alterado" in texto
    assert start_app.carregar_config(tmp_path) == {"idioma": "pt-BR"}


def test_configurar_pasta_de_dados_e_porta(tmp_path):
    dados = tmp_path / "meus dados"
    rodar("3", "2", str(dados), "0", pasta=tmp_path)
    rodar("3", "3", "1500", "0", pasta=tmp_path)
    assert start_app.carregar_config(tmp_path) == {
        "idioma": "pt-BR",
        "pasta_dados": str(dados),
        "porta": 1500,
    }
    rodar("3", "2", "", "0", pasta=tmp_path)
    rodar("3", "3", "", "0", pasta=tmp_path)
    assert start_app.carregar_config(tmp_path) == {"idioma": "pt-BR"}


@pytest.mark.parametrize("opcao, valor", [("2", "relativa"), ("3", "80"), ("3", "abc")])
def test_configurar_recusa_valor_invalido(opcao, valor, tmp_path):
    _, texto = rodar("3", opcao, valor, "0", pasta=tmp_path)
    assert "Nada foi alterado" in texto
    assert start_app.carregar_config(tmp_path) == {"idioma": "pt-BR"}


def test_configurar_avisa_quando_nao_consegue_salvar(tmp_path):
    ocupada = tmp_path / "arquivo"
    ocupada.write_text("x", encoding="utf-8")  # um arquivo no lugar da pasta de configuração
    _, texto = rodar("3", "1", "en", "0", pasta=ocupada)
    assert "Could not save" in texto


def test_config_ignora_porta_e_pasta_invalidas(tmp_path):
    (tmp_path / "config.json").write_text('{"porta": "x", "pasta_dados": 3}', encoding="utf-8")
    assert start_app.carregar_config(tmp_path) == {"idioma": "pt-BR"}


def test_status_mostra_o_estado_real(monkeypatch, tmp_path):
    dados = tmp_path / "dados"
    dados.mkdir()
    (dados / "biblioteca.db").write_bytes(b"")
    start_app.salvar_config(tmp_path, {"idioma": "pt-BR", "pasta_dados": str(dados)})
    monkeypatch.delenv("FELIXO_GAME_LAUNCHER_DADOS", raising=False)
    monkeypatch.setattr(start_app, "porta_em_uso", lambda porta: porta == 1420)
    _, texto = rodar("4", "0", pasta=tmp_path)
    assert "1420: em uso" in texto
    assert "Aplicativo aberto: não" in texto
    assert "biblioteca.db (existe)" in texto


@pytest.mark.parametrize("resposta, encerrados", [("1", [42]), ("0", [])])
def test_status_para_o_aplicativo_so_com_confirmacao(monkeypatch, tmp_path, resposta, encerrados):
    mortos: list[int] = []
    monkeypatch.setattr(start_app, "pids_do_app", lambda: [42])
    monkeypatch.setattr(start_app, "encerrar", mortos.append)
    _, texto = rodar("4", resposta, "0", pasta=tmp_path)
    assert "PID 42" in texto
    assert mortos == encerrados


@pytest.mark.parametrize(
    "plataforma, saida",
    [
        ("win32", '"felixo-game-launcher.exe","42","Console","1","10 K"\n'),
        ("linux", "   42 felixo-game-lau\n    7 python3\n"),
        ("darwin", "   42 /Applications/X.app/Contents/MacOS/felixo-game-launcher\n"),
    ],
)
def test_le_os_processos_do_aplicativo(plataforma, saida):
    assert start_app.pids_da_saida(saida, plataforma) == [42]


def test_tasklist_sem_processo():
    assert start_app.pids_da_saida("INFO: No tasks are running.\n", "win32") == []


def test_menu_por_setas_usa_o_questionary(monkeypatch, tmp_path):
    respostas = iter(["4", "0"])
    vistos = []

    class Pergunta:
        def __init__(self, mensagem, choices):
            vistos.append([c.title for c in choices])

        def ask(self):
            return next(respostas)

    class Escolha:
        def __init__(self, title, value):
            self.title, self.value = title, value

    falso = type("Q", (), {"select": Pergunta, "Choice": Escolha})
    linhas: list[str] = []
    codigo = start_app.executar_menu(entradas(), linhas.append, tmp_path, setas=falso)
    assert codigo == 0
    assert any("Instalar" in titulo for titulo in vistos[0])
    assert any("Sistema:" in linha for linha in linhas)


def test_menu_por_setas_cancelado_sai(tmp_path):
    pergunta = type("P", (), {"ask": lambda self: None})
    falso = type("Q", (), {"select": lambda *a, **k: pergunta(), "Choice": lambda *a, **k: None})
    assert start_app.executar_menu(entradas(), lambda _: None, tmp_path, setas=falso) == 0


def test_console_sem_suporte_a_setas_cai_no_menu_numerico(tmp_path):
    def select(*args, **kwargs):
        raise RuntimeError("sem console")

    falso = type("Q", (), {"select": select, "Choice": lambda *a, **k: None})
    linhas: list[str] = []
    codigo = start_app.executar_menu(entradas("0"), linhas.append, tmp_path, setas=falso)
    assert codigo == 0
    assert any("0) " in linha for linha in linhas)


def test_setas_de_verdade_com_o_questionary(tmp_path):
    """Sem dublê: duas setas para baixo levam ao "sair", e Enter confirma."""
    import questionary
    from prompt_toolkit.application import create_app_session
    from prompt_toolkit.input import create_pipe_input
    from prompt_toolkit.output import DummyOutput

    ctx = start_app.Contexto(entradas(), lambda _: None, tmp_path, setas=questionary)
    with create_pipe_input() as teclado, create_app_session(input=teclado, output=DummyOutput()):
        teclado.send_text("\x1b[B" * 2 + "\r")
        assert ctx.escolher("?", {"1": "um", "2": "dois", "0": "sair"}) == "0"
    assert ctx.setas is questionary  # não caiu no menu numérico


class Fluxo:
    def __init__(self, tty: bool):
        self.tty = tty

    def isatty(self) -> bool:
        return self.tty


@pytest.mark.parametrize(
    "entrada, saida, termo, esperado",
    [
        (True, True, "xterm", "setas"),
        (True, True, "dumb", "numerico"),
        (False, True, "xterm", "numerico"),
        (False, False, "xterm", "numerico"),
        (True, False, "xterm", "sem_terminal"),
    ],
)
def test_modo_do_terminal(monkeypatch, entrada, saida, termo, esperado):
    monkeypatch.setenv("TERM", termo)
    assert start_app.modo_do_terminal(Fluxo(entrada), Fluxo(saida)) == esperado


def test_bootstrap_nao_reinicia_em_laco(monkeypatch):
    monkeypatch.setenv("FELIXO_START_APP_REINICIADO", "1")
    monkeypatch.setattr(start_app, "faltam_libs_do_menu", lambda: True)
    assert start_app.reiniciar_no_ambiente({"idioma": "pt-BR"}, lambda _: None) is None


def test_bootstrap_instala_e_reabre_no_venv(monkeypatch, tmp_path, comandos):
    preparar_interface(monkeypatch, tmp_path)
    monkeypatch.delenv("FELIXO_START_APP_REINICIADO", raising=False)
    monkeypatch.setattr(start_app, "faltam_libs_do_menu", lambda: True)
    assert start_app.reiniciar_no_ambiente({"idioma": "pt-BR"}, lambda _: None) == 0
    assert comandos[0][0] == ["uv", "sync", "--frozen"]
    assert comandos[1][0][0] == str(start_app.python_do_venv())
    assert comandos[1][1]["env"]["FELIXO_START_APP_REINICIADO"] == "1"


def test_venv_ja_pronto_reabre_sem_instalar_de_novo(monkeypatch, tmp_path, comandos):
    preparar_interface(monkeypatch, tmp_path)
    python = start_app.python_do_venv()
    python.parent.mkdir(parents=True)
    python.write_bytes(b"")
    monkeypatch.delenv("FELIXO_START_APP_REINICIADO", raising=False)
    monkeypatch.setattr(start_app, "faltam_libs_do_menu", lambda: True)
    linhas: list[str] = []
    assert start_app.reiniciar_no_ambiente({"idioma": "pt-BR"}, linhas.append) == 0
    assert [args[1:] for args, _ in comandos] == [
        ["-c", "import questionary, rich"],
        [str(Path(start_app.__file__).resolve())],
    ]
    assert linhas == []


def test_bootstrap_que_falha_segue_no_menu_numerico(monkeypatch, tmp_path):
    preparar_interface(monkeypatch, tmp_path)
    monkeypatch.delenv("FELIXO_START_APP_REINICIADO", raising=False)
    monkeypatch.setattr(start_app, "faltam_libs_do_menu", lambda: True)
    monkeypatch.setattr(start_app.shutil, "which", lambda exe: exe)
    monkeypatch.setattr(start_app.subprocess, "call", lambda args, **kw: 1)
    assert start_app.reiniciar_no_ambiente({"idioma": "pt-BR"}, lambda _: None) is None


def test_status_mostra_sistema_idioma_e_ferramentas(monkeypatch, tmp_path):
    monkeypatch.setattr(start_app.shutil, "which", lambda exe: None if exe == "git" else exe)
    _, texto = rodar("4", "0", pasta=tmp_path)
    assert "Sistema:" in texto
    assert "Git: falta" in texto
    assert "Rust: ok" in texto
    assert "Português (Brasil)" in texto


@pytest.mark.parametrize("idioma", ["pt-BR", "en"])
def test_todo_texto_do_menu_formata_sem_erro(idioma, tmp_path):
    ctx = start_app.Contexto(entradas(), lambda _: None, tmp_path, {"idioma": idioma})
    for chave in ("subtitulo", "op_1", "op_2", "op_3", "op_4", "op_0", "escolha", "tudo_ok"):
        assert ctx.t(chave)


def test_pasta_de_logs_acompanha_a_pasta_de_dados(monkeypatch, tmp_path):
    monkeypatch.delenv(start_app.VARIAVEL_DADOS, raising=False)
    monkeypatch.setattr(start_app.sys, "platform", "win32")
    monkeypatch.setenv("LOCALAPPDATA", str(tmp_path))
    assert start_app.pasta_de_logs({}) == tmp_path / start_app.ID_APP / "logs"

    outra = tmp_path / "Dados do João"
    assert start_app.pasta_de_logs({"pasta_dados": str(outra)}) == outra / "logs"
