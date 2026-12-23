//! Leitura do registro do Windows, escondida atrás de tipos simples.
//!
//! As fontes que dependem do registro (GOG, Ubisoft, Rockstar, EA e a lista de desinstalação)
//! recebem as chaves já lidas. Assim a regra de cada loja é função pura e testável em qualquer
//! sistema; só `ler_chaves` toca o registro, e fora do Windows ela devolve lista vazia.

use std::collections::HashMap;

/// Uma subchave do registro e os valores de texto dela.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChaveLida {
    /// Nome da subchave (por exemplo, o id do jogo).
    pub nome: String,
    /// Valores de texto (`REG_SZ` e `REG_EXPAND_SZ`) pelo nome do valor. Outros tipos ficam de fora.
    pub valores: HashMap<String, String>,
}

impl ChaveLida {
    /// O valor de texto, ignorando maiúsculas no nome e valores em branco: o registro do
    /// Windows não diferencia caixa, e as lojas não são consistentes (`InstallDir`, `installdir`).
    pub fn texto(&self, nome: &str) -> Option<&str> {
        self.valores
            .iter()
            .find(|(chave, _)| chave.eq_ignore_ascii_case(nome))
            .map(|(_, valor)| valor.trim())
            .filter(|valor| !valor.is_empty())
    }
}

/// Onde começa o caminho: a máquina inteira ou só o usuário atual.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Raiz {
    Maquina,
    Usuario,
}

/// Uma função que lê um conjunto de chaves. É o que cada fonte guarda: o computador usa a
/// leitura do registro e os testes entregam chaves fabricadas.
pub type Leitor = Box<dyn Fn() -> Vec<ChaveLida> + Send + Sync>;

/// Leitor das subchaves de `caminho` (por exemplo, `SOFTWARE\WOW6432Node\GOG.com\Games`).
pub fn leitor_do_registro(raiz: Raiz, caminho: &'static str) -> Leitor {
    Box::new(move || ler_chaves(raiz, caminho))
}

/// Lê as subchaves de `caminho` com os valores de texto de cada uma. Caminho ausente (loja não
/// instalada) devolve lista vazia, não erro.
#[cfg(windows)]
pub fn ler_chaves(raiz: Raiz, caminho: &str) -> Vec<ChaveLida> {
    use winreg::enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use winreg::types::FromRegValue;
    use winreg::RegKey;

    let base = match raiz {
        Raiz::Maquina => RegKey::predef(HKEY_LOCAL_MACHINE),
        Raiz::Usuario => RegKey::predef(HKEY_CURRENT_USER),
    };
    let Ok(pai) = base.open_subkey(caminho) else {
        return Vec::new();
    };
    pai.enum_keys()
        .flatten()
        .filter_map(|nome| {
            let filha = pai.open_subkey(&nome).ok()?;
            let valores = filha
                .enum_values()
                .flatten()
                .filter_map(|(chave, valor)| {
                    String::from_reg_value(&valor)
                        .ok()
                        .map(|texto| (chave, texto))
                })
                .collect();
            Some(ChaveLida { nome, valores })
        })
        .collect()
}

#[cfg(not(windows))]
pub fn ler_chaves(_raiz: Raiz, _caminho: &str) -> Vec<ChaveLida> {
    Vec::new()
}

const CAMINHOS_DE_DESINSTALACAO: [(Raiz, &str); 3] = [
    (
        Raiz::Maquina,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    ),
    (
        Raiz::Maquina,
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ),
    (
        Raiz::Usuario,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    ),
];

/// Leitor das entradas de "Aplicativos instalados" do Windows (as 64 e 32 bits da máquina e as
/// do usuário). Muitas lojas registram cada jogo aqui, com `DisplayName`, `Publisher` e
/// `InstallLocation`.
pub fn leitor_de_desinstalacao() -> Leitor {
    Box::new(|| {
        CAMINHOS_DE_DESINSTALACAO
            .iter()
            .flat_map(|(raiz, caminho)| ler_chaves(*raiz, caminho))
            .collect()
    })
}

/// Atalho para montar uma chave nos testes das fontes.
#[cfg(test)]
pub(crate) fn chave(nome: &str, valores: &[(&str, &str)]) -> ChaveLida {
    ChaveLida {
        nome: nome.to_owned(),
        valores: valores
            .iter()
            .map(|(chave, valor)| ((*chave).to_owned(), (*valor).to_owned()))
            .collect(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn texto_ignora_caixa_do_nome_e_valor_em_branco() {
        let c = chave("x", &[("InstallDir", " C:\\Jogo "), ("Vazio", "   ")]);

        assert_eq!(c.texto("installdir"), Some("C:\\Jogo"));
        assert_eq!(c.texto("INSTALLDIR"), Some("C:\\Jogo"));
        assert_eq!(c.texto("Vazio"), None);
        assert_eq!(c.texto("naoexiste"), None);
    }

    #[cfg(not(windows))]
    #[test]
    fn fora_do_windows_nao_ha_registro() {
        assert!(ler_chaves(Raiz::Maquina, "SOFTWARE\\Qualquer").is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn caminho_inexistente_no_registro_e_lista_vazia() {
        assert!(ler_chaves(Raiz::Maquina, "SOFTWARE\\Felixo\\NaoExiste\\123").is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn le_subchaves_reais_do_windows() {
        // O Windows sempre tem `CurrentVersion` com valores de texto como `ProductName`.
        let chaves = ler_chaves(Raiz::Maquina, "SOFTWARE\\Microsoft\\Windows NT");
        let versao = chaves.iter().find(|c| c.nome == "CurrentVersion");

        assert!(
            versao.is_some_and(|c| c.texto("ProductName").is_some()),
            "{chaves:?}"
        );
    }
}
