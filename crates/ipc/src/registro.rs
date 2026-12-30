//! Registro (log) em arquivo, para diagnosticar um problema na máquina de quem usa: o aplicativo
//! é local e não envia nada.
//!
//! Gira por tamanho e troca a pasta do usuário por `~`, para o arquivo poder ser enviado sem
//! levar o nome da pessoa. Não recebe nome de jogo nem conteúdo de manifesto.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use felixo_fontes::Deteccao;

pub const ARQUIVO: &str = "launcher.log";
/// Quantos arquivos ficam: o atual e os anteriores (`launcher.1.log`, `launcher.2.log`).
const ARQUIVOS: usize = 3;
const LIMITE_EM_BYTES: u64 = 512 * 1024;
/// `erro`, `aviso` ou `info` (o padrão).
pub const VARIAVEL_DO_NIVEL: &str = "FELIXO_GAME_LAUNCHER_LOG";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Nivel {
    Erro,
    Aviso,
    Info,
}

impl Nivel {
    pub fn do_texto(texto: Option<&str>) -> Self {
        match texto.map(str::to_ascii_lowercase).as_deref() {
            Some("erro") => Self::Erro,
            Some("aviso") => Self::Aviso,
            _ => Self::Info,
        }
    }

    fn rotulo(self) -> &'static str {
        match self {
            Self::Erro => "ERRO",
            Self::Aviso => "AVISO",
            Self::Info => "INFO",
        }
    }
}

pub struct Registro {
    pasta: PathBuf,
    limite: u64,
    nivel: Nivel,
    casa: Option<String>,
    trava: Mutex<()>,
}

impl Registro {
    pub fn novo(pasta: PathBuf, limite: u64, nivel: Nivel, casa: Option<String>) -> Self {
        Self {
            pasta,
            limite,
            nivel,
            casa: casa.filter(|casa| casa.len() > 3), // `/` ou `C:\` apagaria todo caminho
            trava: Mutex::new(()),
        }
    }

    pub fn pasta(&self) -> &Path {
        &self.pasta
    }

    /// Falha ao gravar é ignorada: o registro nunca derruba o que o usuário pediu.
    pub fn escrever(&self, nivel: Nivel, mensagem: &str) {
        if nivel > self.nivel {
            return;
        }
        let segundos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duracao| duracao.as_secs());
        let linha = format!(
            "{} {} {}\n",
            data_utc(segundos),
            nivel.rotulo(),
            // Uma linha por evento, mesmo que um nome de arquivo traga quebra de linha.
            self.ocultar_a_casa(mensagem).replace(['\r', '\n'], " ")
        );
        let _trava = self.trava.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = fs::create_dir_all(&self.pasta);
        let atual = self.pasta.join(ARQUIVO);
        let tamanho = fs::metadata(&atual).map_or(0, |meta| meta.len());
        if tamanho > 0 && tamanho + linha.len() as u64 > self.limite {
            self.girar();
        }
        if let Ok(mut arquivo) = OpenOptions::new().create(true).append(true).open(atual) {
            let _ = arquivo.write_all(linha.as_bytes());
        }
    }

    fn girar(&self) {
        let nome = |n: usize| match n {
            0 => self.pasta.join(ARQUIVO),
            n => self.pasta.join(format!("launcher.{n}.log")),
        };
        for n in (0..ARQUIVOS - 1).rev() {
            let _ = fs::rename(nome(n), nome(n + 1));
        }
    }

    /// O caminho pode vir com barra invertida, normal ou dobrada (dentro de um texto citado), e
    /// com outra caixa (o registro do Windows devolve a Steam em minúsculas).
    fn ocultar_a_casa(&self, mensagem: &str) -> String {
        let mut saida = mensagem.to_owned();
        let Some(casa) = &self.casa else {
            return saida;
        };
        for variante in [
            casa.clone(),
            casa.replace('\\', "/"),
            casa.replace('\\', "\\\\"),
        ] {
            // `to_ascii_lowercase` não muda o tamanho: as posições valem no texto original.
            let alvo = variante.to_ascii_lowercase();
            let mut inicio = 0;
            while let Some(posicao) = saida[inicio..].to_ascii_lowercase().find(&alvo) {
                let de = inicio + posicao;
                saida.replace_range(de..de + alvo.len(), "~");
                inicio = de + 1;
            }
        }
        saida
    }

    /// O que uma fonte fez numa atualização: quanto levou, em cada lugar lido, e os avisos.
    pub fn deteccao(&self, fonte: &str, deteccao: &Deteccao, duracao_ms: u128) {
        self.escrever(
            Nivel::Info,
            &format!(
                "fonte {fonte}: {} jogo(s) em {duracao_ms} ms",
                deteccao.jogos.len()
            ),
        );
        for (lugar, tempo) in &deteccao.tempos {
            self.escrever(
                Nivel::Info,
                &format!(
                    "fonte {fonte}: {} lido em {} ms",
                    lugar.display(),
                    tempo.as_millis()
                ),
            );
        }
        for aviso in &deteccao.avisos {
            self.escrever(Nivel::Aviso, &format!("fonte {fonte}: {aviso:?}"));
        }
    }
}

