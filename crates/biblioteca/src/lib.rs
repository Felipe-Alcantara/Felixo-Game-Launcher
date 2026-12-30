//! Biblioteca local de jogos em SQLite.
//!
//! Regra central: um jogo que some da detecção (disco desconectado, loja desinstalada)
//! fica **indisponível**, mas nunca é removido sozinho. Só o usuário decide apagar.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use felixo_fontes::pasta_de_jogo::{chave_da_pasta, esta_dentro};
use felixo_fontes::{
    abrir_executavel, exigir_dentro_da_pasta, Configuracao, ErroFonte, Fonte, JogoDetectado,
};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

/// Versão do esquema que este código sabe usar. Bancos mais novos são recusados.
const VERSAO_ATUAL: i64 = 4;

const COLUNAS: &str =
    "id, fonte, id_externo, nome, pasta, executavel, tamanho_bytes, disponivel, visto_em";

#[derive(Debug, thiserror::Error)]
pub enum ErroBiblioteca {
    #[error("erro no banco de dados: {0}")]
    Banco(#[from] rusqlite::Error),

    #[error("não foi possível preparar a pasta da biblioteca: {0}")]
    Pasta(#[from] std::io::Error),

    #[error(
        "a biblioteca foi criada por uma versão mais nova do aplicativo (esquema {0}); \
         atualize o aplicativo para abri-la"
    )]
    VersaoFutura(i64),

    #[error("o jogo {jogo:?} é da fonte {encontrada:?}, não de {esperada:?}")]
    FonteDiferente {
        esperada: String,
        encontrada: String,
        jogo: String,
    },

    #[error("jogo não encontrado na biblioteca")]
    JogoNaoEncontrado,

    #[error("o jogo está indisponível agora (disco desconectado ou jogo removido)")]
    JogoIndisponivel,

    #[error("nenhuma fonte conhece {0:?}")]
    FonteDesconhecida(String),

    #[error("pasta inválida: {0}")]
    PastaInvalida(String),

    #[error(transparent)]
    Fonte(#[from] ErroFonte),
}

/// Um jogo já guardado na biblioteca.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Jogo {
    pub id: i64,
    pub fonte: String,
    pub id_externo: String,
    pub nome: String,
    pub pasta: Option<String>,
    /// Plano B da abertura híbrida: usado quando a fonte não tem launcher para abrir o jogo.
    pub executavel: Option<String>,
    pub tamanho_bytes: Option<u64>,
    pub disponivel: bool,
    /// Instante (segundos Unix) da última vez em que a detecção o encontrou.
    pub visto_em: i64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ordem {
    #[default]
    Nome,
    TamanhoDecrescente,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Filtro {
    pub busca: Option<String>,
    pub ordem: Ordem,
}

/// O que uma sincronização mudou.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Resumo {
    pub novos: usize,
    pub atualizados: usize,
    /// Jogos da fonte que estão indisponíveis depois da sincronização (inclui os que sumiram).
    pub indisponiveis: usize,
}

pub struct Biblioteca {
    conexao: Connection,
}

impl Biblioteca {
    /// Abre (ou cria) a biblioteca no arquivo indicado.
    pub fn abrir(caminho: &Path) -> Result<Self, ErroBiblioteca> {
        if let Some(pasta) = caminho.parent() {
            fs::create_dir_all(pasta)?;
        }
        Self::preparar(Connection::open(caminho)?, true)
    }

    /// Biblioteca descartável, para testes.
    pub fn em_memoria() -> Result<Self, ErroBiblioteca> {
        Self::preparar(Connection::open_in_memory()?, false)
    }

    fn preparar(conexao: Connection, em_arquivo: bool) -> Result<Self, ErroBiblioteca> {
        // A varredura e o observador gravam ao mesmo tempo: WAL e espera em vez de "database is locked".
        conexao.busy_timeout(Duration::from_secs(5))?;
        if em_arquivo {
            conexao.query_row("PRAGMA journal_mode = WAL", [], |_| Ok(()))?;
        }
        migrar(&conexao)?;
        Ok(Self { conexao })
    }

    /// Reconcilia a biblioteca com o que uma fonte acabou de detectar, numa transação só.
    ///
    /// Jogos detectados são criados ou atualizados e ficam com a disponibilidade informada
    /// pela fonte; jogos da fonte que não vieram na detecção ficam indisponíveis.
    pub fn sincronizar(
        &mut self,
        fonte: &str,
        detectados: &[JogoDetectado],
        agora: i64,
    ) -> Result<Resumo, ErroBiblioteca> {
        if let Some(estranho) = detectados.iter().find(|jogo| jogo.fonte != fonte) {
            return Err(ErroBiblioteca::FonteDiferente {
                esperada: fonte.to_owned(),
                encontrada: estranho.fonte.clone(),
                jogo: estranho.nome.clone(),
            });
        }

        // Pasta que o usuário mandou ignorar não volta. O filtro é aqui, e não na fonte, para
        // valer também para uma detecção que já estava em andamento quando ele pediu.
        let ignoradas = if fonte == "avulsos" {
            self.pastas_ignoradas()?
        } else {
            Vec::new()
        };
        let detectados = detectados.iter().filter(|jogo| {
            !jogo.pasta.as_deref().is_some_and(|pasta| {
                ignoradas
                    .iter()
                    .any(|ignorada| esta_dentro(pasta, ignorada))
            })
        });

        let transacao = self.conexao.transaction()?;
        let existentes: HashSet<String> = transacao
            .prepare("SELECT id_externo FROM jogos WHERE fonte = ?1")?
            .query_map([fonte], |linha| linha.get(0))?
            .collect::<Result<_, _>>()?;
        transacao.execute("UPDATE jogos SET disponivel = 0 WHERE fonte = ?1", [fonte])?;

        let mut resumo = Resumo::default();
        {
            let mut gravar = transacao.prepare(
                "INSERT INTO jogos
                   (fonte, id_externo, nome, pasta, executavel, tamanho_bytes, disponivel, visto_em)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT (fonte, id_externo) DO UPDATE SET
                   nome = excluded.nome, pasta = excluded.pasta,
                   executavel = excluded.executavel,
                   tamanho_bytes = excluded.tamanho_bytes,
                   disponivel = excluded.disponivel, visto_em = excluded.visto_em",
            )?;
            for jogo in detectados {
                let pasta = texto_do_caminho(jogo.pasta.as_ref());
                let executavel = texto_do_caminho(jogo.executavel.as_ref());
                let tamanho = jogo.tamanho_bytes.and_then(|b| i64::try_from(b).ok());
                gravar.execute(params![
                    fonte,
                    jogo.id_externo,
                    jogo.nome,
                    pasta,
                    executavel,
                    tamanho,
                    jogo.disponivel,
                    agora
                ])?;
                if existentes.contains(&jogo.id_externo) {
                    resumo.atualizados += 1;
                } else {
                    resumo.novos += 1;
                }
            }
        }
        let indisponiveis: i64 = transacao.query_row(
            "SELECT COUNT(*) FROM jogos WHERE fonte = ?1 AND disponivel = 0",
            [fonte],
            |linha| linha.get(0),
        )?;
        resumo.indisponiveis = usize::try_from(indisponiveis).unwrap_or(0);
        transacao.commit()?;
        Ok(resumo)
    }

