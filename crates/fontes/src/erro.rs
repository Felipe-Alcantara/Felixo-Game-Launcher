use std::io;
use std::path::PathBuf;

/// Falhas ao agir sobre uma fonte.
#[derive(Debug, thiserror::Error)]
pub enum ErroFonte {
    #[error("identificador de jogo inválido: {0:?}")]
    IdInvalido(String),

    #[error("não foi possível abrir o jogo: {0}")]
    Abrir(#[source] io::Error),

    /// A fonte não tem launcher para abrir o jogo (ou ele não está instalado). Não é uma falha
    /// do jogo: quem chama pode tentar o executável, como manda a abertura híbrida.
    #[error("não há um launcher para abrir este jogo")]
    SemLauncher,

    #[error("o executável do jogo não existe mais: {}", .0.display())]
    ExecutavelAusente(PathBuf),

    #[error("o executável fica fora da pasta do jogo: {}", .0.display())]
    ExecutavelForaDaPasta(PathBuf),
}