/// `AAAA-MM-DD HH:MM:SSZ`, sem dependência de datas (algoritmo civil de Howard Hinnant).
fn data_utc(segundos: u64) -> String {
    let (dias, resto) = (segundos / 86_400, segundos % 86_400);
    let z = dias + 719_468;
    let era = z / 146_097;
    let dia_da_era = z - era * 146_097;
    let ano_da_era =
        (dia_da_era - dia_da_era / 1460 + dia_da_era / 36_524 - dia_da_era / 146_096) / 365;
    let dia_do_ano = dia_da_era - (365 * ano_da_era + ano_da_era / 4 - ano_da_era / 100);
    let mp = (5 * dia_do_ano + 2) / 153;
    let dia = dia_do_ano - (153 * mp + 2) / 5 + 1;
    let mes = if mp < 10 { mp + 3 } else { mp - 9 };
    let ano = ano_da_era + era * 400 + u64::from(mes <= 2);
    format!(
        "{ano:04}-{mes:02}-{dia:02} {:02}:{:02}:{:02}Z",
        resto / 3600,
        resto % 3600 / 60,
        resto % 60
    )
}

static DO_APLICATIVO: OnceLock<Registro> = OnceLock::new();

/// Liga o registro do aplicativo em `pasta`. Chamado uma vez, na subida do shell.
pub fn iniciar(pasta: PathBuf) -> &'static Registro {
    DO_APLICATIVO.get_or_init(|| {
        let casa = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" });
        Registro::novo(
            pasta,
            LIMITE_EM_BYTES,
            Nivel::do_texto(std::env::var(VARIAVEL_DO_NIVEL).ok().as_deref()),
            casa.map(|casa| casa.to_string_lossy().into_owned()),
        )
    })
}

/// O registro do aplicativo, se já foi ligado (nos testes, não é).
pub fn atual() -> Option<&'static Registro> {
    DO_APLICATIVO.get()
}

pub fn registrar(nivel: Nivel, mensagem: &str) {
    if let Some(registro) = atual() {
        registro.escrever(nivel, mensagem);
    }
}

#[cfg(test)]
mod testes {
    use felixo_fontes::{steam::Steam, Fonte};
    use tempfile::TempDir;

    use super::*;

    fn registro(pasta: &Path, limite: u64, casa: Option<&str>) -> Registro {
        Registro::novo(
            pasta.to_path_buf(),
            limite,
            Nivel::Info,
            casa.map(str::to_owned),
        )
    }

    fn ler(pasta: &Path) -> String {
        fs::read_to_string(pasta.join(ARQUIVO)).unwrap()
    }

