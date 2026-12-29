"""Monta as notas de uma Release a partir dos commits e do IA.md entre duas tags.

Uso: python -m scripts.versao.notas_versao v0.2.0
"""

import re
import subprocess
import sys
from pathlib import Path

REPO = "https://github.com/Felipe-Alcantara/Felixo-Game-Launcher"
SECOES = {"feat": "Novidades", "fix": "Correções"}
AVISO = (
    "Pré-lançamento sem assinatura de código: o Windows pode mostrar o aviso do SmartScreen "
    "e o macOS pode pedir para abrir pelo menu de contexto. Veja o README para os detalhes."
)


def _git(raiz: Path, *args: str) -> str:
    return subprocess.run(
        ["git", *args],
        cwd=raiz,
        input="",  # o hash-object lê a entrada padrão
        check=True,
        capture_output=True,
        encoding="utf-8",
    ).stdout


def montar(tag: str, raiz: Path = Path(".")) -> str:
    try:
        anterior = _git(raiz, "describe", "--tags", "--abbrev=0", "--match", "v*", f"{tag}^")
    except subprocess.CalledProcessError:
        anterior = ""  # primeira Release: vale o histórico inteiro
    anterior = anterior.strip()
    intervalo = f"{anterior}..{tag}" if anterior else tag

    grupos: dict[str, list[str]] = {"Novidades": [], "Correções": [], "Outras mudanças": []}
    for linha in _git(raiz, "log", "--no-merges", "--format=%h %s", intervalo).splitlines():
        hash_, assunto = linha.split(" ", 1)
        casou = re.match(r"(\w+)(?:\([^)]*\))?!?:", assunto)
        secao = SECOES.get(casou[1] if casou else "", "Outras mudanças")
        grupos[secao].append(f"- {assunto} ({hash_})")

    notas = [AVISO, ""]
    for titulo, itens in grupos.items():
        if itens:
            notas += [f"## {titulo}", "", *itens, ""]

    base = anterior or _git(raiz, "hash-object", "-t", "tree", "--stdin").strip()
    diff = _git(raiz, "diff", "--unified=0", base, tag, "--", "IA.md")
    entradas = [f"- {linha[4:]}" for linha in diff.splitlines() if linha.startswith("+## ")]
    if entradas:
        link = f"[IA.md]({REPO}/blob/{tag}/IA.md)"
        notas += ["## Registro do projeto", "", f"Entradas novas no {link}:", "", *entradas, ""]

    notas += [
        "## Conferir o download",
        "",
        "O `SHA256SUMS.txt` anexo traz o SHA-256 de cada arquivo. No Linux, "
        "`sha256sum --ignore-missing -c SHA256SUMS.txt`; no macOS, `shasum -a 256 <arquivo>`; "
        "no Windows, `Get-FileHash <arquivo>`. O valor tem que ser igual ao da lista.",
    ]
    return "\n".join(notas) + "\n"


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    sys.stdout.reconfigure(encoding="utf-8")
    print(montar(sys.argv[1]), end="")
