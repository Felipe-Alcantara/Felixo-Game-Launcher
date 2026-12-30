import { describe, expect, it } from "vitest";
import { mensagemDeErro } from "./api";

describe("mensagemDeErro", () => {
  it("traduz os códigos conhecidos do shell", () => {
    expect(mensagemDeErro({ codigo: "jogo_indisponivel" }, "pt-BR")).toContain("indisponível");
    expect(mensagemDeErro({ codigo: "jogo_indisponivel" }, "en")).toContain("unavailable");
    expect(mensagemDeErro({ codigo: "jogo_nao_encontrado" }, "en")).toContain("not found");
    expect(mensagemDeErro({ codigo: "fora_do_tauri" }, "pt-BR")).toContain("aplicativo");
  });

  it("traduz pasta inválida levando o motivo do núcleo", () => {
    const erro = { codigo: "pasta_invalida", detalhe: "X não é uma pasta que existe" };
    expect(mensagemDeErro(erro, "pt-BR")).toBe("Pasta inválida: X não é uma pasta que existe");
    expect(mensagemDeErro(erro, "en")).toBe("Invalid folder: X não é uma pasta que existe");
  });

  it("dá uma frase própria para cada falha ao abrir um jogo", () => {
    const codigos = [
      "sem_launcher",
      "sem_permissao",
      "bloqueado_pelo_sistema",
      "executavel_ausente",
      "executavel_fora_da_pasta",
      "abrir",
    ];
    for (const idioma of ["pt-BR", "en"] as const) {
      const frases = codigos.map((codigo) => mensagemDeErro({ codigo, detalhe: "x" }, idioma));
      expect(new Set(frases).size).toBe(codigos.length);
      for (const frase of frases) expect(frase).not.toMatch(/Algo deu errado|went wrong/);
    }
  });

  it("mostra o detalhe quando o código é desconhecido", () => {
    const mensagem = mensagemDeErro({ codigo: "biblioteca", detalhe: "disco cheio" }, "pt-BR");
    expect(mensagem).toContain("disco cheio");
  });

  it("aceita um Error comum, uma string e valores estranhos sem quebrar", () => {
    expect(mensagemDeErro(new Error("falhou"), "en")).toContain("falhou");
    expect(mensagemDeErro("texto solto", "en")).toContain("texto solto");
    expect(mensagemDeErro(null, "en")).toContain("null");
    expect(mensagemDeErro({}, "en")).not.toContain("undefined");
  });
});
