// Abre o aplicativo empacotado com uma Steam de mentira e confere a janela por depuração remota
// do WebView2 (Chrome DevTools Protocol). Só Windows: é onde o WebView oferece essa porta.
//
//   node scripts/release/conferir_binario.mjs <caminho do felixo-game-launcher.exe>
//
// Nada do computador é alterado: a biblioteca e a Steam ficam numa pasta temporária.
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

const PORTA = 9333;
const PRAZO_MS = 60_000;
const JOGOS = ["Jogo de Conferencia Um", "Jogo de Conferencia Dois"];

const espera = (ms) => new Promise((resolver) => setTimeout(resolver, ms));

/** Uma Steam mínima: uma biblioteca com dois jogos instalados (`StateFlags` 4). */
function criarSteamDeMentira(raiz) {
  const apps = join(raiz, "steamapps");
  JOGOS.forEach((nome, indice) => {
    mkdirSync(join(apps, "common", nome), { recursive: true });
    const id = 900100 + indice;
    writeFileSync(
      join(apps, `appmanifest_${id}.acf`),
      `"AppState"\n{\n\t"appid"\t"${id}"\n\t"name"\t"${nome}"\n\t"StateFlags"\t"4"\n\t"installdir"\t"${nome}"\n}\n`,
    );
  });
}

/** Devolve o primeiro alvo de página da depuração remota, ou `null` enquanto não houver. */
async function paginaDaJanela() {
  try {
    const alvos = await (await fetch(`http://127.0.0.1:${PORTA}/json`)).json();
    return alvos.find((alvo) => alvo.type === "page") ?? null;
  } catch {
    return null; // o aplicativo ainda está subindo
  }
}

/** Conecta à página e devolve `chamar(metodo, parametros)` e os erros de console que chegarem. */
async function conectar(url) {
  const socket = new WebSocket(url);
  await new Promise((resolver, rejeitar) => {
    socket.addEventListener("open", resolver);
    socket.addEventListener("error", () => rejeitar(new Error("não conectou à depuração remota")));
  });
  const erros = [];
  const pendentes = new Map();
  let proximo = 0;
  socket.addEventListener("message", ({ data }) => {
    const mensagem = JSON.parse(data);
    if (mensagem.method === "Runtime.exceptionThrown") {
      erros.push(mensagem.params.exceptionDetails.text);
    } else if (mensagem.method === "Runtime.consoleAPICalled" && mensagem.params.type === "error") {
      erros.push(mensagem.params.args.map((a) => a.value ?? a.description).join(" "));
    } else if (mensagem.method === "Log.entryAdded" && mensagem.params.entry.level === "error") {
      erros.push(mensagem.params.entry.text);
    }
    pendentes.get(mensagem.id)?.(mensagem);
  });
  const chamar = (method, params = {}) =>
    new Promise((resolver) => {
      const id = ++proximo;
      pendentes.set(id, resolver);
      socket.send(JSON.stringify({ id, method, params }));
    });
  return { chamar, erros, fechar: () => socket.close() };
}

const LER_JANELA = `JSON.stringify({
  endereco: location.href,
  jogos: [...document.querySelectorAll("#corpo td.nome")].map((td) => td.firstChild?.textContent ?? ""),
  status: document.getElementById("status")?.textContent ?? "",
})`;

async function conferir(executavel, pasta) {
  const steam = join(pasta, "steam");
  criarSteamDeMentira(steam);
  const app = spawn(executavel, [], {
    stdio: "ignore",
    env: {
      ...process.env,
      FELIXO_STEAM_DIR: steam,
      FELIXO_GAME_LAUNCHER_DADOS: join(pasta, "dados"),
      WEBVIEW2_USER_DATA_FOLDER: join(pasta, "webview"),
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORTA}`,
    },
  });
  let falhaAoIniciar = null;
  app.on("error", (erro) => (falhaAoIniciar = erro.message));
  try {
    const limite = Date.now() + PRAZO_MS;
    let pagina = null;
    while (!pagina) {
      if (falhaAoIniciar) throw new Error(`o executável não iniciou: ${falhaAoIniciar}`);
      if (app.exitCode !== null) throw new Error(`o aplicativo saiu com código ${app.exitCode}`);
      if (Date.now() > limite) throw new Error("a janela não apareceu no prazo");
      await espera(500);
      pagina = await paginaDaJanela();
    }
    const { chamar, erros, fechar } = await conectar(pagina.webSocketDebuggerUrl);
    await chamar("Runtime.enable"); // reenvia o que já foi escrito no console
    await chamar("Log.enable");
    let janela = { jogos: [] };
    while (!JOGOS.every((nome) => janela.jogos.includes(nome))) {
      if (Date.now() > limite) {
        throw new Error(`a lista não trouxe os jogos de mentira: ${JSON.stringify(janela)}`);
      }
      await espera(500);
      const resposta = await chamar("Runtime.evaluate", { expression: LER_JANELA });
      janela = JSON.parse(resposta.result?.result?.value ?? '{"jogos":[]}');
    }
    fechar();
    if (janela.endereco.includes("localhost:1420")) {
      throw new Error("o aplicativo está carregando o servidor de desenvolvimento");
    }
    if (erros.length > 0) throw new Error(`erros no console: ${erros.join(" | ")}`);
    console.log(`Conferido: ${janela.endereco}, ${janela.jogos.length} jogos, console sem erro.`);
  } finally {
    app.kill();
    await espera(2000); // o WebView2 solta os arquivos da pasta temporária
  }
}

const executavel = process.argv[2] && resolve(process.argv[2]);
if (!executavel || !existsSync(executavel)) {
  console.error("Uso: node scripts/release/conferir_binario.mjs <executável>");
  process.exit(2);
}
const pasta = mkdtempSync(join(tmpdir(), "fgl-conferencia-"));
try {
  await conferir(executavel, pasta);
} catch (erro) {
  console.error(`Falhou: ${erro.message}`);
  process.exitCode = 1;
} finally {
  try {
    rmSync(pasta, { recursive: true, force: true, maxRetries: 5, retryDelay: 500 });
  } catch {
    console.warn(`A pasta temporária ficou em ${pasta}`);
  }
}
