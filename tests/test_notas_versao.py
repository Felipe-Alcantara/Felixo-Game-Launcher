import subprocess

from scripts.versao.notas_versao import montar


def git(raiz, *args):
    identidade = ["-c", "user.name=teste", "-c", "user.email=teste@exemplo.invalid"]
    ajustes = ["-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"]
    subprocess.run(["git", *identidade, *ajustes, *args], cwd=raiz, check=True)


def commit(raiz, assunto, ia):
    (raiz / "IA.md").write_text(ia, encoding="utf-8")
    git(raiz, "add", "-A")
    git(raiz, "commit", "-q", "--allow-empty", "-m", assunto)


def test_notas_so_com_o_que_mudou_entre_as_tags(tmp_path):
    git(tmp_path, "init", "-q")
    commit(tmp_path, "feat: antiga", "## 01 — Antiga\n")
    git(tmp_path, "tag", "v0.1.0")
    primeira = montar("v0.1.0", tmp_path)
    assert "feat: antiga" in primeira and "- 01 — Antiga" in primeira

    commit(tmp_path, "fix(fontes): conserto", "## 01 — Antiga\n\n## 02 — Nova\n")
    commit(tmp_path, "docs: guia", "## 01 — Antiga\n\n## 02 — Nova\n")
    git(tmp_path, "tag", "v0.2.0")
    notas = montar("v0.2.0", tmp_path)

    assert "## Correções\n\n- fix(fontes): conserto" in notas
    assert "## Outras mudanças\n\n- docs: guia" in notas
    assert "- 02 — Nova" in notas
    assert "Antiga" not in notas and "antiga" not in notas
    assert "## Novidades" not in notas
    assert "SHA256SUMS.txt" in notas
