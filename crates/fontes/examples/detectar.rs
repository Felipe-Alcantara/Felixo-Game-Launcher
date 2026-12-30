//! Mostra o que cada fonte detecta neste computador, sem abrir o aplicativo.
//!
//! Uso: `cargo run -p felixo-fontes --example detectar [pasta de jogos avulsos ...]`

use std::path::PathBuf;

use felixo_fontes::{detectar_todas, fontes_do_sistema, Configuracao};

fn main() {
    let configuracao = Configuracao {
        pastas_avulsas: std::env::args_os().skip(1).map(PathBuf::from).collect(),
    };
    let fontes = fontes_do_sistema(&configuracao);
    for resultado in detectar_todas(&fontes) {
        let deteccao = resultado.deteccao;
        let mut jogos = deteccao.jogos;
        jogos.sort_by_key(|jogo| std::cmp::Reverse(jogo.tamanho_bytes));

        println!("== {} ({} jogo(s))", resultado.nome, jogos.len());
        for jogo in &jogos {
            let tamanho = jogo
                .tamanho_bytes
                .map_or_else(|| "?".to_owned(), |b| format!("{:.1}", b as f64 / 1e9));
            let situacao = if jogo.disponivel {
                ""
            } else {
                " [indisponível]"
            };
            let programa = jogo
                .executavel
                .as_ref()
                .map_or_else(String::new, |exe| format!("  -> {}", exe.display()));
            println!(
                "{tamanho:>7} GB | {:<12} | {}{situacao}{programa}",
                jogo.id_externo, jogo.nome
            );
        }
        for aviso in &deteccao.avisos {
            println!("aviso: {aviso:?}");
        }
        println!();
    }
}
