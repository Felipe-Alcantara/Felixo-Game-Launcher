//! Mostra o que cada fonte detecta neste computador, sem abrir o aplicativo.
//!
//! Uso: `cargo run -p felixo-fontes --example detectar`

use felixo_fontes::fontes_do_sistema;

fn main() {
    for fonte in fontes_do_sistema() {
        let resultado = fonte.detectar();
        let mut jogos = resultado.jogos;
        jogos.sort_by_key(|jogo| std::cmp::Reverse(jogo.tamanho_bytes));

        println!("== {} ({} jogo(s))", fonte.nome(), jogos.len());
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
        for aviso in &resultado.avisos {
            println!("aviso: {aviso}");
        }
        println!();
    }
}
