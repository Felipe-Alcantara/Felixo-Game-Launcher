//! Contrato entre o núcleo e a interface: os tipos que atravessam a ponte do Tauri.
//!
//! Vivem fora do shell porque o executável de teste de um crate Tauri não abre no Windows
//! (falta o manifesto do Common Controls v6), e este contrato precisa de teste em todo sistema.
//! Os nomes aqui espelham `ui/src/api.ts`: mudar um lado exige mudar o outro.

use std::io::ErrorKind;

pub mod registro;

use felixo_biblioteca::{ErroBiblioteca, Resumo};
use felixo_fontes::{fontes_do_sistema, Aviso, Configuracao, Deteccao, ErroFonte};
use registro::Nivel;
use serde::Serialize;

/// Erro enviado à interface como `{ "codigo": "...", "detalhe": "..." }`.
#[derive(Debug, Serialize)]
#[serde(tag = "codigo", content = "detalhe", rename_all = "snake_case")]
pub enum ErroApp {
    /// Sem detalhe: o texto do banco ou do disco é interno e fica só no registro.
    Biblioteca,
    JogoNaoEncontrado,
    JogoIndisponivel,
    FonteDesconhecida(String),
    PastaInvalida(String),
    /// Falha do sistema ao iniciar o jogo, sem causa reconhecida.
    Abrir(String),
    SemLauncher,
    ExecutavelAusente(String),
    ExecutavelForaDaPasta(String),
    SemPermissao,
    /// O antivírus ou uma política do sistema não deixou o programa rodar.
    BloqueadoPeloSistema,
    Interno(String),
    EntradaMuitoLonga,
}

/// Maior busca aceita da interface, em bytes. Nenhum nome de jogo chega perto disso.
pub const LIMITE_DA_BUSCA: usize = 256;
/// Maior caminho de pasta aceito, em bytes (o `PATH_MAX` do Linux).
pub const LIMITE_DO_CAMINHO: usize = 4096;

/// A interface é uma fronteira de confiança: o que passa do limite é recusado, não cortado.
pub fn limitar(texto: &str, limite: usize) -> Result<&str, ErroApp> {
    if texto.len() > limite {
        return Err(ErroApp::EntradaMuitoLonga);
    }
    Ok(texto)
}

impl From<ErroBiblioteca> for ErroApp {
    fn from(erro: ErroBiblioteca) -> Self {
        // O que a tela mostra também fica registrado; o que ela não mostra é tratado abaixo.
        if matches!(
            erro,
            ErroBiblioteca::Fonte(_) | ErroBiblioteca::PastaInvalida(_)
        ) {
            registro::registrar(Nivel::Erro, &format!("comando falhou: {erro}"));
        }
        match erro {
            ErroBiblioteca::JogoNaoEncontrado => Self::JogoNaoEncontrado,
            ErroBiblioteca::JogoIndisponivel => Self::JogoIndisponivel,
            ErroBiblioteca::FonteDesconhecida(fonte) => Self::FonteDesconhecida(fonte),
            ErroBiblioteca::PastaInvalida(motivo) => Self::PastaInvalida(motivo),
            ErroBiblioteca::Fonte(erro) => Self::from(erro),
            outro => {
                registro::registrar(Nivel::Erro, &format!("erro da biblioteca: {outro}"));
                Self::Biblioteca
            }
        }
    }
}

impl From<ErroFonte> for ErroApp {
    fn from(erro: ErroFonte) -> Self {
        match erro {
            ErroFonte::SemLauncher => Self::SemLauncher,
            ErroFonte::ExecutavelAusente(caminho) => {
                Self::ExecutavelAusente(caminho.display().to_string())
            }
            ErroFonte::ExecutavelForaDaPasta(caminho) => {
                Self::ExecutavelForaDaPasta(caminho.display().to_string())
            }
            ErroFonte::Abrir(erro) if bloqueado_pelo_sistema(&erro) => Self::BloqueadoPeloSistema,
            ErroFonte::Abrir(erro) if erro.kind() == ErrorKind::PermissionDenied => {
                Self::SemPermissao
            }
            ErroFonte::Abrir(erro) => Self::Abrir(erro.to_string()),
            outro @ ErroFonte::IdInvalido(_) => Self::Abrir(outro.to_string()),
        }
    }
}

