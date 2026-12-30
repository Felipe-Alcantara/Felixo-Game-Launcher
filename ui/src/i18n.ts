export type Idioma = "pt-BR" | "en";

export const IDIOMAS: readonly Idioma[] = ["pt-BR", "en"];

const ptBR = {
  titulo: "Felixo Game Launcher",
  idioma_rotulo: "Idioma",
  atualizar: "Atualizar",
  atualizando: "Atualizando a biblioteca…",
  busca_rotulo: "Buscar jogo",
  ordenar_rotulo: "Ordenar por",
  ordem_nome: "Nome",
  ordem_tamanho: "Tamanho (maior primeiro)",
  tabela_legenda: "Jogos instalados",
  col_jogo: "Jogo",
  col_fonte: "Loja",
  col_tamanho: "Tamanho",
  col_acao: "Ação",
  jogar: "Jogar",
  jogar_rotulo: "Jogar {nome}",
  indisponivel: "Indisponível",
  contagem_um: "1 jogo",
  contagem_varios: "{n} jogos",
  vazio_inicial: "Nenhum jogo na biblioteca ainda. Clique em Atualizar para procurar os jogos instalados.",
  vazio_busca: "Nenhum jogo encontrado para essa busca.",
  resumo_atualizacao:
    "Biblioteca atualizada: {detectados} detectados, {novos} novos, {indisponiveis} indisponíveis.",
  avisos_titulo: "Avisos da última atualização",
  aviso_biblioteca_indisponivel: "Biblioteca indisponível: {caminho} (disco desconectado?)",
  aviso_pasta_indisponivel: "Pasta de jogos indisponível: {caminho} (disco desconectado?)",
  aviso_leitura_falhou: "Não consegui ler {arquivo}: {motivo}",
  aviso_arquivo_invalido: "{arquivo}: arquivo fora do formato esperado.",
  aviso_campos_ausentes: "{arquivo}: faltam dados obrigatórios do jogo.",
  aviso_id_invalido: "{arquivo}: identificador de jogo inválido.",
  aviso_pasta_suspeita: "{arquivo}: a pasta de instalação declarada foi recusada.",
  aviso_falha_inesperada: "Falha inesperada ao procurar jogos.",
  abrindo: "Abrindo {nome}…",
  erro_generico: "Algo deu errado: {detalhe}",
  erro_jogo_indisponivel: "Este jogo está indisponível agora (disco desconectado ou jogo removido).",
  erro_jogo_nao_encontrado: "Jogo não encontrado na biblioteca.",
  erro_fora_do_tauri: "Esta tela só funciona dentro do aplicativo.",
  erro_pasta_invalida: "Pasta inválida: {detalhe}",
  erro_biblioteca: "Não foi possível ler ou gravar a biblioteca.",
  erro_entrada_muito_longa: "O texto digitado é longo demais.",
  erro_abrir: "Não foi possível abrir o jogo: {detalhe}",
  erro_sem_launcher: "Não há um launcher para abrir este jogo, nem um programa conhecido na pasta dele.",
  erro_executavel_ausente: "O programa do jogo não existe mais: {detalhe}",
  erro_executavel_fora_da_pasta: "O programa fica fora da pasta do jogo e não foi aberto: {detalhe}",
  erro_sem_permissao: "Sem permissão para abrir o programa do jogo.",
  erro_bloqueado_pelo_sistema:
    "O antivírus ou uma política do sistema bloqueou o programa do jogo.",
  fonte_avulsos: "Jogos avulsos",
  pastas_titulo: "Pastas de jogos avulsos",
  pastas_ajuda:
    "Jogos instalados à mão, sem loja, são procurados nestas pastas. Cada subpasta com um programa de jogo vira um jogo da biblioteca. Remover uma pasta tira os jogos dela da biblioteca; nada é apagado do disco.",
  pastas_vazio: "Nenhuma pasta adicionada ainda.",
  pasta_rotulo: "Caminho da pasta",
  pasta_procurar: "Procurar…",
  pasta_adicionar: "Adicionar pasta",
  pasta_remover: "Remover",
  pasta_remover_rotulo: "Remover a pasta {pasta}",
  pasta_confirmar: "Confirmar remoção",
  pasta_adicionada: "Pasta adicionada. Procurando jogos…",
  pasta_repetida: "Esta pasta já estava na lista.",
  pasta_removida: "Pasta removida. Jogos que saíram da biblioteca: {n}. Nada foi apagado do disco.",
  logs_rotulo: "Registros do aplicativo:",
  logs_abrir: "Abrir pasta de logs",
  ignorar: "Ignorar",
  ignorar_rotulo: "Ignorar a pasta de {nome}",
  ignorado:
    "{nome} saiu da biblioteca e não volta. Para desfazer, abra “Pastas de jogos avulsos”. Nada foi apagado do disco.",
  ignoradas_titulo: "Pastas ignoradas",
  ignorada_voltar: "Voltar a mostrar",
  ignorada_voltar_rotulo: "Voltar a mostrar a pasta {pasta}",
} as const;

export type Chave = keyof typeof ptBR;

export const CHAVES = Object.keys(ptBR) as Chave[];