    pub fn listar(&self, filtro: &Filtro) -> Result<Vec<Jogo>, ErroBiblioteca> {
        let padrao = filtro
            .busca
            .as_deref()
            .map(str::trim)
            .filter(|busca| !busca.is_empty())
            .map(padrao_like);
        // O ORDER BY vem de um enum, nunca de texto do usuário.
        let ordem = match filtro.ordem {
            Ordem::Nome => "nome COLLATE NOCASE, id",
            Ordem::TamanhoDecrescente => {
                "tamanho_bytes IS NULL, tamanho_bytes DESC, nome COLLATE NOCASE, id"
            }
        };
        let sql = format!(
            "SELECT {COLUNAS} FROM jogos \
             WHERE (?1 IS NULL OR nome LIKE ?1 ESCAPE '\\') ORDER BY {ordem}"
        );
        let mut consulta = self.conexao.prepare(&sql)?;
        let jogos = consulta
            .query_map([padrao], ler_jogo)?
            .collect::<Result<_, _>>()?;
        Ok(jogos)
    }

    pub fn obter(&self, id: i64) -> Result<Option<Jogo>, ErroBiblioteca> {
        let sql = format!("SELECT {COLUNAS} FROM jogos WHERE id = ?1");
        Ok(self.conexao.query_row(&sql, [id], ler_jogo).optional()?)
    }

    /// Abre um jogo da biblioteca pelo launcher da fonte de onde ele veio.
    ///
    /// Jogo indisponível não abre: o launcher original tentaria reinstalá-lo ou falharia de
    /// forma confusa, e quem decide o que fazer com um disco ausente é o usuário.
    ///
    /// A abertura é híbrida (decisão 3): primeiro pelo launcher da fonte, que mantém login e
    /// anti-cheat; se a fonte não tem launcher ou ele não abre e o jogo tem executável, abre por
    /// ele, desde que fique dentro da pasta do jogo. Um identificador inválido nunca cai no plano B: é defeito dos dados, não do launcher.
    pub fn abrir_jogo(&self, id: i64, fontes: &[Box<dyn Fonte>]) -> Result<(), ErroBiblioteca> {
        let jogo = self.obter(id)?.ok_or(ErroBiblioteca::JogoNaoEncontrado)?;
        if !jogo.disponivel {
            return Err(ErroBiblioteca::JogoIndisponivel);
        }
        let fonte = fontes
            .iter()
            .find(|fonte| fonte.id() == jogo.fonte)
            .ok_or_else(|| ErroBiblioteca::FonteDesconhecida(jogo.fonte.clone()))?;
        match fonte.abrir(&jogo.id_externo) {
            Ok(()) => Ok(()),
            Err(erro @ ErroFonte::IdInvalido(_)) => Err(erro.into()),
            Err(erro) => match jogo.executavel.as_deref() {
                Some(executavel) => {
                    let pasta = jogo.pasta.as_deref().map(Path::new);
                    exigir_dentro_da_pasta(Path::new(executavel), pasta)?;
                    Ok(abrir_executavel(Path::new(executavel), pasta, &[])?)
                }
                None => Err(erro.into()),
            },
        }
    }
}

/// Configuração do usuário e ajustes do aplicativo.
impl Biblioteca {
    /// Tudo o que as fontes precisam saber do usuário para detectar jogos.
    pub fn configuracao(&self) -> Result<Configuracao, ErroBiblioteca> {
        Ok(Configuracao {
            pastas_avulsas: self.pastas_avulsas()?,
        })
    }

