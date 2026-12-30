// @vitest-environment happy-dom
// A tela inteira: o HTML de verdade, `main.ts` e os dados simulados (`simulacao.ts`).
import axe from "axe-core";
import { beforeEach, describe, expect, it, vi } from "vitest";
import html from "../index.html?raw";
import css from "./estilo.css?raw";

const janela = window as unknown as { happyDOM: { setViewport(v: { width: number }): void } };

function el<T extends HTMLElement>(seletor: string): T {
  const achado = document.querySelector<T>(seletor);
  if (!achado) throw new Error(`não achei ${seletor}`);
  return achado;
}

const nomes = (): string[] =>
  [...document.querySelectorAll("#corpo td.nome")].map((td) => td.firstChild?.textContent ?? "");

const linhaDe = (nome: string): HTMLTableRowElement => {
  const linha = [...document.querySelectorAll<HTMLTableRowElement>("#corpo tr")].find(
    (tr) => tr.querySelector("td.nome")?.firstChild?.textContent === nome,
  );
  if (!linha) throw new Error(`sem linha para ${nome}`);
  return linha;
};

function mudar(seletor: string, valor: string, evento: "input" | "change"): void {
  const campo = el<HTMLInputElement>(seletor);
  campo.value = valor;
  campo.dispatchEvent(new Event(evento, { bubbles: true }));
}

/** Carrega o HTML sem o `<script>` e o CSS do link, liga `main.ts` e espera a primeira atualização. */
async function abrirTela(idioma = "pt-BR"): Promise<void> {
  // O Node 25 em diante tem um `localStorage` próprio, vazio sem arquivo, que esconde o do DOM.
  const guardado = new Map([["idioma", idioma]]);
  vi.stubGlobal("localStorage", {
    getItem: (chave: string) => guardado.get(chave) ?? null,
    setItem: (chave: string, valor: string) => void guardado.set(chave, valor),
  });
  const semScripts = html.replace(/<script[\s\S]*?<\/script>/g, "").replace(/<link[^>]*>/g, "");
  document.documentElement.innerHTML = semScripts.slice(
    semScripts.indexOf("<head>"),
    semScripts.lastIndexOf("</html>"),
  );
  const estilo = document.createElement("style");
  estilo.textContent = css;
  document.head.append(estilo);
  vi.resetModules();
  await import("./main");
  await vi.waitFor(() => expect(el("#status").textContent).toMatch(/atualizada|refreshed/), {
    timeout: 4000,
  });
}

/** Sem leiaute no DOM de teste, o contraste fica com o teste dos tokens (`contraste.test.ts`). */
async function violacoes(): Promise<string[]> {
  const resultado = await axe.run(document, { rules: { "color-contrast": { enabled: false } } });
  return resultado.violations.map(
    (v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(", ")}`,
  );
}

describe("tela", () => {
  beforeEach(async () => {
    janela.happyDOM.setViewport({ width: 1024 });
    await abrirTela();
  });

  it("lista os jogos e marca o indisponível, com o botão desabilitado", () => {
    expect(nomes()).toContain("Aventura Estelar");
    const ausente = linhaDe("Saudade do Disco Externo");
    expect(ausente.querySelector(".selo")?.textContent).toBe("Indisponível");
    expect(ausente.querySelector("button")?.disabled).toBe(true);
    expect(linhaDe("Aventura Estelar").querySelector("button")?.disabled).toBe(false);
  });

  it("mostra onde ficam os logs, com o botão para abrir a pasta", () => {
    expect(el("#rodape").hidden).toBe(false);
    expect(el("#logs-caminho").textContent).toContain("logs");
    expect(el("#logs-abrir").textContent).toBe("Abrir pasta de logs");
  });

  it("trata o nome do jogo como texto, nunca como HTML", () => {
    expect(nomes()).toContain('<b>Negrito?</b> & "aspas" <img src=x onerror=alert(1)>');
    expect(document.querySelector("#corpo img, #corpo b")).toBeNull();
  });

  it("troca o idioma da tela e das linhas", () => {
    mudar("#idioma", "en", "change");
    expect(document.documentElement.lang).toBe("en");
    expect(el("#atualizar").textContent).toBe("Refresh");
    expect(linhaDe("Aventura Estelar").querySelector("button")?.textContent).toBe("Play");
  });

  it("mostra o aviso do disco ausente no idioma da tela", () => {
    const aviso = (): string => el("#avisos-lista li").textContent ?? "";
    expect(aviso()).toBe("Steam: Biblioteca indisponível: X:\\Jogos\\Steam (disco desconectado?)");
    mudar("#idioma", "en", "change");
    expect(aviso()).toBe("Steam: Library unavailable: X:\\Jogos\\Steam (disconnected drive?)");
  });

  it("filtra pela busca e explica a lista vazia", async () => {
    mudar("#busca", "orange", "input");
    await vi.waitFor(() => expect(nomes()).toEqual(["100% Orange Juice"]));
    mudar("#busca", "não existe", "input");
    await vi.waitFor(() => expect(el("#vazio").hidden).toBe(false));
    expect(el("#tabela").hidden).toBe(true);
  });

  it("ignora um jogo avulso achado por engano e permite desfazer", async () => {
    expect(linhaDe("Aventura Estelar").querySelector(".ignorar")).toBeNull();
    linhaDe("Jogo Avulso").querySelector<HTMLButtonElement>(".ignorar")!.click();
    await vi.waitFor(() => expect(nomes()).not.toContain("Jogo Avulso"));
    expect(el("#status").textContent).toContain("Jogo Avulso");
    expect(el("#ignoradas").hidden).toBe(false);

    el<HTMLButtonElement>("#ignoradas-lista button").click();
    await vi.waitFor(() => expect(nomes()).toContain("Jogo Avulso"), { timeout: 4000 });
    expect(el("#ignoradas").hidden).toBe(true);
  });

  it("não tem violação de acessibilidade, em português e em inglês", async () => {
    el<HTMLDetailsElement>("#painel-pastas").open = true;
    expect(await violacoes()).toEqual([]);
    mudar("#idioma", "en", "change");
    expect(await violacoes()).toEqual([]);
  });

  // O DOM de teste aplica as regras `@media` mas não desenha: prova o que some, não o que cabe.
  // O estilo calculado fica guardado por elemento, então cada largura tem o seu teste.
  const visivel = (seletor: string): boolean => getComputedStyle(el(seletor)).display !== "none";

  it("em 1024 px a coluna da loja aparece", () => {
    expect(visivel("thead th.col-fonte")).toBe(true);
    expect(visivel("#corpo td.col-fonte")).toBe(true);
  });

  it("em 375 px a coluna da loja some e as demais continuam", () => {
    janela.happyDOM.setViewport({ width: 375 });

    expect(visivel("thead th.col-fonte")).toBe(false);
    expect(visivel("#corpo td.col-fonte")).toBe(false);
    for (const coluna of ["#corpo td.nome", "#corpo td.num", "#corpo button"]) {
      expect(visivel(coluna), coluna).toBe(true);
    }
  });
});