/// Códigos do Windows: vírus detectado (225), arquivo removido pelo antivírus (226) e bloqueio
/// por política de grupo (1260).
fn bloqueado_pelo_sistema(erro: &std::io::Error) -> bool {
    cfg!(windows) && matches!(erro.raw_os_error(), Some(225 | 226 | 1260))
}

/// Resultado de atualizar a biblioteca, somado sobre todas as fontes.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Atualizacao {
    pub detectados: usize,
    pub novos: usize,
    pub atualizados: usize,
    pub indisponiveis: usize,
    pub avisos: Vec<AvisoDaFonte>,
}

/// Um aviso com a fonte de onde veio: `{ "fonte": "steam", "codigo": "...", ... }`.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct AvisoDaFonte {
    pub fonte: String,
    #[serde(flatten)]
    pub aviso: Aviso,
}

impl Atualizacao {
    /// Soma o resultado de uma fonte. Cada aviso leva o id dela, para a interface mostrar de
    /// onde veio.
    pub fn somar(&mut self, fonte: &str, deteccao: &Deteccao, resumo: &Resumo) {
        // O que a biblioteca gravou: fora ficam as pastas que o usuário mandou ignorar.
        self.detectados += resumo.novos + resumo.atualizados;
        self.novos += resumo.novos;
        self.atualizados += resumo.atualizados;
        self.indisponiveis += resumo.indisponiveis;
        self.avisos
            .extend(deteccao.avisos.iter().map(|aviso| AvisoDaFonte {
                fonte: fonte.to_owned(),
                aviso: aviso.clone(),
            }));
    }
}

/// Uma fonte que a biblioteca consulta, para a tela mostrar o nome certo de cada loja.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct InfoDaFonte {
    pub id: String,
    pub nome: String,
}

