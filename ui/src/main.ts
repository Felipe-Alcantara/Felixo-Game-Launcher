import {
  abrirJogo,
  abrirPastaDeLogs,
  adicionarPastaAvulsa,
  atualizarBiblioteca,
  deixarDeIgnorar,
  escolherPasta,
  ignorarJogo,
  listarFontes,
  listarJogos,
  listarPastasAvulsas,
  listarPastasIgnoradas,
  mensagemDeAviso,
  mensagemDeErro,
  pastaDeLogs,
  removerPastaAvulsa,
  type Aviso,
  type Jogo,
  type Ordem,
} from "./api";
import { formatarTamanho } from "./format";
import {
  contagem,
  ehChave,
  escolherIdioma,
  nomeDaFonte,
  traduzir,
  type Chave,
  type Idioma,
} from "./i18n";

const CHAVE_IDIOMA = "idioma";
const ATRASO_DA_BUSCA_MS = 150;
const ESPERA_DA_CONFIRMACAO_MS = 5000;

let idioma: Idioma = escolherIdioma(localStorage.getItem(CHAVE_IDIOMA), navigator.language);
let ordem: Ordem = "nome";
let busca = "";
let jogos: Jogo[] = [];
let ocupado = false;
let avisos: Aviso[] = [];
let pastas: string[] = [];
let ignoradas: string[] = [];
let pastaAConfirmar: string | null = null;
let nomesDasFontes: ReadonlyMap<string, string> = new Map();
let temporizadorDaBusca: number | undefined;
let temporizadorDaConfirmacao: number | undefined;

function elemento<T extends HTMLElement>(id: string): T {
  const achado = document.getElementById(id);
  if (!achado) throw new Error(`O elemento #${id} não existe no HTML.`);
  return achado as T;
}

const t = (chave: Chave, valores?: Record<string, string | number>): string =>
  traduzir(idioma, chave, valores);

function mostrarStatus(mensagem: string): void {
  elemento("status").textContent = mensagem;
}

function aplicarTextos(): void {
  document.documentElement.lang = idioma;
  for (const alvo of document.querySelectorAll<HTMLElement>("[data-i18n]")) {
    const chave = alvo.dataset["i18n"];
    if (chave !== undefined && ehChave(chave)) alvo.textContent = t(chave);
  }
  elemento<HTMLSelectElement>("idioma").value = idioma;
}

function linhaDoJogo(jogo: Jogo): HTMLTableRowElement {
  const linha = document.createElement("tr");

  // Nome, loja e tamanho entram como texto (append de string), nunca como HTML: o nome vem do disco.
  const nome = document.createElement("td");
  nome.className = "nome";
  nome.append(jogo.nome);
  if (!jogo.disponivel) {
    const selo = document.createElement("span");
    selo.className = "selo";
    selo.textContent = t("indisponivel");
    nome.append(selo);
  }

  const fonte = document.createElement("td");
  fonte.className = "col-fonte";
  fonte.append(nomeDaFonte(idioma, jogo.fonte, nomesDasFontes));

  const tamanho = document.createElement("td");
  tamanho.className = "num";
  tamanho.append(formatarTamanho(jogo.tamanho_bytes, idioma));

  const acao = document.createElement("td");
  const botao = document.createElement("button");
  botao.type = "button";
  botao.textContent = t("jogar");
  botao.setAttribute("aria-label", t("jogar_rotulo", { nome: jogo.nome }));
  botao.disabled = !jogo.disponivel;
  botao.addEventListener("click", () => void abrir(jogo));
  const botoes = document.createElement("div");
  botoes.className = "acoes";
  botoes.append(botao);
  if (jogo.fonte === "avulsos") {
    const ignorar = document.createElement("button");
    ignorar.type = "button";
    ignorar.className = "ignorar";
    ignorar.textContent = t("ignorar");
    ignorar.setAttribute("aria-label", t("ignorar_rotulo", { nome: jogo.nome }));
    ignorar.addEventListener("click", () => void ignorarPasta(jogo));
    botoes.append(ignorar);
  }
  acao.append(botoes);

  linha.append(nome, fonte, tamanho, acao);
  return linha;
}