    /// As pastas de jogos avulsos, na ordem em que foram adicionadas.
    pub fn pastas_avulsas(&self) -> Result<Vec<PathBuf>, ErroBiblioteca> {
        let pastas = self
            .conexao
            .prepare("SELECT caminho FROM pastas_avulsas ORDER BY id")?
            .query_map([], |linha| linha.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(pastas.into_iter().map(PathBuf::from).collect())
    }

    /// Guarda uma pasta onde o usuário mantém jogos. Devolve `false` se ela já estava na lista.
    ///
    /// Só aceita pasta que existe agora e que não é a raiz de um disco: procurar jogos num disco
    /// inteiro é a varredura completa, que tem tela própria e mostra o andamento.
    pub fn adicionar_pasta_avulsa(&mut self, pasta: &Path) -> Result<bool, ErroBiblioteca> {
        let pasta = std::path::absolute(pasta)
            .map_err(|erro| ErroBiblioteca::PastaInvalida(erro.to_string()))?;
        if !pasta.is_dir() {
            return Err(ErroBiblioteca::PastaInvalida(format!(
                "{} não é uma pasta que existe",
                pasta.display()
            )));
        }
        if pasta.parent().is_none() {
            return Err(ErroBiblioteca::PastaInvalida(format!(
                "{} é a raiz de um disco; escolha a pasta que guarda os jogos",
                pasta.display()
            )));
        }
        let chave = chave_da_pasta(&pasta);
        if self
            .pastas_avulsas()?
            .iter()
            .any(|existente| chave_da_pasta(existente) == chave)
        {
            return Ok(false);
        }
        // shortcut: caminho não-UTF-8 é gravado com perda; tratar quando surgir um caso real.
        self.conexao.execute(
            "INSERT INTO pastas_avulsas (caminho) VALUES (?1)",
            [pasta.to_string_lossy().as_ref()],
        )?;
        Ok(true)
    }

    /// Tira uma pasta da lista e, com ela, os jogos avulsos que só estavam na biblioteca por
    /// causa dela. É decisão explícita do usuário, ao contrário do desaparecimento de um disco,
    /// que só deixa o jogo indisponível. Nada é apagado do disco. Devolve quantos jogos saíram.
    pub fn remover_pasta_avulsa(&mut self, pasta: &Path) -> Result<usize, ErroBiblioteca> {
        let pasta = std::path::absolute(pasta)
            .map_err(|erro| ErroBiblioteca::PastaInvalida(erro.to_string()))?;
        let chave = chave_da_pasta(&pasta);
        let restantes: Vec<PathBuf> = self
            .pastas_avulsas()?
            .into_iter()
            .filter(|existente| chave_da_pasta(existente) != chave)
            .collect();

        let transacao = self.conexao.transaction()?;
        transacao.execute(
            "DELETE FROM pastas_avulsas WHERE caminho = ?1",
            [pasta.to_string_lossy().as_ref()],
        )?;
        // A chave de comparação ignora caixa e tipo de barra; o texto guardado pode diferir.
        for existente in transacao
            .prepare("SELECT caminho FROM pastas_avulsas")?
            .query_map([], |linha| linha.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?
        {
            if chave_da_pasta(Path::new(&existente)) == chave {
                transacao.execute("DELETE FROM pastas_avulsas WHERE caminho = ?1", [existente])?;
            }
        }
        let jogos: Vec<(i64, Option<String>)> = transacao
            .prepare("SELECT id, pasta FROM jogos WHERE fonte = 'avulsos'")?
            .query_map([], |linha| Ok((linha.get(0)?, linha.get(1)?)))?
            .collect::<Result<_, _>>()?;
        let mut removidos = 0;
        for (id, pasta_do_jogo) in jogos {
            let Some(pasta_do_jogo) = pasta_do_jogo.map(PathBuf::from) else {
                continue;
            };
            let era_desta = esta_dentro(&pasta_do_jogo, &pasta);
            let continua_coberto = restantes
                .iter()
                .any(|outra| esta_dentro(&pasta_do_jogo, outra));
            if era_desta && !continua_coberto {
                transacao.execute("DELETE FROM jogos WHERE id = ?1", [id])?;
                removidos += 1;
            }
        }
        transacao.commit()?;
        Ok(removidos)
    }

    /// As pastas que o usuário mandou ignorar, na ordem em que foram ignoradas.
    pub fn pastas_ignoradas(&self) -> Result<Vec<PathBuf>, ErroBiblioteca> {
        let pastas = self
            .conexao
            .prepare("SELECT caminho FROM pastas_ignoradas ORDER BY id")?
            .query_map([], |linha| linha.get::<_, String>(0))?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(pastas.into_iter().map(PathBuf::from).collect())
    }

    /// Para um jogo avulso achado por engano: tira da biblioteca e não deixa a pasta dele voltar.
    /// Nada é apagado do disco.
    pub fn ignorar_jogo(&mut self, id: i64) -> Result<(), ErroBiblioteca> {
        let jogo = self.obter(id)?.ok_or(ErroBiblioteca::JogoNaoEncontrado)?;
        // Jogo de loja voltaria na próxima detecção: só a pasta achada por adivinhação se ignora.
        if jogo.fonte != "avulsos" {
            return Err(ErroBiblioteca::FonteDiferente {
                esperada: "avulsos".to_owned(),
                encontrada: jogo.fonte,
                jogo: jogo.nome,
            });
        }
        let pasta = jogo.pasta.ok_or(ErroBiblioteca::JogoNaoEncontrado)?;
        let transacao = self.conexao.transaction()?;
        transacao.execute(
            "INSERT OR IGNORE INTO pastas_ignoradas (caminho) VALUES (?1)",
            [pasta],
        )?;
        transacao.execute("DELETE FROM jogos WHERE id = ?1", [id])?;
        transacao.commit()?;
        Ok(())
    }

    /// Desfaz o "ignorar": o jogo volta na próxima atualização. `false` se não estava ignorada.
    pub fn deixar_de_ignorar(&mut self, pasta: &Path) -> Result<bool, ErroBiblioteca> {
        let chave = chave_da_pasta(pasta);
        let mut saiu = false;
        for ignorada in self.pastas_ignoradas()? {
            if chave_da_pasta(&ignorada) == chave {
                saiu |= self.conexao.execute(
                    "DELETE FROM pastas_ignoradas WHERE caminho = ?1",
                    [ignorada.to_string_lossy().as_ref()],
                )? > 0;
            }
        }
        Ok(saiu)
    }

    /// Um ajuste do aplicativo (por exemplo, quando foi a última varredura completa).
    pub fn ajuste(&self, chave: &str) -> Result<Option<String>, ErroBiblioteca> {
        Ok(self
            .conexao
            .query_row(
                "SELECT valor FROM ajustes WHERE chave = ?1",
                [chave],
                |linha| linha.get(0),
            )
            .optional()?)
    }

    pub fn definir_ajuste(&self, chave: &str, valor: &str) -> Result<(), ErroBiblioteca> {
        self.conexao.execute(
            "INSERT INTO ajustes (chave, valor) VALUES (?1, ?2)
             ON CONFLICT (chave) DO UPDATE SET valor = excluded.valor",
            [chave, valor],
        )?;
        Ok(())
    }
}

fn migrar(conexao: &Connection) -> Result<(), ErroBiblioteca> {
    let versao: i64 = conexao.query_row("PRAGMA user_version", [], |linha| linha.get(0))?;
    if versao > VERSAO_ATUAL {
        return Err(ErroBiblioteca::VersaoFutura(versao));
    }
    if versao < 1 {
        conexao.execute_batch(
            "BEGIN;
             CREATE TABLE jogos (
               id INTEGER PRIMARY KEY,
               fonte TEXT NOT NULL,
               id_externo TEXT NOT NULL,
               nome TEXT NOT NULL,
               pasta TEXT,
               tamanho_bytes INTEGER,
               disponivel INTEGER NOT NULL DEFAULT 1,
               visto_em INTEGER NOT NULL,
               UNIQUE (fonte, id_externo)
             );
             PRAGMA user_version = 1;
             COMMIT;",
        )?;
    }
    if versao < 2 {
        // Executável do jogo: o plano B da abertura híbrida.
        conexao.execute_batch(
            "BEGIN;
             ALTER TABLE jogos ADD COLUMN executavel TEXT;
             PRAGMA user_version = 2;
             COMMIT;",
        )?;
    }
    if versao < 3 {
        // Configuração do usuário: as pastas de jogos avulsos e ajustes do aplicativo.
        conexao.execute_batch(
            "BEGIN;
             CREATE TABLE pastas_avulsas (
               id INTEGER PRIMARY KEY,
               caminho TEXT NOT NULL UNIQUE
             );
             CREATE TABLE ajustes (
               chave TEXT PRIMARY KEY,
               valor TEXT NOT NULL
             );
             PRAGMA user_version = 3;
             COMMIT;",
        )?;
    }
    if versao < 4 {
        // Pastas achadas por engano, que os jogos avulsos não devem mostrar de novo.
        conexao.execute_batch(
            "BEGIN;
             CREATE TABLE pastas_ignoradas (
               id INTEGER PRIMARY KEY,
               caminho TEXT NOT NULL UNIQUE
             );
             PRAGMA user_version = 4;
             COMMIT;",
        )?;
    }
    Ok(())
}

fn texto_do_caminho(caminho: Option<&PathBuf>) -> Option<String> {
    // shortcut: caminho não-UTF-8 é gravado com perda; tratar quando surgir um caso real.
    caminho.map(|caminho| caminho.to_string_lossy().into_owned())
}

fn ler_jogo(linha: &Row<'_>) -> rusqlite::Result<Jogo> {
    Ok(Jogo {
        id: linha.get(0)?,
        fonte: linha.get(1)?,
        id_externo: linha.get(2)?,
        nome: linha.get(3)?,
        pasta: linha.get(4)?,
        executavel: linha.get(5)?,
        tamanho_bytes: linha
            .get::<_, Option<i64>>(6)?
            .and_then(|bytes| u64::try_from(bytes).ok()),
        disponivel: linha.get(7)?,
        visto_em: linha.get(8)?,
    })
}

/// Transforma o texto do usuário num padrão `LIKE` que procura o texto literalmente:
/// `%` e `_` digitados não viram curinga.
// shortcut: o LIKE do SQLite ignora maiúsculas só em ASCII; busca sem acento fica para depois.
fn padrao_like(busca: &str) -> String {
    let escapado = busca
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escapado}%")
}

#[cfg(test)]
mod testes {
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    use felixo_fontes::Deteccao;
    use rusqlite::Connection;
    use tempfile::TempDir;

