//! Jogos que uma loja registra em "Aplicativos instalados" do Windows (chaves de desinstalação).
//!
//! Rockstar e EA não têm manifesto próprio: o que há de confiável é a entrada de desinstalação
//! com a publicadora e a pasta de instalação. A regra é comum às duas e fica aqui.

use std::path::PathBuf;

use crate::registro::ChaveLida;

/// Um jogo achado numa entrada de desinstalação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EntradaDeJogo {
    /// Nome da chave de registro: estável e único.
    pub id: String,
    pub nome: String,
    pub pasta: PathBuf,
}

/// As entradas da `publicadora` (trecho do nome, sem diferenciar maiúsculas) que têm pasta de
/// instalação, sem o próprio launcher da loja (`excluir`, trechos do nome).
///
/// Jogos da Steam também se registram aqui, com a publicadora do jogo (`Rockstar Games` para o
/// GTA V da Steam) e a chave `Steam App <id>`. Eles já vêm da fonte Steam, então ficam de fora:
/// a mesma fonte de loja não pode repetir o que outra loja já entrega.
pub(crate) fn jogos_da_publicadora(
    chaves: &[ChaveLida],
    publicadora: &str,
    excluir: &[&str],
) -> Vec<EntradaDeJogo> {
    let publicadora = publicadora.to_lowercase();
    let mut jogos: Vec<EntradaDeJogo> = chaves
        .iter()
        .filter_map(|chave| {
            let editora = chave.texto("Publisher")?.to_lowercase();
            let nome = chave.texto("DisplayName")?;
            let pasta = chave.texto("InstallLocation")?;
            let nome_em_minusculas = nome.to_lowercase();
            let valido = editora.contains(&publicadora)
                && !chave.nome.starts_with("Steam App ")
                && !pasta.to_lowercase().replace('\\', "/").contains("/steamapps/")
                && !excluir
                    .iter()
                    .any(|trecho| nome_em_minusculas.contains(&trecho.to_lowercase()));
            valido.then(|| EntradaDeJogo {
                id: chave.nome.clone(),
                nome: nome.to_owned(),
                pasta: PathBuf::from(pasta),
            })
        })
        .collect();
    jogos.sort_by(|a, b| (a.nome.to_lowercase(), &a.id).cmp(&(b.nome.to_lowercase(), &b.id)));
    // As entradas de 32 e 64 bits podem repetir o mesmo jogo.
    jogos.dedup_by(|a, b| a.id == b.id);
    jogos
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::registro::chave;

    fn entrada(nome_da_chave: &str, nome: &str, editora: &str, pasta: &str) -> ChaveLida {
        chave(
            nome_da_chave,
            &[
                ("DisplayName", nome),
                ("Publisher", editora),
                ("InstallLocation", pasta),
            ],
        )
    }

    #[test]
    fn acha_jogos_da_publicadora_com_pasta() {
        // Formato medido no Max Payne instalado neste computador.
        let chaves = [entrada(
            "{DREAM01D-MAXL-PAYN-0001-OBSCURE151A9}_is1",
            "Max Payne v.1.05",
            "Rockstar Games",
            r"C:\Program Files (x86)\Rockstar Games\Max Payne\",
        )];

        let jogos = jogos_da_publicadora(&chaves, "rockstar games", &[]);

        assert_eq!(jogos.len(), 1);
        assert_eq!(jogos[0].nome, "Max Payne v.1.05");
        assert_eq!(jogos[0].id, "{DREAM01D-MAXL-PAYN-0001-OBSCURE151A9}_is1");
    }

    #[test]
    fn ignora_outras_publicadoras_sem_pasta_e_o_launcher_da_loja() {
        let chaves = [
            entrada("a", "Outro Jogo", "Outra Editora", r"C:\Jogos\Outro"),
            entrada("b", "Sem Pasta", "Rockstar Games", ""),
            entrada("c", "Rockstar Games Launcher", "Rockstar Games", r"C:\Rockstar\Launcher"),
            entrada("d", "Rockstar Games Social Club", "Rockstar Games", r"C:\Rockstar\SC"),
            entrada("e", "Jogo Bom", "Rockstar Games", r"C:\Rockstar\Bom"),
        ];

        let jogos = jogos_da_publicadora(&chaves, "Rockstar", &["launcher", "social club"]);

        assert_eq!(jogos.iter().map(|j| j.nome.as_str()).collect::<Vec<_>>(), ["Jogo Bom"]);
    }

    #[test]
    fn jogo_da_steam_nao_conta_como_jogo_da_loja() {
        // Formato medido: o Rainbow Six da Steam leva a publicadora do jogo.
        let chaves = [
            entrada("Steam App 271590", "GTA V", "Rockstar Games", r"F:\Steam\steamapps\common\GTA V"),
            entrada("Qualquer", "GTA IV", "Rockstar Games", r"D:\SteamLibrary\steamapps\common\GTA IV"),
        ];

        assert!(jogos_da_publicadora(&chaves, "rockstar", &[]).is_empty());
    }

    #[test]
    fn entrada_repetida_nas_visoes_de_32_e_64_bits_aparece_uma_vez() {
        let uma = entrada("mesma", "Jogo", "Rockstar Games", r"C:\Jogo");

        let jogos = jogos_da_publicadora(&[uma.clone(), uma], "rockstar", &[]);

        assert_eq!(jogos.len(), 1);
    }
}