function renderizarJogos(): void {
  elemento("corpo").replaceChildren(...jogos.map(linhaDoJogo));
  const vazio = elemento("vazio");
  vazio.hidden = jogos.length > 0;
  vazio.textContent = busca.trim() ? t("vazio_busca") : t("vazio_inicial");
  elemento("tabela").hidden = jogos.length === 0;
  elemento("contagem").textContent = jogos.length > 0 ? contagem(idioma, jogos.length) : "";
}

function renderizarPastas(): void {
  elemento("pastas-vazio").hidden = pastas.length > 0;
  elemento("pastas-lista").replaceChildren(
    ...pastas.map((pasta) => {
      const item = document.createElement("li");
      // O caminho vem do usuário e entra como texto, nunca como HTML.
      const caminho = document.createElement("span");
      caminho.className = "caminho";
      caminho.append(pasta);

      const remover = document.createElement("button");
      remover.type = "button";
      const confirmando = pastaAConfirmar === pasta;
      remover.textContent = t(confirmando ? "pasta_confirmar" : "pasta_remover");
      remover.setAttribute("aria-label", t("pasta_remover_rotulo", { pasta }));
      remover.addEventListener("click", () => void removerPasta(pasta));

      item.append(caminho, remover);
      return item;
    }),
  );
}

function renderizarIgnoradas(): void {
  elemento("ignoradas").hidden = ignoradas.length === 0;
  elemento("ignoradas-lista").replaceChildren(
    ...ignoradas.map((pasta) => {
      const item = document.createElement("li");
      const caminho = document.createElement("span");
      caminho.className = "caminho";
      caminho.append(pasta);

      const voltar = document.createElement("button");
      voltar.type = "button";
      voltar.textContent = t("ignorada_voltar");
      voltar.setAttribute("aria-label", t("ignorada_voltar_rotulo", { pasta }));
      voltar.addEventListener("click", () => void voltarAMostrar(pasta));

      item.append(caminho, voltar);
      return item;
    }),
  );
}

/** Reversível pela lista de ignoradas, por isso não pede confirmação. */
async function ignorarPasta(jogo: Jogo): Promise<void> {
  try {
    await ignorarJogo(jogo.id);
    await carregarPastas();
    await carregar();
    mostrarStatus(t("ignorado", { nome: jogo.nome }));
  } catch (erro) {
    mostrarStatus(mensagemDeErro(erro, idioma));
  }
}

async function voltarAMostrar(pasta: string): Promise<void> {
  try {
    await deixarDeIgnorar(pasta);
    await carregarPastas();
    await atualizar();
  } catch (erro) {
    mostrarStatus(mensagemDeErro(erro, idioma));
  }
}

async function carregarPastas(): Promise<void> {
  try {
    [pastas, ignoradas] = await Promise.all([listarPastasAvulsas(), listarPastasIgnoradas()]);
    renderizarPastas();
    renderizarIgnoradas();
  } catch (erro) {
    mostrarStatus(mensagemDeErro(erro, idioma));
  }
}

async function adicionarPasta(caminho: string): Promise<void> {
  const limpo = caminho.trim();
  if (!limpo) return;
  try {
    const nova = await adicionarPastaAvulsa(limpo);
    elemento<HTMLInputElement>("pasta-caminho").value = "";
    await carregarPastas();
    if (nova) {
      await atualizar(t("pasta_adicionada"));
    } else {
      mostrarStatus(t("pasta_repetida"));
    }
  } catch (erro) {
    mostrarStatus(mensagemDeErro(erro, idioma));
  }
}

/** Remover tira jogos da biblioteca: o primeiro clique só pede confirmação, o segundo remove. */
async function removerPasta(pasta: string): Promise<void> {
  window.clearTimeout(temporizadorDaConfirmacao);
  if (pastaAConfirmar !== pasta) {
    pastaAConfirmar = pasta;
    renderizarPastas();
    temporizadorDaConfirmacao = window.setTimeout(() => {
      pastaAConfirmar = null;
      renderizarPastas();
    }, ESPERA_DA_CONFIRMACAO_MS);
    return;
  }
  pastaAConfirmar = null;
  try {
    const removidos = await removerPastaAvulsa(pasta);
    await carregarPastas();
    await carregar();
    mostrarStatus(t("pasta_removida", { n: removidos }));
  } catch (erro) {
    mostrarStatus(mensagemDeErro(erro, idioma));
  }
}