    use super::*;

    fn detectado(
        fonte: &str,
        id: &str,
        nome: &str,
        tamanho: Option<u64>,
        disponivel: bool,
    ) -> JogoDetectado {
        JogoDetectado {
            fonte: fonte.to_owned(),
            id_externo: id.to_owned(),
            nome: nome.to_owned(),
            pasta: Some(PathBuf::from(format!("/jogos/{nome}"))),
            executavel: None,
            tamanho_bytes: tamanho,
            disponivel,
        }
    }

    fn nomes(biblioteca: &Biblioteca, filtro: &Filtro) -> Vec<String> {
        biblioteca
            .listar(filtro)
            .unwrap()
            .into_iter()
            .map(|jogo| jogo.nome)
            .collect()
    }

    #[test]
    fn primeira_sincronizacao_cria_os_jogos() {
        let mut b = Biblioteca::em_memoria().unwrap();
        let resumo = b
            .sincronizar(
                "steam",
                &[
                    detectado("steam", "1", "Alfa", Some(100), true),
                    detectado("steam", "2", "Beta", None, true),
                ],
                1_000,
            )
            .unwrap();

        assert_eq!(
            resumo,
            Resumo {
                novos: 2,
                atualizados: 0,
                indisponiveis: 0
            }
        );
        let jogos = b.listar(&Filtro::default()).unwrap();
        assert_eq!(jogos.len(), 2);
        assert_eq!(jogos[0].nome, "Alfa");
        assert_eq!(jogos[0].tamanho_bytes, Some(100));
        assert_eq!(jogos[0].pasta.as_deref(), Some("/jogos/Alfa"));
        assert_eq!(jogos[0].visto_em, 1_000);
    }

    #[test]
    fn jogo_que_some_fica_indisponivel_e_nunca_e_removido() {
        let mut b = Biblioteca::em_memoria().unwrap();
        b.sincronizar(
            "steam",
            &[
                detectado("steam", "1", "Alfa", Some(1), true),
                detectado("steam", "2", "Beta", Some(2), true),
            ],
            1_000,
        )
        .unwrap();

        let resumo = b
            .sincronizar(
                "steam",
                &[detectado("steam", "1", "Alfa", Some(1), true)],
                2_000,
            )
            .unwrap();

        assert_eq!(resumo.indisponiveis, 1);
        let jogos = b.listar(&Filtro::default()).unwrap();
        assert_eq!(jogos.len(), 2, "o jogo ausente não pode ser apagado");
        let beta = jogos.iter().find(|j| j.nome == "Beta").unwrap();
        assert!(!beta.disponivel);
        assert_eq!(beta.visto_em, 1_000, "guarda a última vez em que foi visto");
    }

    #[test]
    fn jogo_que_volta_fica_disponivel_de_novo() {
        let mut b = Biblioteca::em_memoria().unwrap();
        b.sincronizar(
            "steam",
            &[detectado("steam", "1", "Alfa", Some(1), true)],
            1,
        )
        .unwrap();
        b.sincronizar("steam", &[], 2).unwrap();
        let resumo = b
            .sincronizar(
                "steam",
                &[detectado("steam", "1", "Alfa", Some(1), true)],
                3,
            )
            .unwrap();

        assert_eq!(resumo.atualizados, 1);
        assert_eq!(resumo.indisponiveis, 0);
        assert!(b.listar(&Filtro::default()).unwrap()[0].disponivel);
    }

    #[test]
    fn jogo_detectado_sem_pasta_entra_como_indisponivel() {
        let mut b = Biblioteca::em_memoria().unwrap();
        let resumo = b
            .sincronizar("steam", &[detectado("steam", "1", "Alfa", None, false)], 1)
            .unwrap();

        assert_eq!(resumo.novos, 1);
        assert_eq!(resumo.indisponiveis, 1);
    }

    #[test]
    fn ressincronizar_atualiza_nome_e_tamanho() {
        let mut b = Biblioteca::em_memoria().unwrap();
        b.sincronizar(
            "steam",
            &[detectado("steam", "1", "Velho", Some(1), true)],
            1,
        )
        .unwrap();
        b.sincronizar(
            "steam",
            &[detectado("steam", "1", "Novo", Some(9), true)],
            2,
        )
        .unwrap();

        let jogos = b.listar(&Filtro::default()).unwrap();
        assert_eq!(jogos.len(), 1);
        assert_eq!(
            (jogos[0].nome.as_str(), jogos[0].tamanho_bytes),
            ("Novo", Some(9))
        );
    }

    #[test]
    fn fontes_sao_independentes() {
        let mut b = Biblioteca::em_memoria().unwrap();
        b.sincronizar(
            "steam",
            &[detectado("steam", "1", "DaSteam", Some(1), true)],
            1,
        )
        .unwrap();
        b.sincronizar(
            "epic",
            &[detectado("epic", "1", "DaEpic", Some(1), true)],
            1,
        )
        .unwrap();

        b.sincronizar("epic", &[], 2).unwrap();

        let jogos = b.listar(&Filtro::default()).unwrap();
        let da_steam = jogos.iter().find(|j| j.fonte == "steam").unwrap();
        assert!(
            da_steam.disponivel,
            "sincronizar a Epic não pode mexer na Steam"
        );
    }