/// As fontes do aplicativo, na ordem em que são consultadas.
pub fn listar_fontes() -> Vec<InfoDaFonte> {
    fontes_do_sistema(&Configuracao::default())
        .iter()
        .map(|fonte| InfoDaFonte {
            id: fonte.id().to_owned(),
            nome: fonte.nome().to_owned(),
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use felixo_fontes::JogoDetectado;
    use serde_json::json;

    use super::*;

    #[test]
    fn erros_sem_detalhe_viram_so_o_codigo() {
        let json = serde_json::to_value(ErroApp::JogoIndisponivel).unwrap();
        assert_eq!(json, json!({ "codigo": "jogo_indisponivel" }));
        let json = serde_json::to_value(ErroApp::JogoNaoEncontrado).unwrap();
        assert_eq!(json, json!({ "codigo": "jogo_nao_encontrado" }));
    }

    #[test]
    fn erros_com_detalhe_levam_codigo_e_detalhe() {
        let json = serde_json::to_value(ErroApp::Interno("falhou".into())).unwrap();
        assert_eq!(json, json!({ "codigo": "interno", "detalhe": "falhou" }));
    }

    #[test]
    fn erros_da_biblioteca_sao_traduzidos_para_os_codigos_da_tela() {
        let de = |erro: ErroBiblioteca| serde_json::to_value(ErroApp::from(erro)).unwrap();
        assert_eq!(
            de(ErroBiblioteca::JogoIndisponivel),
            json!({ "codigo": "jogo_indisponivel" })
        );
        assert_eq!(
            de(ErroBiblioteca::JogoNaoEncontrado),
            json!({ "codigo": "jogo_nao_encontrado" })
        );
        assert_eq!(
            de(ErroBiblioteca::FonteDesconhecida("x".into())),
            json!({ "codigo": "fonte_desconhecida", "detalhe": "x" })
        );
        assert_eq!(
            de(ErroBiblioteca::PastaInvalida("não existe".into())),
            json!({ "codigo": "pasta_invalida", "detalhe": "não existe" })
        );
        let da_fonte = de(ErroBiblioteca::Fonte(ErroFonte::IdInvalido("1;2".into())));
        assert_eq!(da_fonte["codigo"], "abrir");
        // Banco, disco e versão futura não levam texto interno para a tela.
        let interno = std::io::Error::other("tabela jogos em C:/x");
        for erro in [
            ErroBiblioteca::Pasta(interno),
            ErroBiblioteca::VersaoFutura(9),
        ] {
            assert_eq!(de(erro), json!({ "codigo": "biblioteca" }));
        }
    }

    #[test]
    fn cada_falha_ao_abrir_tem_o_seu_codigo() {
        let codigo =
            |erro: ErroFonte| serde_json::to_value(ErroApp::from(erro)).unwrap()["codigo"].clone();
        let do_sistema = |tipo: ErrorKind| ErroFonte::Abrir(tipo.into());

        assert_eq!(codigo(ErroFonte::SemLauncher), "sem_launcher");
        assert_eq!(
            codigo(ErroFonte::ExecutavelAusente("x.exe".into())),
            "executavel_ausente"
        );
        assert_eq!(
            codigo(ErroFonte::ExecutavelForaDaPasta("x.exe".into())),
            "executavel_fora_da_pasta"
        );
        assert_eq!(
            codigo(do_sistema(ErrorKind::PermissionDenied)),
            "sem_permissao"
        );
        assert_eq!(codigo(do_sistema(ErrorKind::Other)), "abrir");
        if cfg!(windows) {
            let antivirus = ErroFonte::Abrir(std::io::Error::from_raw_os_error(225));
            assert_eq!(codigo(antivirus), "bloqueado_pelo_sistema");
        }
    }

    #[test]
    fn entrada_acima_do_limite_e_recusada() {
        assert_eq!(limitar("", LIMITE_DA_BUSCA).unwrap(), "");
        let no_limite = "a".repeat(LIMITE_DA_BUSCA);
        assert_eq!(limitar(&no_limite, LIMITE_DA_BUSCA).unwrap(), no_limite);
        let erro = limitar(&"a".repeat(LIMITE_DA_BUSCA + 1), LIMITE_DA_BUSCA).unwrap_err();
        assert_eq!(
            serde_json::to_value(erro).unwrap(),
            json!({ "codigo": "entrada_muito_longa" })
        );
    }

    #[test]
    fn ordem_desconhecida_e_recusada_na_entrada() {
        assert!(serde_json::from_str::<felixo_biblioteca::Ordem>("\"; DROP\"").is_err());
    }

    #[test]
    fn a_tela_recebe_id_e_nome_de_cada_fonte_sem_repetir() {
        let fontes = listar_fontes();

        assert!(fontes.iter().any(|f| f.id == "steam" && f.nome == "Steam"));
        let mut ids: Vec<_> = fontes.iter().map(|f| f.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), fontes.len());
        let json = serde_json::to_value(&fontes[0]).unwrap();
        assert_eq!(json, json!({ "id": fontes[0].id, "nome": fontes[0].nome }));
    }

    #[test]
    fn atualizacao_tem_os_campos_que_a_tela_le() {
        let json = serde_json::to_value(Atualizacao::default()).unwrap();
        assert_eq!(
            json,
            json!({
                "detectados": 0, "novos": 0, "atualizados": 0,
                "indisponiveis": 0, "avisos": []
            })
        );
    }

    fn deteccao(jogos: usize, avisos: &[&str]) -> Deteccao {
        Deteccao {
            jogos: (0..jogos)
                .map(|i| JogoDetectado {
                    fonte: "x".into(),
                    id_externo: i.to_string(),
                    nome: format!("Jogo {i}"),
                    pasta: None,
                    executavel: None,
                    tamanho_bytes: None,
                    disponivel: true,
                })
                .collect(),
            avisos: avisos
                .iter()
                .map(|arquivo| Aviso::ArquivoInvalido {
                    arquivo: (*arquivo).to_owned(),
                })
                .collect(),
            tempos: Vec::new(),
        }
    }

    #[test]
    fn somar_acumula_as_fontes_e_marca_de_onde_veio_cada_aviso() {
        let mut total = Atualizacao::default();

        let resumo = Resumo {
            novos: 2,
            atualizados: 1,
            indisponiveis: 1,
        };
        total.somar("steam", &deteccao(3, &["a.acf"]), &resumo);
        let resumo = Resumo {
            novos: 0,
            atualizados: 4,
            indisponiveis: 0,
        };
        total.somar("epic", &deteccao(4, &["b.item", "c.item"]), &resumo);

        assert_eq!(total.detectados, 7);
        assert_eq!(
            (total.novos, total.atualizados, total.indisponiveis),
            (2, 5, 1)
        );
        let origens: Vec<_> = total.avisos.iter().map(|a| a.fonte.as_str()).collect();
        assert_eq!(origens, ["steam", "epic", "epic"]);
        assert_eq!(
            serde_json::to_value(&total.avisos[0]).unwrap(),
            json!({ "fonte": "steam", "codigo": "arquivo_invalido", "arquivo": "a.acf" })
        );
    }
}