function renderizarAvisos(): void {
  const secao = elemento("avisos");
  secao.hidden = avisos.length === 0;
  elemento("avisos-lista").replaceChildren(
    ...avisos.map((aviso) => {
      const item = document.createElement("li");
      const origem = nomeDaFonte(idioma, aviso.fonte, nomesDasFontes);
      item.append(`${origem}: ${mensagemDeAviso(aviso, idioma)}`);
      return item;
    }),
  );
}

async function carregarPastaDeLogs(): Promise<void> {
  try {
    const pasta = await pastaDeLogs();
    elemento("rodape").hidden = pasta === null;
    elemento("logs-caminho").textContent = pasta ?? "";
  } catch {
    // Sem o caminho, o rodapé só não aparece.
  }
}

async function carregarFontes(): Promise<void> {
  try {
    nomesDasFontes = new Map((await listarFontes()).map((fonte) => [fonte.id, fonte.nome]));
  } catch {
    // Sem os nomes a tela ainda funciona: cada loja aparece pelo próprio id.
  }
}

async function carregar(): Promise<void> {
  try {
    jogos = await listarJogos(busca, ordem);
    renderizarJogos();
  } catch (erro) {
    mostrarStatus(mensagemDeErro(erro, idioma));
  }
}

async function atualizar(aviso?: string): Promise<void> {
  if (ocupado) return;
  ocupado = true;
  elemento<HTMLButtonElement>("atualizar").disabled = true;
  mostrarStatus(aviso ?? t("atualizando"));
  try {
    const resultado = await atualizarBiblioteca();
    avisos = resultado.avisos;
    renderizarAvisos();
    await carregar();
    mostrarStatus(
      t("resumo_atualizacao", {
        detectados: resultado.detectados,
        novos: resultado.novos,
        indisponiveis: resultado.indisponiveis,
      }),
    );
  } catch (erro) {
    mostrarStatus(mensagemDeErro(erro, idioma));
  } finally {
    ocupado = false;
    elemento<HTMLButtonElement>("atualizar").disabled = false;
  }
}

async function abrir(jogo: Jogo): Promise<void> {
  mostrarStatus(t("abrindo", { nome: jogo.nome }));
  try {
    await abrirJogo(jogo.id);
  } catch (erro) {
    mostrarStatus(mensagemDeErro(erro, idioma));
  }
}

function ligarEventos(): void {
  elemento("atualizar").addEventListener("click", () => void atualizar());
  elemento("logs-abrir").addEventListener("click", () => {
    void abrirPastaDeLogs().catch((erro: unknown) => mostrarStatus(mensagemDeErro(erro, idioma)));
  });
  elemento("pasta-form").addEventListener("submit", (evento) => {
    evento.preventDefault();
    void adicionarPasta(elemento<HTMLInputElement>("pasta-caminho").value);
  });
  elemento("pasta-procurar").addEventListener("click", () => {
    void escolherPasta()
      .then((escolhida) => {
        if (escolhida) elemento<HTMLInputElement>("pasta-caminho").value = escolhida;
      })
      .catch((erro: unknown) => mostrarStatus(mensagemDeErro(erro, idioma)));
  });
  elemento("filtros").addEventListener("submit", (evento) => evento.preventDefault());
  elemento<HTMLInputElement>("busca").addEventListener("input", (evento) => {
    busca = (evento.target as HTMLInputElement).value;
    window.clearTimeout(temporizadorDaBusca);
    temporizadorDaBusca = window.setTimeout(() => void carregar(), ATRASO_DA_BUSCA_MS);
  });
  elemento<HTMLSelectElement>("ordem").addEventListener("change", (evento) => {
    ordem = (evento.target as HTMLSelectElement).value as Ordem;
    void carregar();
  });
  elemento<HTMLSelectElement>("idioma").addEventListener("change", (evento) => {
    idioma = (evento.target as HTMLSelectElement).value as Idioma;
    localStorage.setItem(CHAVE_IDIOMA, idioma);
    aplicarTextos();
    renderizarJogos();
    renderizarPastas();
    renderizarIgnoradas();
    renderizarAvisos();
    mostrarStatus("");
  });
}

async function iniciar(): Promise<void> {
  aplicarTextos();
  ligarEventos();
  await Promise.all([carregarFontes(), carregarPastas(), carregarPastaDeLogs()]);
  await carregar(); // mostra a biblioteca guardada na hora
  await atualizar(); // e atualiza ao abrir, como decidido (decisão 7)
}

void iniciar();