    #[test]
    fn recusa_jogo_de_outra_fonte() {
        let mut b = Biblioteca::em_memoria().unwrap();
        let erro = b
            .sincronizar("steam", &[detectado("epic", "1", "Intruso", None, true)], 1)
            .unwrap_err();

        assert!(matches!(erro, ErroBiblioteca::FonteDiferente { .. }));
        assert!(b.listar(&Filtro::default()).unwrap().is_empty());
    }

    #[test]
    fn busca_ignora_maiusculas_e_trata_curingas_como_texto() {
        let mut b = Biblioteca::em_memoria().unwrap();
        b.sincronizar(
            "steam",
            &[
                detectado("steam", "1", "Half-Life", None, true),
                detectado("steam", "2", "100% Orange Juice", None, true),
                detectado("steam", "3", "Snake_Game", None, true),
                detectado("steam", "4", "Snake Pit", None, true),
            ],
            1,
        )
        .unwrap();
        let com = |busca: &str| {
            nomes(
                &b,
                &Filtro {
                    busca: Some(busca.to_owned()),
                    ..Filtro::default()
                },
            )
        };

        assert_eq!(com("half"), ["Half-Life"]);
        assert_eq!(com("100%"), ["100% Orange Juice"]);
        assert_eq!(com("e_g"), ["Snake_Game"], "o _ digitado não é curinga");
        assert_eq!(com("%").len(), 1, "o % digitado não é curinga");
        assert_eq!(com("   ").len(), 4, "busca em branco lista tudo");
    }

    #[test]
    fn ordena_por_tamanho_com_desconhecidos_no_fim() {
        let mut b = Biblioteca::em_memoria().unwrap();
        b.sincronizar(
            "steam",
            &[
                detectado("steam", "1", "Pequeno", Some(10), true),
                detectado("steam", "2", "Sem tamanho", None, true),
                detectado("steam", "3", "Grande", Some(500), true),
            ],
            1,
        )
        .unwrap();

        let filtro = Filtro {
            ordem: Ordem::TamanhoDecrescente,
            ..Filtro::default()
        };
        assert_eq!(nomes(&b, &filtro), ["Grande", "Pequeno", "Sem tamanho"]);
    }

    #[test]
    fn ordena_por_nome_sem_diferenciar_maiusculas() {
        let mut b = Biblioteca::em_memoria().unwrap();
        b.sincronizar(
            "steam",
            &[
                detectado("steam", "1", "banana", None, true),
                detectado("steam", "2", "Abacaxi", None, true),
                detectado("steam", "3", "Cereja", None, true),
            ],
            1,
        )
        .unwrap();

        assert_eq!(
            nomes(&b, &Filtro::default()),
            ["Abacaxi", "banana", "Cereja"]
        );
    }

    #[test]
    fn obter_devolve_o_jogo_ou_nada() {
        let mut b = Biblioteca::em_memoria().unwrap();
        b.sincronizar("steam", &[detectado("steam", "1", "Alfa", None, true)], 1)
            .unwrap();
        let id = b.listar(&Filtro::default()).unwrap()[0].id;

        assert_eq!(b.obter(id).unwrap().unwrap().nome, "Alfa");
        assert!(b.obter(id + 100).unwrap().is_none());
    }

    #[test]
    fn dados_sobrevivem_a_fechar_e_reabrir_o_arquivo() {
        let tmp = TempDir::new().unwrap();
        let caminho = tmp.path().join("pasta/nova/biblioteca.db");
        {
            let mut b = Biblioteca::abrir(&caminho).unwrap();
            b.sincronizar(
                "steam",
                &[detectado("steam", "1", "Alfa", Some(7), true)],
                1,
            )
            .unwrap();
        }

        let b = Biblioteca::abrir(&caminho).unwrap();
        let jogos = b.listar(&Filtro::default()).unwrap();
        assert_eq!(jogos.len(), 1);
        assert_eq!(jogos[0].tamanho_bytes, Some(7));
    }

    #[test]
    fn recusa_biblioteca_de_versao_futura_sem_alterar_o_arquivo() {
        let tmp = TempDir::new().unwrap();
        let caminho = tmp.path().join("biblioteca.db");
        Connection::open(&caminho)
            .unwrap()
            .execute_batch("PRAGMA user_version = 99")
            .unwrap();

        let erro = Biblioteca::abrir(&caminho).err().unwrap();

        assert!(matches!(erro, ErroBiblioteca::VersaoFutura(99)));
        let versao: i64 = Connection::open(&caminho)
            .unwrap()
            .query_row("PRAGMA user_version", [], |l| l.get(0))
            .unwrap();
        assert_eq!(versao, 99);
    }

    /// Como a fonte de mentira reage ao pedido de abrir.
    #[derive(Clone, Copy)]
    enum Comportamento {
        Abre,
        IdInvalido,
        SemLauncher,
    }

    /// Fonte de mentira que só anota o que lhe pediram para abrir.
    struct FonteFalsa {
        id: &'static str,
        comportamento: Comportamento,
        abertos: Arc<Mutex<Vec<String>>>,
    }

    impl Fonte for FonteFalsa {
        fn id(&self) -> &'static str {
            self.id
        }
        fn nome(&self) -> &'static str {
            "Falsa"
        }
        fn detectar(&self) -> Deteccao {
            Deteccao::default()
        }
        fn abrir(&self, id_externo: &str) -> Result<(), ErroFonte> {
            match self.comportamento {
                Comportamento::IdInvalido => Err(ErroFonte::IdInvalido(id_externo.to_owned())),
                Comportamento::SemLauncher => Err(ErroFonte::SemLauncher),
                Comportamento::Abre => {
                    self.abertos.lock().unwrap().push(id_externo.to_owned());
                    Ok(())
                }
            }
        }
    }

    fn biblioteca_com_um_jogo(disponivel: bool) -> (Biblioteca, i64) {
        let mut b = Biblioteca::em_memoria().unwrap();
        b.sincronizar(
            "falsa",
            &[detectado("falsa", "777", "Alfa", None, disponivel)],
            1,
        )
        .unwrap();
        let id = b.listar(&Filtro::default()).unwrap()[0].id;
        (b, id)
    }

    type Abertos = Arc<Mutex<Vec<String>>>;

    fn fontes_que(comportamento: Comportamento) -> (Vec<Box<dyn Fonte>>, Abertos) {
        let abertos = Arc::new(Mutex::new(Vec::new()));
        let fonte = FonteFalsa {
            id: "falsa",
            comportamento,
            abertos: Arc::clone(&abertos),
        };
        (vec![Box::new(fonte)], abertos)
    }

