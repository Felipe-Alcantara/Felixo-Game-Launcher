import { ehChave, traduzir, type Idioma } from "./i18n";

export type Ordem = "nome" | "tamanho_decrescente";

/** Espelha `felixo_biblioteca::Jogo`. */
export interface Jogo {
  id: number;
  fonte: string;
  id_externo: string;
  nome: string;
  pasta: string | null;
  executavel: string | null;
  tamanho_bytes: number | null;
  disponivel: boolean;
  visto_em: number;
}

/** Espelha o resultado de `atualizar_biblioteca` no shell Tauri. */
export interface Atualizacao {
  detectados: number;
  novos: number;
  atualizados: number;
  indisponiveis: number;
  avisos: Aviso[];
}

/** Espelha `felixo_ipc::AvisoDaFonte`: o código do problema e os dados da ocorrência. */
export interface Aviso {
  fonte: string;
  codigo: string;
  caminho?: string;
  arquivo?: string;
  motivo?: string;
}

/** Uma fonte de jogos (loja ou launcher), como o núcleo a conhece. */
export interface InfoDaFonte {
  id: string;
  nome: string;
}

function dentroDoTauri(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

async function chamar<T>(comando: string, args?: Record<string, unknown>): Promise<T> {
  if (dentroDoTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<T>(comando, args);
  }
  if (import.meta.env.DEV) {
    // Só em desenvolvimento no navegador; o build de produção descarta este ramo.
    const { simular } = await import("./simulacao");
    return simular<T>(comando, args);
  }
  throw { codigo: "fora_do_tauri" };
}

export function listarJogos(busca: string, ordem: Ordem): Promise<Jogo[]> {
  return chamar<Jogo[]>("listar_jogos", { busca, ordem });
}

export function atualizarBiblioteca(): Promise<Atualizacao> {
  return chamar<Atualizacao>("atualizar_biblioteca");
}

export function abrirJogo(id: number): Promise<void> {
  return chamar<void>("abrir_jogo", { id });
}

export function listarFontes(): Promise<InfoDaFonte[]> {
  return chamar<InfoDaFonte[]>("listar_fontes_do_aplicativo");
}

export function listarPastasAvulsas(): Promise<string[]> {
  return chamar<string[]>("listar_pastas_avulsas");
}

/** Devolve `false` se a pasta já estava na lista. */
export function adicionarPastaAvulsa(pasta: string): Promise<boolean> {
  return chamar<boolean>("adicionar_pasta_avulsa", { pasta });
}

/** Devolve quantos jogos saíram da biblioteca (nada é apagado do disco). */
export function removerPastaAvulsa(pasta: string): Promise<number> {
  return chamar<number>("remover_pasta_avulsa", { pasta });
}

/** Tira um jogo avulso achado por engano; a pasta dele não volta até `deixarDeIgnorar`. */
export function ignorarJogo(id: number): Promise<void> {
  return chamar<void>("ignorar_jogo", { id });
}

export function listarPastasIgnoradas(): Promise<string[]> {
  return chamar<string[]>("listar_pastas_ignoradas");
}

export function deixarDeIgnorar(pasta: string): Promise<boolean> {
  return chamar<boolean>("deixar_de_ignorar", { pasta });
}

/** `null` se o registro não está ligado. */
export function pastaDeLogs(): Promise<string | null> {
  return chamar<string | null>("pasta_de_logs");
}

export function abrirPastaDeLogs(): Promise<void> {
  return chamar<void>("abrir_pasta_de_logs");
}

/** Abre o seletor de pasta do sistema. `null` se foi cancelado ou se não há seletor (navegador). */
export async function escolherPasta(): Promise<string | null> {
  if (!dentroDoTauri()) return null;
  const { open } = await import("@tauri-apps/plugin-dialog");
  const escolhida = await open({ directory: true, multiple: false });
  return typeof escolhida === "string" ? escolhida : null;
}

/** A frase de um aviso da detecção no idioma da tela, sem o nome da fonte. */
export function mensagemDeAviso(aviso: Aviso, idioma: Idioma): string {
  const chave = `aviso_${aviso.codigo}`;
  const { caminho = "", arquivo = "", motivo = "" } = aviso;
  return ehChave(chave)
    ? traduzir(idioma, chave, { caminho, arquivo, motivo })
    : traduzir(idioma, "erro_generico", { detalhe: aviso.codigo });
}

function lerErro(erro: unknown): { codigo: string; detalhe: string } {
  if (typeof erro === "object" && erro !== null) {
    const { codigo, detalhe } = erro as { codigo?: unknown; detalhe?: unknown };
    if (typeof codigo === "string") {
      return { codigo, detalhe: typeof detalhe === "string" ? detalhe : "" };
    }
    if (erro instanceof Error) return { codigo: "", detalhe: erro.message };
  }
  return { codigo: "", detalhe: String(erro) };
}

/** Traduz um erro do shell (`{ codigo, detalhe }`) para uma frase no idioma da tela. */
export function mensagemDeErro(erro: unknown, idioma: Idioma): string {
  const { codigo, detalhe } = lerErro(erro);
  switch (codigo) {
    case "jogo_indisponivel":
      return traduzir(idioma, "erro_jogo_indisponivel");
    case "jogo_nao_encontrado":
      return traduzir(idioma, "erro_jogo_nao_encontrado");
    case "fora_do_tauri":
      return traduzir(idioma, "erro_fora_do_tauri");
    case "entrada_muito_longa":
      return traduzir(idioma, "erro_entrada_muito_longa");
    case "sem_launcher":
      return traduzir(idioma, "erro_sem_launcher");
    case "sem_permissao":
      return traduzir(idioma, "erro_sem_permissao");
    case "bloqueado_pelo_sistema":
      return traduzir(idioma, "erro_bloqueado_pelo_sistema");
    case "abrir":
      return traduzir(idioma, "erro_abrir", { detalhe });
    case "executavel_ausente":
      return traduzir(idioma, "erro_executavel_ausente", { detalhe });
    case "executavel_fora_da_pasta":
      return traduzir(idioma, "erro_executavel_fora_da_pasta", { detalhe });
    case "pasta_invalida":
      return traduzir(idioma, "erro_pasta_invalida", { detalhe });
    case "biblioteca":
      // O núcleo não manda o detalhe do banco; um que venha ainda aparece.
      return detalhe
        ? traduzir(idioma, "erro_generico", { detalhe })
        : traduzir(idioma, "erro_biblioteca");
    default:
      return traduzir(idioma, "erro_generico", { detalhe: detalhe || codigo || "?" });
  }
}
