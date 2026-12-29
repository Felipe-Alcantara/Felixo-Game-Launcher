"""Sobe a versão do aplicativo em todos os arquivos, ou confere se concordam.

Uso:
  python -m scripts.versao.subir_versao 0.2.0
  python -m scripts.versao.subir_versao --conferir [v0.2.0]

Os crates internos ficam em 0.0.0 de propósito: não são publicados.
"""

import argparse
import json
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

APP = "felixo-game-launcher"
TAURI = "src-tauri/tauri.conf.json"
CARGO = "src-tauri/Cargo.toml"
ARQUIVOS = ["package.json", "package-lock.json", TAURI, CARGO, "Cargo.lock"]
# https://semver.org, sem os metadados de build (o instalador não os usa).
SEMVER = re.compile(
    r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)"
    r"(-(0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*)(\.(0|[1-9]\d*|\d*[a-zA-Z-][0-9a-zA-Z-]*))*)?"
)


def versoes(raiz: Path) -> dict[str, str]:
    """A versão escrita em cada lugar."""

    def texto(nome: str) -> str:
        return (raiz / nome).read_text(encoding="utf-8")

    trava_npm = json.loads(texto("package-lock.json"))
    pacotes = tomllib.loads(texto("Cargo.lock"))["package"]
    return {
        "package.json": json.loads(texto("package.json"))["version"],
        "package-lock.json": trava_npm["version"],
        "package-lock.json (pacote raiz)": trava_npm["packages"][""]["version"],
        TAURI: json.loads(texto(TAURI))["version"],
        CARGO: tomllib.loads(texto(CARGO))["package"]["version"],
        "Cargo.lock": next(p["version"] for p in pacotes if p["name"] == APP),
    }


def divergencias(raiz: Path, esperada: str | None = None) -> list[str]:
    achadas = versoes(raiz)
    esperada = esperada or achadas["package.json"]
    return [f"{onde}: {v} (esperado {esperada})" for onde, v in achadas.items() if v != esperada]


def _rodar(raiz: Path, *comando: str) -> None:
    subprocess.run(comando, cwd=raiz, check=True)


def _trocar(arquivo: Path, padrao: str, versao: str) -> None:
    # Em bytes, para não trocar o fim de linha do arquivo.
    texto, trocas = re.subn(
        padrao, rf"\g<1>{versao}\g<2>", arquivo.read_bytes().decode("utf-8"), count=1, flags=re.M
    )
    if not trocas:
        raise ValueError(f"não achei a versão em {arquivo.name}")
    arquivo.write_bytes(texto.encode("utf-8"))


def subir(raiz: Path, versao: str, rodar=_rodar) -> None:
    if not SEMVER.fullmatch(versao):
        raise ValueError(f"versão fora do SemVer: {versao!r} (exemplo: 1.2.3)")
    npm, cargo = shutil.which("npm"), shutil.which("cargo")
    if not npm or not cargo:
        raise ValueError("preciso do npm e do cargo no PATH para atualizar os lockfiles")

    originais = {nome: (raiz / nome).read_bytes() for nome in ARQUIVOS}
    try:
        _trocar(raiz / TAURI, r'^(  "version": ")[^"]*(")', versao)
        _trocar(raiz / CARGO, r'(\A\[package\][^\[]*?^version = ")[^"]*(")', versao)
        # package.json e os dois lockfiles: cada ferramenta escreve o seu.
        rodar(raiz, npm, "version", versao, "--no-git-tag-version", "--allow-same-version")
        rodar(raiz, cargo, "update", "--workspace", "--offline")
        if restos := divergencias(raiz, versao):
            raise ValueError("a versão não entrou em tudo:\n" + "\n".join(restos))
    except BaseException:
        for nome, conteudo in originais.items():
            (raiz / nome).write_bytes(conteudo)
        raise


def main(argv: list[str] | None = None, raiz: Path = Path(".")) -> int:
    leitor = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    leitor.add_argument("versao", nargs="?", help="versão nova (ou a tag, com --conferir)")
    leitor.add_argument("--conferir", action="store_true", help="só conferir, sem escrever")
    args = leitor.parse_args(argv)
    versao = args.versao.removeprefix("v") if args.versao else None

    if args.conferir:
        if erros := divergencias(raiz, versao):
            print("Versões divergentes:", *erros, sep="\n  ")
            return 1
        print(f"Versão {versoes(raiz)['package.json']} igual em todos os arquivos.")
        return 0

    if not versao:
        leitor.error("informe a versão nova ou --conferir")
    try:
        subir(raiz, versao)
    except (ValueError, subprocess.CalledProcessError) as erro:
        print(f"Nada mudou: {erro}", file=sys.stderr)
        return 1
    print(f"Versão {versao} gravada. Confira o diff, registre no IA.md e faça o commit.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