    fn fontes(falha: bool) -> (Vec<Box<dyn Fonte>>, Abertos) {
        fontes_que(if falha {
            Comportamento::IdInvalido
        } else {
            Comportamento::Abre
        })
    }

    #[test]
    fn abrir_jogo_chama_a_fonte_com_o_id_externo() {
        let (b, id) = biblioteca_com_um_jogo(true);
        let (fontes, abertos) = fontes(false);

        b.abrir_jogo(id, &fontes).unwrap();

        assert_eq!(*abertos.lock().unwrap(), ["777"]);
    }

    #[test]
    fn abrir_jogo_indisponivel_e_recusado_sem_chamar_a_fonte() {
        let (b, id) = biblioteca_com_um_jogo(false);
        let (fontes, abertos) = fontes(false);

        let erro = b.abrir_jogo(id, &fontes).unwrap_err();

        assert!(matches!(erro, ErroBiblioteca::JogoIndisponivel));
        assert!(abertos.lock().unwrap().is_empty());
    }

    #[test]
    fn abrir_jogo_que_nao_existe_e_recusado() {
        let (b, id) = biblioteca_com_um_jogo(true);
        let (fontes, _) = fontes(false);

        let erro = b.abrir_jogo(id + 1, &fontes).unwrap_err();

        assert!(matches!(erro, ErroBiblioteca::JogoNaoEncontrado));
    }

    #[test]
    fn abrir_jogo_de_fonte_que_nao_existe_mais_e_recusado() {
        let (b, id) = biblioteca_com_um_jogo(true);

        let erro = b.abrir_jogo(id, &[]).unwrap_err();

        assert!(matches!(erro, ErroBiblioteca::FonteDesconhecida(f) if f == "falsa"));
    }

    #[test]
    fn abrir_jogo_propaga_o_erro_da_fonte() {
        let (b, id) = biblioteca_com_um_jogo(true);
        let (fontes, _) = fontes(true);

        let erro = b.abrir_jogo(id, &fontes).unwrap_err();

        assert!(matches!(
            erro,
            ErroBiblioteca::Fonte(ErroFonte::IdInvalido(_))
        ));
    }

