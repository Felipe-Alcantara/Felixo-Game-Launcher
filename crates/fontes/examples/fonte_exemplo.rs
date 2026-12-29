//! Fonte de brinquedo para quem vai escrever uma fonte nova (veja `docs/CRIANDO-UMA-FONTE.md`).
//!
//! A "loja" guarda um `<id>.json` por jogo numa pasta de manifestos:
//! `{ "nome": "...", "pasta": "<caminho absoluto>", "executavel": "jogo.exe" }`.
//!
//! Uso: `cargo run -p felixo-fontes --example fonte_exemplo -- <pasta de manifestos>`

use std::fs;
use std::path::{Component, Path, PathBuf};

use felixo_fontes::{Deteccao, ErroFonte, Fonte, JogoDetectado};
use serde::Deserialize;

const ID_FONTE: &str = "exemplo";

struct Exemplo {
    /// A origem dos dados entra por fora: nos testes, é uma pasta temporária.
    manifestos: PathBuf,
}

#[derive(Deserialize)]
struct Manifesto {
    nome: String,
    pasta: PathBuf,
    executavel: Option<PathBuf>,
}

impl Fonte for Exemplo {
    fn id(&self) -> &'static str {
        ID_FONTE
    }

    fn nome(&self) -> &'static str {
        "Loja de exemplo"
    }

    fn detectar(&self) -> Deteccao {
        let mut resultado = Deteccao::default();
        let entradas = match fs::read_dir(&self.manifestos) {
            Ok(entradas) => entradas,
            // Loja não instalada é lista vazia, não erro.
            Err(erro) if erro.kind() == std::io::ErrorKind::NotFound => return resultado,
            Err(erro) => {
                resultado
                    .avisos
                    .push(format!("{}: {erro}", self.manifestos.display()));
                return resultado;
            }
        };
        for arquivo in entradas.flatten().map(|entrada| entrada.path()) {
            if arquivo
                .extension()
                .is_none_or(|extensao| extensao != "json")
            {
                continue;
            }
            match ler_jogo(&arquivo) {
                Ok(jogo) => resultado.jogos.push(jogo),
                // Um arquivo ruim vira aviso e não derruba os outros jogos.
                Err(motivo) => resultado
                    .avisos
                    .push(format!("{}: {motivo}", arquivo.display())),
            }
        }
        resultado.jogos.sort_by_key(|jogo| jogo.nome.to_lowercase());
        resultado
    }

    fn abrir(&self, _id_externo: &str) -> Result<(), ErroFonte> {
        // Esta loja não tem launcher: a biblioteca abre pelo `executavel`.
        Err(ErroFonte::SemLauncher)
    }

    fn pastas_observadas(&self) -> Vec<PathBuf> {
        if self.manifestos.is_dir() {
            vec![self.manifestos.clone()]
        } else {
            Vec::new()
        }
    }
}

/// Lê um manifesto e confere tudo o que vai virar identificador ou caminho.
fn ler_jogo(arquivo: &Path) -> Result<JogoDetectado, String> {
    let id = arquivo
        .file_stem()
        .and_then(|nome| nome.to_str())
        .filter(|id| !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()))
        .ok_or("o identificador precisa ter só dígitos")?;
    let texto = fs::read_to_string(arquivo).map_err(|erro| erro.to_string())?;
    let manifesto: Manifesto = serde_json::from_str(&texto).map_err(|erro| erro.to_string())?;

    let pasta = manifesto.pasta;
    if !pasta.is_absolute()
        || pasta
            .components()
            .any(|parte| parte == Component::ParentDir)
    {
        return Err("a pasta precisa ser um caminho absoluto, sem `..`".to_owned());
    }
    // O executável só pode ser um caminho para dentro da pasta do jogo.
    // shortcut: não resolve links simbólicos; compare caminhos reais se a loja usar links.
    let executavel = match manifesto.executavel {
        Some(relativo) => {
            if !relativo
                .components()
                .all(|parte| matches!(parte, Component::Normal(_)))
            {
                return Err("o executável precisa ficar dentro da pasta do jogo".to_owned());
            }
            Some(pasta.join(relativo))
        }
        None => None,
    };

    Ok(JogoDetectado {
        fonte: ID_FONTE.to_owned(),
        id_externo: id.to_owned(),
        nome: manifesto.nome,
        // Disco desconectado: o jogo continua na lista, só fica indisponível.
        disponivel: pasta.is_dir(),
        pasta: Some(pasta),
        executavel,
        tamanho_bytes: None,
    })
}

fn main() {
    let Some(manifestos) = std::env::args_os().nth(1) else {
        eprintln!("uso: fonte_exemplo <pasta de manifestos>");
        std::process::exit(2);
    };
    let fonte = Exemplo {
        manifestos: manifestos.into(),
    };
    let deteccao = fonte.detectar();
    for jogo in &deteccao.jogos {
        println!(
            "{}  {}  disponível: {}",
            jogo.id_externo, jogo.nome, jogo.disponivel
        );
    }
    for aviso in &deteccao.avisos {
        eprintln!("aviso: {aviso}");
    }
}
