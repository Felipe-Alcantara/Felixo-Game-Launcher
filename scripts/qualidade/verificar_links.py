"""Confere se os links relativos dos arquivos Markdown apontam para arquivos e âncoras que existem.

Uso: ``python -m scripts.qualidade.verificar_links``. Sai com código 1 se houver link quebrado.
Links externos (http, https, mailto) são ignorados; código em bloco ou em linha também,
para que exemplos de sintaxe não contem como link de verdade.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path
from urllib.parse import unquote

PASTAS_IGNORADAS = {".git", ".venv", "node_modules", "target", "dist"}
LINK = re.compile(r"\[[^\]]*\]\(([^)\s]+)(?:\s+\"[^\"]*\")?\)")
BLOCO_DE_CODIGO = re.compile(r"```.*?```", re.DOTALL)
CODIGO_EM_LINHA = re.compile(r"`[^`\n]*`")
EXTERNOS = ("http://", "https://", "mailto:")
TITULO = re.compile(r"^#{1,6}[ \t]+(.+?)[ \t]*$", re.MULTILINE)


def _sem_codigo(texto: str) -> str:
    """Remove o código, mas mantém as quebras de linha para os números de linha baterem."""
    texto = BLOCO_DE_CODIGO.sub(lambda m: "\n" * m.group(0).count("\n"), texto)
    return CODIGO_EM_LINHA.sub("", texto)


def _ancoras(arquivo: Path) -> set[str]:
    """Âncoras dos títulos, como o GitHub as gera (repetidos ganham sufixo -1, -2...)."""
    # shortcut: não cobre âncora em HTML nem emoji com seletor de variação (como o de ⚠️).
    texto = BLOCO_DE_CODIGO.sub("", arquivo.read_text(encoding="utf-8"))
    vistas: dict[str, int] = {}
    ancoras: set[str] = set()
    for titulo in TITULO.findall(texto):
        base = re.sub(r"[^\w\- ]", "", titulo.lower()).replace(" ", "-")
        repeticao = vistas.get(base, 0)
        vistas[base] = repeticao + 1
        ancoras.add(f"{base}-{repeticao}" if repeticao else base)
    return ancoras


def verificar(raiz: Path) -> list[str]:
    """Devolve uma mensagem `arquivo:linha: alvo` para cada link relativo quebrado."""
    erros: list[str] = []
    for arquivo in sorted(raiz.rglob("*.md")):
        relativo = arquivo.relative_to(raiz)
        if PASTAS_IGNORADAS & set(relativo.parts):
            continue
        texto = _sem_codigo(arquivo.read_text(encoding="utf-8"))
        for numero, linha in enumerate(texto.splitlines(), start=1):
            for alvo in LINK.findall(linha):
                if alvo.startswith(EXTERNOS):
                    continue
                antes, _, fragmento = alvo.partition("#")
                caminho = unquote(antes.split("?", 1)[0])
                destino = arquivo.parent / caminho if caminho else arquivo
                if not destino.exists() or (
                    fragmento
                    and destino.suffix.lower() == ".md"
                    and unquote(fragmento) not in _ancoras(destino)
                ):
                    erros.append(f"{relativo.as_posix()}:{numero}: {alvo}")
    return erros


def main() -> int:
    erros = verificar(Path(__file__).resolve().parents[2])
    for erro in erros:
        print(f"link quebrado: {erro}")
    print(f"{len(erros)} link(s) quebrado(s).")
    return 1 if erros else 0


if __name__ == "__main__":
    sys.exit(main())
