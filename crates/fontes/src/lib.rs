//! Detecção de jogos instalados em lojas e launchers.
//!
//! Cada loja é uma [`Fonte`]. Só este crate lê os arquivos das lojas; o restante do
//! aplicativo recebe [`JogoDetectado`] já normalizado (veja `docs/ARQUITETURA.md`).

mod abertura;
pub mod avulsos;
mod configuracao;
mod consolidar;
pub mod epic;
mod erro;
pub mod gog;
mod modelo;
pub mod pasta_de_jogo;
pub mod registro;
pub mod steam;
pub mod vdf;

use std::path::PathBuf;

pub use abertura::{abrir_executavel, exigir_dentro_da_pasta};
pub use configuracao::Configuracao;
pub use consolidar::{detectar_todas, ResultadoDaFonte};
pub use erro::ErroFonte;
pub use modelo::{Aviso, Deteccao, JogoDetectado};

/// Contrato de uma loja ou launcher. `Send + Sync` porque a detecção roda fora da thread da tela.
pub trait Fonte: Send + Sync {
    /// Identificador estável, gravado na biblioteca (por exemplo, `steam`).
    fn id(&self) -> &'static str;

    /// Nome para mostrar ao usuário.
    fn nome(&self) -> &'static str;

    /// Procura os jogos instalados. Loja não instalada devolve lista vazia, não erro;
    /// problemas parciais (disco ausente, arquivo corrompido) vão em [`Deteccao::avisos`].
    fn detectar(&self) -> Deteccao;

    /// Abre o jogo pelo launcher original, a partir do identificador dentro da fonte.
    ///
    /// Fonte sem launcher (ou com o launcher ausente) devolve [`ErroFonte::SemLauncher`]; a
    /// biblioteca então abre pelo executável do jogo, se a fonte o informou.
    fn abrir(&self, id_externo: &str) -> Result<(), ErroFonte>;

    /// Fonte que adivinha pelas pastas em vez de ler o que uma loja registrou (avulsos,
    /// varredura, emuladores). Quando uma fonte de loja e uma genérica acham o mesmo jogo, vale
    /// a de loja.
    fn generica(&self) -> bool {
        false
    }

    /// Pastas que o observador vigia para saber que a lista de jogos mudou (por exemplo, a dos
    /// manifestos da loja). Só as que existem agora e só um nível: ver um jogo ser baixado não
    /// exige vigiar os arquivos dele. O padrão é não vigiar nada.
    fn pastas_observadas(&self) -> Vec<PathBuf> {
        Vec::new()
    }
}

/// As fontes que o aplicativo consulta neste computador. Adicionar uma loja nova é acrescentar
/// uma linha aqui; o resto do aplicativo não precisa conhecê-la.
pub fn fontes_do_sistema(configuracao: &Configuracao) -> Vec<Box<dyn Fonte>> {
    vec![
        Box::new(steam::Steam::do_sistema()),
        Box::new(epic::Epic::do_sistema()),
        Box::new(gog::Gog::do_sistema()),
        Box::new(avulsos::Avulsos::com_pastas(
            configuracao.pastas_avulsas.clone(),
        )),
    ]
}

#[cfg(test)]
mod testes {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn cada_fonte_do_sistema_tem_id_e_nome_unicos_e_nao_vazios() {
        let fontes = fontes_do_sistema(&Configuracao::default());
        let ids: HashSet<_> = fontes.iter().map(|f| f.id()).collect();
        assert_eq!(ids.len(), fontes.len(), "dois ids iguais");
        assert!(fontes
            .iter()
            .all(|f| !f.id().is_empty() && !f.nome().is_empty()));
    }
}