    /// Cria um programa inofensivo que só grava `marcador.txt` ao lado de si.
    fn programa_que_deixa_um_marcador(pasta: &Path) -> PathBuf {
        let (nome, texto) = if cfg!(windows) {
            ("jogo.cmd", "@echo ok> \"%~dp0marcador.txt\"\r\n")
        } else {
            (
                "jogo.sh",
                "#!/bin/sh\necho ok > \"$(dirname \"$0\")/marcador.txt\"\n",
            )
        };
        let caminho = pasta.join(nome);
        fs::write(&caminho, texto).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&caminho, fs::Permissions::from_mode(0o755)).unwrap();
        }
        caminho
    }

    fn esperar_o_marcador(pasta: &Path) -> bool {
        let limite = std::time::Instant::now() + Duration::from_secs(10);
        while std::time::Instant::now() < limite {
            if pasta.join("marcador.txt").exists() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        false
    }

    fn biblioteca_com_executavel(pasta: &Path, executavel: Option<PathBuf>) -> (Biblioteca, i64) {
        let mut b = Biblioteca::em_memoria().unwrap();
        let mut jogo = detectado("falsa", "777", "Alfa", None, true);
        jogo.pasta = Some(pasta.to_path_buf());
        jogo.executavel = executavel;
        b.sincronizar("falsa", &[jogo], 1).unwrap();
        let id = b.listar(&Filtro::default()).unwrap()[0].id;
        (b, id)
    }

    #[test]
    fn sem_launcher_a_abertura_cai_no_executavel() {
        let tmp = TempDir::new().unwrap();
        let programa = programa_que_deixa_um_marcador(tmp.path());
        let (b, id) = biblioteca_com_executavel(tmp.path(), Some(programa));
        let (fontes, abertos) = fontes_que(Comportamento::SemLauncher);

        b.abrir_jogo(id, &fontes).unwrap();

        assert!(esperar_o_marcador(tmp.path()), "o executável não rodou");
        assert!(abertos.lock().unwrap().is_empty());
    }

    /// Atalho de pasta que não exige privilégio: junção no Windows, link simbólico nos demais.
    fn ligar_pasta(alvo: &Path, ligacao: &Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(alvo, ligacao).unwrap();
        #[cfg(windows)]
        assert!(std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .args([ligacao, alvo])
            .output()
            .unwrap()
            .status
            .success());
    }

    #[test]
    fn executavel_fora_da_pasta_do_jogo_e_recusado() {
        let tmp = TempDir::new().unwrap();
        let (pasta, fora) = (tmp.path().join("jogo"), tmp.path().join("fora"));
        fs::create_dir_all(&pasta).unwrap();
        fs::create_dir_all(&fora).unwrap();
        let programa = programa_que_deixa_um_marcador(&fora);
        let nome = programa.file_name().unwrap();
        ligar_pasta(&fora, &pasta.join("atalho"));

        for caminho in [
            programa.clone(),
            pasta.join("..").join("fora").join(nome),
            pasta.join("atalho").join(nome),
        ] {
            let (b, id) = biblioteca_com_executavel(&pasta, Some(caminho.clone()));
            let (fontes, _) = fontes_que(Comportamento::SemLauncher);
            let erro = b.abrir_jogo(id, &fontes).unwrap_err();
            assert!(
                matches!(
                    erro,
                    ErroBiblioteca::Fonte(ErroFonte::ExecutavelForaDaPasta(_))
                ),
                "{caminho:?}: {erro:?}"
            );
        }
        assert!(!fora.join("marcador.txt").exists());
    }

    #[cfg(windows)]
    #[test]
    fn no_windows_caixa_e_barras_diferentes_continuam_dentro_da_pasta() {
        let tmp = TempDir::new().unwrap();
        let programa = programa_que_deixa_um_marcador(tmp.path());
        let torto = PathBuf::from(programa.to_string_lossy().replace('\\', "/").to_uppercase());

        exigir_dentro_da_pasta(&torto, Some(tmp.path())).unwrap();
    }

    #[test]
    fn com_launcher_o_executavel_nao_e_usado() {
        let tmp = TempDir::new().unwrap();
        let programa = programa_que_deixa_um_marcador(tmp.path());
        let (b, id) = biblioteca_com_executavel(tmp.path(), Some(programa));
        let (fontes, abertos) = fontes_que(Comportamento::Abre);

        b.abrir_jogo(id, &fontes).unwrap();

        assert_eq!(*abertos.lock().unwrap(), ["777"]);
        std::thread::sleep(Duration::from_millis(300));
        assert!(!tmp.path().join("marcador.txt").exists());
    }

    #[test]
    fn sem_launcher_e_sem_executavel_o_erro_da_fonte_aparece() {
        let tmp = TempDir::new().unwrap();
        let (b, id) = biblioteca_com_executavel(tmp.path(), None);
        let (fontes, _) = fontes_que(Comportamento::SemLauncher);

        let erro = b.abrir_jogo(id, &fontes).unwrap_err();

        assert!(matches!(
            erro,
            ErroBiblioteca::Fonte(ErroFonte::SemLauncher)
        ));
    }

    #[test]
    fn id_invalido_nao_cai_no_executavel() {
        let tmp = TempDir::new().unwrap();
        let programa = programa_que_deixa_um_marcador(tmp.path());
        let (b, id) = biblioteca_com_executavel(tmp.path(), Some(programa));
        let (fontes, _) = fontes_que(Comportamento::IdInvalido);

        let erro = b.abrir_jogo(id, &fontes).unwrap_err();

        assert!(matches!(
            erro,
            ErroBiblioteca::Fonte(ErroFonte::IdInvalido(_))
        ));
        std::thread::sleep(Duration::from_millis(300));
        assert!(!tmp.path().join("marcador.txt").exists());
    }

    #[test]
    fn executavel_que_sumiu_vira_erro_claro() {
        let tmp = TempDir::new().unwrap();
        let (b, id) = biblioteca_com_executavel(tmp.path(), Some(tmp.path().join("sumiu.exe")));
        let (fontes, _) = fontes_que(Comportamento::SemLauncher);

        let erro = b.abrir_jogo(id, &fontes).unwrap_err();

        assert!(matches!(
            erro,
            ErroBiblioteca::Fonte(ErroFonte::ExecutavelAusente(_))
        ));
    }

    #[test]
    fn banco_da_versao_1_e_migrado_sem_perder_jogos() {
        let tmp = TempDir::new().unwrap();
        let caminho = tmp.path().join("biblioteca.db");
        Connection::open(&caminho)
            .unwrap()
            .execute_batch(
                "CREATE TABLE jogos (
                   id INTEGER PRIMARY KEY, fonte TEXT NOT NULL, id_externo TEXT NOT NULL,
                   nome TEXT NOT NULL, pasta TEXT, tamanho_bytes INTEGER,
                   disponivel INTEGER NOT NULL DEFAULT 1, visto_em INTEGER NOT NULL,
                   UNIQUE (fonte, id_externo));
                 INSERT INTO jogos (fonte, id_externo, nome, pasta, tamanho_bytes, visto_em)
                   VALUES ('steam', '10', 'Antigo', '/jogos/antigo', 42, 5);
                 PRAGMA user_version = 1;",
            )
            .unwrap();

        let b = Biblioteca::abrir(&caminho).unwrap();

        let jogos = b.listar(&Filtro::default()).unwrap();
        assert_eq!(jogos.len(), 1);
        assert_eq!(jogos[0].nome, "Antigo");
        assert_eq!(jogos[0].tamanho_bytes, Some(42));
        assert_eq!(jogos[0].executavel, None);
        assert!(b.pastas_avulsas().unwrap().is_empty());
        assert!(b.pastas_ignoradas().unwrap().is_empty());
        assert_eq!(b.ajuste("qualquer").unwrap(), None);
        let versao: i64 = Connection::open(&caminho)
            .unwrap()
            .query_row("PRAGMA user_version", [], |l| l.get(0))
            .unwrap();
        assert_eq!(versao, VERSAO_ATUAL);
    }

    fn avulso(pasta: &Path, nome: &str) -> JogoDetectado {
        JogoDetectado {
            fonte: "avulsos".to_owned(),
            id_externo: chave_da_pasta(&pasta.join(nome)),
            nome: nome.to_owned(),
            pasta: Some(pasta.join(nome)),
            executavel: None,
            tamanho_bytes: None,
            disponivel: true,
        }
    }

    #[test]
    fn pastas_avulsas_sao_guardadas_sem_repetir_e_sobrevivem_a_reabrir() {
        let tmp = TempDir::new().unwrap();
        let banco = tmp.path().join("biblioteca.db");
        let jogos = tmp.path().join("Jogos");
        fs::create_dir_all(&jogos).unwrap();
        {
            let mut b = Biblioteca::abrir(&banco).unwrap();
            assert!(b.adicionar_pasta_avulsa(&jogos).unwrap());
            assert!(!b.adicionar_pasta_avulsa(&jogos).unwrap(), "repetida");
        }

        let b = Biblioteca::abrir(&banco).unwrap();

        assert_eq!(b.pastas_avulsas().unwrap(), std::slice::from_ref(&jogos));
        assert_eq!(
            b.configuracao().unwrap().pastas_avulsas,
            std::slice::from_ref(&jogos)
        );
    }

    #[test]
    fn recusa_pasta_que_nao_existe_arquivo_e_raiz_de_disco() {
        let tmp = TempDir::new().unwrap();
        let arquivo = tmp.path().join("arquivo.txt");
        fs::write(&arquivo, "x").unwrap();
        let mut b = Biblioteca::em_memoria().unwrap();

        for ruim in [tmp.path().join("nao/existe"), arquivo] {
            let erro = b.adicionar_pasta_avulsa(&ruim).unwrap_err();
            assert!(matches!(erro, ErroBiblioteca::PastaInvalida(_)), "{ruim:?}");
        }
        let raiz = tmp.path().ancestors().last().unwrap().to_path_buf();
        let erro = b.adicionar_pasta_avulsa(&raiz).unwrap_err();
        assert!(matches!(erro, ErroBiblioteca::PastaInvalida(_)), "{raiz:?}");
        assert!(b.pastas_avulsas().unwrap().is_empty());
    }

    #[test]
    fn remover_a_pasta_tira_so_os_avulsos_dela_e_nunca_apaga_do_disco() {
        let tmp = TempDir::new().unwrap();
        let (a, b_pasta) = (tmp.path().join("A"), tmp.path().join("B"));
        fs::create_dir_all(a.join("JogoA")).unwrap();
        fs::create_dir_all(&b_pasta).unwrap();
        let mut b = Biblioteca::em_memoria().unwrap();
        b.adicionar_pasta_avulsa(&a).unwrap();
        b.adicionar_pasta_avulsa(&b_pasta).unwrap();
        b.sincronizar(
            "avulsos",
            &[avulso(&a, "JogoA"), avulso(&b_pasta, "JogoB")],
            1,
        )
        .unwrap();
        b.sincronizar(
            "steam",
            &[detectado("steam", "1", "DaSteam", None, true)],
            1,
        )
        .unwrap();

        let removidos = b.remover_pasta_avulsa(&a).unwrap();

        assert_eq!(removidos, 1);
        assert_eq!(b.pastas_avulsas().unwrap(), [b_pasta]);
        let mut restantes = nomes(&b, &Filtro::default());
        restantes.sort();
        assert_eq!(restantes, ["DaSteam", "JogoB"]);
        assert!(a.join("JogoA").is_dir(), "o disco não pode ser tocado");
    }

    #[test]
    fn jogo_coberto_por_outra_pasta_indicada_fica_ao_remover_a_de_fora() {
        let tmp = TempDir::new().unwrap();
        let fora = tmp.path().join("Jogos");
        let dentro = fora.join("Piratas");
        fs::create_dir_all(&dentro).unwrap();
        let mut b = Biblioteca::em_memoria().unwrap();
        b.adicionar_pasta_avulsa(&fora).unwrap();
        b.adicionar_pasta_avulsa(&dentro).unwrap();
        b.sincronizar("avulsos", &[avulso(&dentro, "Jogo")], 1)
            .unwrap();

        let removidos = b.remover_pasta_avulsa(&fora).unwrap();

        assert_eq!(removidos, 0, "ainda está dentro de Jogos/Piratas");
        assert_eq!(nomes(&b, &Filtro::default()), ["Jogo"]);
    }

    #[test]
    fn remover_pasta_de_disco_ausente_funciona() {
        let tmp = TempDir::new().unwrap();
        let pasta = tmp.path().join("Disco Externo");
        fs::create_dir_all(&pasta).unwrap();
        let mut b = Biblioteca::em_memoria().unwrap();
        b.adicionar_pasta_avulsa(&pasta).unwrap();
        b.sincronizar("avulsos", &[avulso(&pasta, "Jogo")], 1)
            .unwrap();
        fs::remove_dir_all(&pasta).unwrap(); // o disco saiu

        assert_eq!(b.remover_pasta_avulsa(&pasta).unwrap(), 1);
        assert!(b.pastas_avulsas().unwrap().is_empty());
    }

    #[test]
    fn pasta_ignorada_sai_da_biblioteca_nao_volta_e_da_para_desfazer() {
        let tmp = TempDir::new().unwrap();
        let banco = tmp.path().join("biblioteca.db");
        let jogos = tmp.path().join("Jogos");
        fs::create_dir_all(jogos.join("Engano")).unwrap();
        let detectados = [avulso(&jogos, "Engano"), avulso(&jogos, "Certo")];
        {
            let mut b = Biblioteca::abrir(&banco).unwrap();
            b.sincronizar("avulsos", &detectados, 1).unwrap();
            let id = b.listar(&Filtro::default()).unwrap()[1].id;
            b.ignorar_jogo(id).unwrap();
            assert_eq!(nomes(&b, &Filtro::default()), ["Certo"]);
        }

        // Depois de reabrir, a próxima detecção acha a pasta de novo e ela continua fora.
        let mut b = Biblioteca::abrir(&banco).unwrap();
        let resumo = b.sincronizar("avulsos", &detectados, 2).unwrap();
        assert_eq!((resumo.novos, resumo.atualizados), (0, 1));
        assert_eq!(nomes(&b, &Filtro::default()), ["Certo"]);
        assert_eq!(b.pastas_ignoradas().unwrap(), [jogos.join("Engano")]);
        assert!(jogos.join("Engano").is_dir(), "o disco não pode ser tocado");

        assert!(b.deixar_de_ignorar(&jogos.join("Engano")).unwrap());
        assert!(!b.deixar_de_ignorar(&jogos.join("Engano")).unwrap());
        b.sincronizar("avulsos", &detectados, 3).unwrap();
        assert_eq!(nomes(&b, &Filtro::default()), ["Certo", "Engano"]);
    }

    #[test]
    fn so_jogo_avulso_pode_ser_ignorado() {
        let (mut b, id) = biblioteca_com_um_jogo(true);

        assert!(matches!(
            b.ignorar_jogo(id),
            Err(ErroBiblioteca::FonteDiferente { .. })
        ));
        assert!(matches!(
            b.ignorar_jogo(id + 1),
            Err(ErroBiblioteca::JogoNaoEncontrado)
        ));
        assert_eq!(nomes(&b, &Filtro::default()), ["Alfa"]);
        assert!(b.pastas_ignoradas().unwrap().is_empty());
    }

    #[test]
    fn ajustes_sao_guardados_e_sobrescritos() {
        let b = Biblioteca::em_memoria().unwrap();

        assert_eq!(b.ajuste("varredura").unwrap(), None);
        b.definir_ajuste("varredura", "100").unwrap();
        b.definir_ajuste("varredura", "200").unwrap();

        assert_eq!(b.ajuste("varredura").unwrap().as_deref(), Some("200"));
    }

    // Os dois testes abaixo fixam o contrato JSON com `ui/src/api.ts`.

    #[test]
    fn jogo_serializa_com_os_campos_que_a_interface_le() {
        let mut b = Biblioteca::em_memoria().unwrap();
        b.sincronizar(
            "steam",
            &[detectado("steam", "10", "Alfa", Some(5), true)],
            7,
        )
        .unwrap();

        let jogo = b.listar(&Filtro::default()).unwrap().remove(0);
        let json = serde_json::to_value(jogo).unwrap();

        let mut chaves: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
        chaves.sort();
        assert_eq!(
            chaves,
            [
                "disponivel",
                "executavel",
                "fonte",
                "id",
                "id_externo",
                "nome",
                "pasta",
                "tamanho_bytes",
                "visto_em"
            ]
        );
    }

    #[test]
    fn a_interface_envia_a_ordem_em_snake_case() {
        let ordem: Ordem =
            serde_json::from_value(serde_json::json!("tamanho_decrescente")).unwrap();
        assert_eq!(ordem, Ordem::TamanhoDecrescente);
        let ordem: Ordem = serde_json::from_value(serde_json::json!("nome")).unwrap();
        assert_eq!(ordem, Ordem::Nome);
    }

    #[test]
    fn duas_conexoes_gravam_sem_travar() {
        let tmp = TempDir::new().unwrap();
        let caminho = tmp.path().join("biblioteca.db");
        let mut a = Biblioteca::abrir(&caminho).unwrap();
        let mut b = Biblioteca::abrir(&caminho).unwrap();

        a.sincronizar("steam", &[detectado("steam", "1", "Alfa", None, true)], 1)
            .unwrap();
        b.sincronizar("epic", &[detectado("epic", "1", "Beta", None, true)], 1)
            .unwrap();

        assert_eq!(a.listar(&Filtro::default()).unwrap().len(), 2);
    }
}