    #[test]
    fn a_data_sai_legivel() {
        assert_eq!(data_utc(0), "1970-01-01 00:00:00Z");
        assert_eq!(data_utc(1_709_210_096), "2024-02-29 12:34:56Z");
        assert_eq!(data_utc(1_798_675_199), "2026-12-30 23:59:59Z");
    }

    #[test]
    fn a_pasta_do_usuario_vira_til_em_qualquer_grafia_e_com_acento() {
        let tmp = TempDir::new().unwrap();
        let r = registro(tmp.path(), LIMITE_EM_BYTES, Some(r"C:\Users\João Ávila"));

        r.escrever(
            Nivel::Erro,
            "a C:\\Users\\João Ávila\\x | c:/users/joão Ávila/y | \"C:\\\\Users\\\\João Ávila\\\\z\"\nfim",
        );

        let texto = ler(tmp.path());
        assert!(!texto.to_lowercase().contains("joão"), "{texto}");
        assert_eq!(texto.lines().count(), 1, "{texto}");
        assert!(texto.contains(r"~\x | ~/y"), "{texto}");
    }

    #[test]
    fn o_nivel_configurado_descarta_o_que_esta_abaixo() {
        let tmp = TempDir::new().unwrap();
        let r = Registro::novo(
            tmp.path().to_path_buf(),
            LIMITE_EM_BYTES,
            Nivel::do_texto(Some("AVISO")),
            None,
        );

        r.escrever(Nivel::Info, "detalhe");
        r.escrever(Nivel::Aviso, "cuidado");
        r.escrever(Nivel::Erro, "quebrou");

        let texto = ler(tmp.path());
        assert!(!texto.contains("detalhe"));
        assert!(texto.contains("AVISO cuidado") && texto.contains("ERRO quebrou"));
    }

    #[test]
    fn o_arquivo_gira_ao_passar_do_limite_e_guarda_so_os_ultimos() {
        let tmp = TempDir::new().unwrap();
        let r = registro(tmp.path(), 100, None);

        for n in 0..20 {
            r.escrever(
                Nivel::Info,
                &format!("evento número {n:02} {}", "x".repeat(20)),
            );
        }

        assert!(ler(tmp.path()).contains("número 19"));
        let arquivos: Vec<_> = fs::read_dir(tmp.path()).unwrap().flatten().collect();
        assert_eq!(arquivos.len(), ARQUIVOS);
        for arquivo in arquivos {
            assert!(arquivo.metadata().unwrap().len() <= 100);
        }
    }

    #[test]
    fn disco_ausente_vai_para_o_arquivo_com_o_tempo_e_o_manifesto_nao() {
        let tmp = TempDir::new().unwrap();
        let steam = tmp.path().join("Steam");
        let ausente = tmp.path().join("Disco Solto");
        fs::create_dir_all(steam.join("steamapps")).unwrap();
        fs::write(
            steam.join("steamapps/libraryfolders.vdf"),
            format!(
                "\"libraryfolders\" {{ \"0\" {{ \"path\" \"{}\" }} }}",
                ausente.to_string_lossy().replace('\\', "\\\\")
            ),
        )
        .unwrap();
        fs::write(
            steam.join("steamapps/appmanifest_1.acf"),
            "\"AppState\" { \"LastOwner\" \"SEGREDO-DO-MANIFESTO\" }",
        )
        .unwrap();
        let logs = tmp.path().join("logs");

        let deteccao = Steam::com_raizes(vec![steam]).detectar();
        registro(&logs, LIMITE_EM_BYTES, None).deteccao("Steam", &deteccao, 7);

        let texto = ler(&logs);
        assert!(texto.contains("fonte Steam: 0 jogo(s) em 7 ms"), "{texto}");
        assert!(
            texto
                .lines()
                .any(|l| l.contains("Disco Solto lido em ") && l.ends_with(" ms")),
            "{texto}"
        );
        assert!(texto.contains("AVISO fonte Steam: "), "{texto}");
        assert!(!texto.contains("SEGREDO"), "{texto}");
    }
}