// `Record<Chave, string>` faz o compilador exigir toda chave nos dois idiomas.
const en: Record<Chave, string> = {
  titulo: "Felixo Game Launcher",
  idioma_rotulo: "Language",
  atualizar: "Refresh",
  atualizando: "Refreshing the library…",
  busca_rotulo: "Search games",
  ordenar_rotulo: "Sort by",
  ordem_nome: "Name",
  ordem_tamanho: "Size (largest first)",
  tabela_legenda: "Installed games",
  col_jogo: "Game",
  col_fonte: "Store",
  col_tamanho: "Size",
  col_acao: "Action",
  jogar: "Play",
  jogar_rotulo: "Play {nome}",
  indisponivel: "Unavailable",
  contagem_um: "1 game",
  contagem_varios: "{n} games",
  vazio_inicial: "No games in the library yet. Click Refresh to look for installed games.",
  vazio_busca: "No games match this search.",
  resumo_atualizacao:
    "Library refreshed: {detectados} detected, {novos} new, {indisponiveis} unavailable.",
  avisos_titulo: "Warnings from the last refresh",
  aviso_biblioteca_indisponivel: "Library unavailable: {caminho} (disconnected drive?)",
  aviso_pasta_indisponivel: "Game folder unavailable: {caminho} (disconnected drive?)",
  aviso_leitura_falhou: "Could not read {arquivo}: {motivo}",
  aviso_arquivo_invalido: "{arquivo}: the file is not in the expected format.",
  aviso_campos_ausentes: "{arquivo}: required game data is missing.",
  aviso_id_invalido: "{arquivo}: invalid game identifier.",
  aviso_pasta_suspeita: "{arquivo}: the declared install folder was rejected.",
  aviso_falha_inesperada: "Unexpected failure while looking for games.",
  abrindo: "Opening {nome}…",
  erro_generico: "Something went wrong: {detalhe}",
  erro_jogo_indisponivel: "This game is unavailable right now (disconnected drive or removed game).",
  erro_jogo_nao_encontrado: "Game not found in the library.",
  erro_fora_do_tauri: "This screen only works inside the application.",
  erro_pasta_invalida: "Invalid folder: {detalhe}",
  erro_biblioteca: "Could not read or save the library.",
  erro_entrada_muito_longa: "The text is too long.",
  erro_abrir: "Could not open the game: {detalhe}",
  erro_sem_launcher: "There is no launcher for this game, nor a known program in its folder.",
  erro_executavel_ausente: "The game program no longer exists: {detalhe}",
  erro_executavel_fora_da_pasta: "The program is outside the game folder and was not opened: {detalhe}",
  erro_sem_permissao: "No permission to run the game program.",
  erro_bloqueado_pelo_sistema: "Antivirus software or a system policy blocked the game program.",
  fonte_avulsos: "Standalone games",
  pastas_titulo: "Standalone game folders",
  pastas_ajuda:
    "Games installed by hand, without a store, are searched for in these folders. Each subfolder with a game program becomes a library game. Removing a folder takes its games out of the library; nothing is deleted from disk.",
  pastas_vazio: "No folders added yet.",
  pasta_rotulo: "Folder path",
  pasta_procurar: "Browse…",
  pasta_adicionar: "Add folder",
  pasta_remover: "Remove",
  pasta_remover_rotulo: "Remove the folder {pasta}",
  pasta_confirmar: "Confirm removal",
  pasta_adicionada: "Folder added. Looking for games…",
  pasta_repetida: "This folder was already in the list.",
  pasta_removida: "Folder removed. Games that left the library: {n}. Nothing was deleted from disk.",
  logs_rotulo: "Application logs:",
  logs_abrir: "Open log folder",
  ignorar: "Ignore",
  ignorar_rotulo: "Ignore the folder of {nome}",
  ignorado:
    "{nome} left the library and will not come back. To undo, open “Standalone game folders”. Nothing was deleted from disk.",
  ignoradas_titulo: "Ignored folders",
  ignorada_voltar: "Show again",
  ignorada_voltar_rotulo: "Show the folder {pasta} again",
};

const textos: Record<Idioma, Record<Chave, string>> = { "pt-BR": ptBR, en };

export function ehChave(valor: string): valor is Chave {
  return Object.hasOwn(ptBR, valor); // `in` aceitaria "toString" e outras propriedades herdadas
}

export function traduzir(
  idioma: Idioma,
  chave: Chave,
  valores: Record<string, string | number> = {},
): string {
  return textos[idioma][chave].replace(/\{(\w+)\}/g, (_inteiro, nome: string) =>
    String(valores[nome] ?? `{${nome}}`),
  );
}

export function contagem(idioma: Idioma, quantidade: number): string {
  return traduzir(idioma, quantidade === 1 ? "contagem_um" : "contagem_varios", {
    n: quantidade,
  });
}

/**
 * O nome de uma fonte para mostrar: o texto traduzido quando a fonte é genérica (`fonte_<id>`
 * em `i18n`), senão o nome que o núcleo informa (Steam, GOG...), senão o próprio id.
 */
export function nomeDaFonte(
  idioma: Idioma,
  id: string,
  nomesDoNucleo: ReadonlyMap<string, string>,
): string {
  const chave = `fonte_${id}`;
  if (ehChave(chave)) return traduzir(idioma, chave);
  return nomesDoNucleo.get(id) ?? id;
}

/** Escolha salva > idioma do sistema (português ou inglês) > inglês. */
export function escolherIdioma(salvo: string | null, doSistema: string): Idioma {
  if (salvo === "pt-BR" || salvo === "en") return salvo;
  return doSistema.toLowerCase().startsWith("pt") ? "pt-BR" : "en";
}
