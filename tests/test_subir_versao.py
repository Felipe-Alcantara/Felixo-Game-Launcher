import json
import shutil
import subprocess
from pathlib import Path

import pytest

from scripts.versao import subir_versao as sv

RAIZ = Path(__file__).resolve().parents[1]


@pytest.fixture
def copia(tmp_path):
    """Cópia temporária dos arquivos de verdade do repositório."""
    (tmp_path / "src-tauri").mkdir()
    for nome in sv.ARQUIVOS:
        shutil.copyfile(RAIZ / nome, tmp_path / nome)
    return tmp_path


@pytest.fixture(autouse=True)
def ferramentas(monkeypatch):
    monkeypatch.setattr(sv.shutil, "which", lambda nome: nome)


def imitar(raiz, ferramenta, *args):
    """Faz o que o npm e o cargo fariam, sem depender deles no teste."""
    if ferramenta == "npm":
        for nome in ("package.json", "package-lock.json"):
            dados = json.loads((raiz / nome).read_text(encoding="utf-8"))
            dados["version"] = args[1]
            if "packages" in dados:
                dados["packages"][""]["version"] = args[1]
            (raiz / nome).write_text(json.dumps(dados), encoding="utf-8")
    else:
        nova = json.loads((raiz / sv.TAURI).read_text(encoding="utf-8"))["version"]
        trava = (raiz / "Cargo.lock").read_text(encoding="utf-8")
        antigo = f'name = "{sv.APP}"\nversion = "{sv.versoes(raiz)["Cargo.lock"]}"'
        trava = trava.replace(antigo, f'name = "{sv.APP}"\nversion = "{nova}"')
        (raiz / "Cargo.lock").write_text(trava, encoding="utf-8")


def test_repositorio_concorda():
    assert sv.divergencias(RAIZ) == []


def test_sobe_em_todos_os_arquivos(copia):
    sv.subir(copia, "9.8.7-beta.1", rodar=imitar)
    assert set(sv.versoes(copia).values()) == {"9.8.7-beta.1"}


def test_conferir_acusa_divergencia_e_tag_errada(copia, capsys):
    assert sv.main(["--conferir"], raiz=copia) == 0
    assert sv.main(["--conferir", "v9.9.9"], raiz=copia) == 1
    sv._trocar(copia / sv.TAURI, r'^(  "version": ")[^"]*(")', "9.9.9")
    assert sv.main(["--conferir"], raiz=copia) == 1
    assert "tauri.conf.json: 9.9.9" in capsys.readouterr().out


def test_falha_no_meio_devolve_os_arquivos(copia):
    antes = [(copia / n).read_bytes() for n in sv.ARQUIVOS]

    def quebrar(raiz, ferramenta, *args):
        if ferramenta == "cargo":
            raise subprocess.CalledProcessError(1, ferramenta)
        imitar(raiz, ferramenta, *args)

    with pytest.raises(subprocess.CalledProcessError):
        sv.subir(copia, "9.8.7", rodar=quebrar)
    assert [(copia / n).read_bytes() for n in sv.ARQUIVOS] == antes


@pytest.mark.parametrize("ruim", ["1.2", "01.2.3", "1.2.3+x", "1.2.3; rm", ""])
def test_recusa_versao_invalida(copia, ruim):
    with pytest.raises(ValueError):
        sv.subir(copia, ruim, rodar=imitar)
