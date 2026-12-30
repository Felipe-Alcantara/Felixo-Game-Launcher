// Contraste (WCAG 2.2 AA) calculado dos tokens de cor do CSS, nos dois temas.
import { describe, expect, it } from "vitest";
import css from "./estilo.css?raw";

const tokens = (bloco: string): Record<string, string> =>
  Object.fromEntries(
    [...bloco.matchAll(/--([\w-]+):\s*(#[0-9a-f]{6})\b/gi)].map((m) => [m[1], m[2]]),
  );

const inicioDoClaro = css.indexOf("@media (prefers-color-scheme: light)");
const escuro = tokens(css.slice(0, inicioDoClaro));
const claro = { ...escuro, ...tokens(css.slice(inicioDoClaro, css.indexOf("* {", inicioDoClaro))) };

function luminancia(cor: string): number {
  const [r, g, b] = [1, 3, 5].map((i) => {
    const canal = parseInt(cor.slice(i, i + 2), 16) / 255;
    return canal <= 0.04045 ? canal / 12.92 : ((canal + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r! + 0.7152 * g! + 0.0722 * b!;
}

function razao(a: string, b: string): number {
  const [clara, funda] = [luminancia(a), luminancia(b)].sort((x, y) => y - x);
  return (clara! + 0.05) / (funda! + 0.05);
}

/** `[frente, fundo, mínimo]`: 4,5 para texto, 3 para borda de controle e foco. */
const PARES: [string, string, number][] = [
  ["texto", "fundo", 4.5],
  ["texto", "superficie", 4.5],
  ["texto-suave", "fundo", 4.5],
  ["texto-suave", "superficie", 4.5],
  ["sobre-destaque", "destaque", 4.5],
  ["alerta-texto", "alerta-fundo", 4.5],
  ["borda-controle", "fundo", 3],
  ["borda-controle", "superficie", 3],
  ["foco", "fundo", 3],
  ["foco", "superficie", 3],
];

describe.each([
  ["escuro", escuro],
  ["claro", claro],
])("contraste no tema %s", (_tema, cores) => {
  it.each(PARES)("%s sobre %s passa de %s:1", (frente, fundo, minimo) => {
    expect(cores[frente], frente).toBeDefined();
    expect(cores[fundo], fundo).toBeDefined();
    expect(razao(cores[frente]!, cores[fundo]!)).toBeGreaterThanOrEqual(minimo);
  });
});
