//! Fonte GOG: lê o registro do Windows (`GOG.com\Games`) e os `goggame-<id>.info` de cada jogo.
//!
//! Estado da verificação (`docs/FONTES-DE-JOGOS.md`): os nomes dos valores do registro e o
//! formato do `.info` vêm da documentação e de relatos da comunidade. Este computador não tem o
//! GOG Galaxy, então a leitura **não foi conferida contra uma instalação real**.
//!
//! A GOG não tem protocolo para abrir um jogo sem o Galaxy aberto; por isso `abrir` devolve
//! `SemLauncher` e a biblioteca abre pelo executável (abertura híbrida, decisão 3).

use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::pasta_de_jogo::{caminho_do_manifesto, dentro_da_pasta};
use crate::registro::{leitor_do_registro, ChaveLida, Leitor, Raiz};
use crate::{Aviso, Deteccao, ErroFonte, Fonte, JogoDetectado};

const ID_FONTE: &str = "gog";
const CAMINHO_NO_REGISTRO: &str = r"SOFTWARE\WOW6432Node\GOG.com\Games";

pub struct Gog {
    leitor: Leitor,
}

impl Gog {
    pub fn do_sistema() -> Self {
        Self {
            leitor: leitor_do_registro(Raiz::Maquina, CAMINHO_NO_REGISTRO),
        }
    }

    /// Usa chaves já lidas; serve a testes.
    pub fn com_leitor(leitor: Leitor) -> Self {
        Self { leitor }
    }
}

impl Fonte for Gog {
    fn id(&self) -> &'static str {
        ID_FONTE
    }

    fn nome(&self) -> &'static str {
        "GOG"
    }

    fn detectar(&self) -> Deteccao {
        let mut resultado = Deteccao::default();
        for chave in (self.leitor)() {
            match jogo_da_chave(&chave) {
                Ok(Some(jogo)) => resultado.jogos.push(jogo),
                Ok(None) => {}
                Err(aviso) => resultado.avisos.push(aviso),
            }
        }
        resultado.jogos.sort_by_key(|jogo| jogo.nome.to_lowercase());
        resultado
    }

    fn abrir(&self, _id_externo: &str) -> Result<(), ErroFonte> {
        Err(ErroFonte::SemLauncher)
    }
}

/// Os campos do `goggame-<id>.info` que interessam.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Info {
    game_id: Option<String>,
    root_game_id: Option<String>,
    name: Option<String>,
    play_tasks: Option<Vec<Tarefa>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tarefa {
    is_primary: Option<bool>,
    path: Option<String>,
}

/// `Ok(None)` quando a chave existe mas não é um jogo (conteúdo extra).
fn jogo_da_chave(chave: &ChaveLida) -> Result<Option<JogoDetectado>, Aviso> {
    // Conteúdo extra (DLC) declara de qual jogo depende.
    if chave.texto("dependsOn").is_some() {
        return Ok(None);
    }
    let id = chave.texto("gameID").unwrap_or(&chave.nome);
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Aviso::IdInvalido {
            arquivo: chave.nome.clone(),
        });
    }
    let Some(pasta) = chave.texto("path").map(PathBuf::from) else {
        return Err(Aviso::CamposAusentes {
            arquivo: chave.nome.clone(),
        });
    };

    // O `.info` na pasta do jogo completa o que o registro não diz (nome, programa principal).
    let info = ler_info(&pasta, id);
    if info
        .as_ref()
        .and_then(|i| i.root_game_id.as_deref())
        .is_some_and(|raiz| raiz != id)
    {
        return Ok(None);
    }
    let nome = chave
        .texto("gameName")
        .map(str::to_owned)
        .or_else(|| info.as_ref().and_then(|i| i.name.clone()));
    let Some(nome) = nome else {
        return Err(Aviso::CamposAusentes {
            arquivo: chave.nome.clone(),
        });
    };
    // O registro traz caminho absoluto; o que apontar para fora da instalação não vale.
    let executavel = ["exe", "launchCommand"]
        .into_iter()
        .filter_map(|campo| chave.texto(campo))
        .find_map(|texto| caminho_do_manifesto(&pasta, texto))
        .or_else(|| info.as_ref().and_then(|i| programa_principal(i, &pasta)));

    Ok(Some(JogoDetectado {
        fonte: ID_FONTE.to_owned(),
        id_externo: id.to_owned(),
        nome,
        executavel,
        tamanho_bytes: None,
        disponivel: pasta.is_dir(),
        pasta: Some(pasta),
    }))
}

fn ler_info(pasta: &Path, id: &str) -> Option<Info> {
    let texto = fs::read_to_string(pasta.join(format!("goggame-{id}.info"))).ok()?;
    let info: Info = serde_json::from_str(texto.trim_start_matches('\u{feff}')).ok()?;
    // Um `.info` de outro jogo na mesma pasta não vale.
    (info.game_id.as_deref().is_none_or(|g| g == id)).then_some(info)
}

fn programa_principal(info: &Info, pasta: &Path) -> Option<PathBuf> {
    info.play_tasks
        .as_ref()?
        .iter()
        .find(|tarefa| tarefa.is_primary == Some(true))
        .and_then(|tarefa| tarefa.path.as_deref())
        .and_then(|relativo| dentro_da_pasta(pasta, relativo))
}

#[cfg(test)]
mod testes {
    use tempfile::TempDir;

    use super::*;
    use crate::registro::chave;

    fn fonte(chaves: Vec<ChaveLida>) -> Gog {
        Gog::com_leitor(Box::new(move || chaves.clone()))
    }

    #[test]
    fn detecta_o_jogo_pelo_registro() {
        let tmp = TempDir::new().unwrap();
        let pasta = tmp.path().join("Witcher");
        fs::create_dir_all(&pasta).unwrap();
        let exe = pasta.join("witcher.exe");
        let c = chave(
            "1207658930",
            &[
                ("gameID", "1207658930"),
                ("gameName", "The Witcher: Enhanced Edition"),
                ("path", pasta.to_str().unwrap()),
                ("exe", exe.to_str().unwrap()),
            ],
        );

        let resultado = fonte(vec![c]).detectar();

        assert!(resultado.avisos.is_empty(), "{:?}", resultado.avisos);
        let jogo = &resultado.jogos[0];
        assert_eq!(jogo.fonte, "gog");
        assert_eq!(jogo.id_externo, "1207658930");
        assert_eq!(jogo.nome, "The Witcher: Enhanced Edition");
        assert_eq!(jogo.executavel.as_deref(), Some(exe.as_path()));
        assert!(jogo.disponivel);
    }

    #[test]
    fn executavel_do_registro_fora_da_pasta_e_ignorado() {
        let tmp = TempDir::new().unwrap();
        let pasta = tmp.path().join("Jogo");
        fs::create_dir_all(&pasta).unwrap();
        let fora = tmp.path().join("outro.exe");
        let subindo = pasta.join("..").join("outro.exe");
        for exe in [
            fora.to_str().unwrap(),
            subindo.to_str().unwrap(),
            "../outro.exe",
        ] {
            let c = chave(
                "42",
                &[
                    ("gameName", "Jogo"),
                    ("path", pasta.to_str().unwrap()),
                    ("exe", exe),
                    ("launchCommand", exe),
                ],
            );
            assert_eq!(fonte(vec![c]).detectar().jogos[0].executavel, None, "{exe}");
        }
    }

    #[test]
    fn pasta_ausente_deixa_o_jogo_indisponivel() {
        let tmp = TempDir::new().unwrap();
        let c = chave(
            "42",
            &[
                ("gameName", "Jogo"),
                ("path", tmp.path().join("sumiu").to_str().unwrap()),
            ],
        );

        let resultado = fonte(vec![c]).detectar();

        assert_eq!(resultado.jogos.len(), 1);
        assert!(!resultado.jogos[0].disponivel);
    }

    #[test]
    fn ignora_conteudo_extra_que_depende_de_outro_jogo() {
        let c = chave(
            "99",
            &[
                ("gameName", "Expansão"),
                ("path", "/x"),
                ("dependsOn", "1207658930"),
            ],
        );

        assert!(fonte(vec![c]).detectar().jogos.is_empty());
    }

    #[test]
    fn o_info_da_pasta_completa_nome_e_programa_principal() {
        let tmp = TempDir::new().unwrap();
        let pasta = tmp.path().join("Jogo");
        fs::create_dir_all(&pasta).unwrap();
        fs::write(
            pasta.join("goggame-77.info"),
            r#"{"gameId":"77","name":"Jogo do Info","playTasks":[
                 {"isPrimary":false,"path":"ajuda.exe"},
                 {"isPrimary":true,"path":"bin/jogo.exe"}]}"#,
        )
        .unwrap();
        let c = chave("77", &[("path", pasta.to_str().unwrap())]);

        let resultado = fonte(vec![c]).detectar();

        let jogo = &resultado.jogos[0];
        assert_eq!(jogo.nome, "Jogo do Info");
        assert_eq!(jogo.executavel, Some(pasta.join("bin/jogo.exe")));
    }

    #[test]
    fn info_que_aponta_para_fora_da_pasta_nao_vira_executavel() {
        let tmp = TempDir::new().unwrap();
        let pasta = tmp.path().join("Jogo");
        fs::create_dir_all(&pasta).unwrap();
        fs::write(
            pasta.join("goggame-77.info"),
            r#"{"gameId":"77","name":"Jogo","playTasks":[{"isPrimary":true,"path":"../fora.exe"}]}"#,
        )
        .unwrap();
        let c = chave("77", &[("path", pasta.to_str().unwrap())]);

        assert_eq!(fonte(vec![c]).detectar().jogos[0].executavel, None);
    }

    #[test]
    fn info_de_conteudo_extra_na_mesma_pasta_exclui_o_item() {
        let tmp = TempDir::new().unwrap();
        let pasta = tmp.path().join("Jogo");
        fs::create_dir_all(&pasta).unwrap();
        fs::write(
            pasta.join("goggame-88.info"),
            r#"{"gameId":"88","rootGameId":"77","name":"DLC"}"#,
        )
        .unwrap();
        let c = chave(
            "88",
            &[("gameName", "DLC"), ("path", pasta.to_str().unwrap())],
        );

        assert!(fonte(vec![c]).detectar().jogos.is_empty());
    }

    #[test]
    fn chave_sem_dados_minimos_vira_aviso() {
        let sem_pasta = chave("5", &[("gameName", "Sem Pasta")]);
        let sem_nome = chave("6", &[("path", "/x")]);
        let id_estranho = chave("abc", &[("gameName", "X"), ("path", "/x")]);

        let resultado = fonte(vec![sem_pasta, sem_nome, id_estranho]).detectar();

        assert!(resultado.jogos.is_empty());
        assert_eq!(resultado.avisos.len(), 3);
    }

    #[test]
    fn gog_nao_instalada_e_lista_vazia() {
        let resultado = fonte(Vec::new()).detectar();

        assert!(resultado.jogos.is_empty() && resultado.avisos.is_empty());
    }

    #[test]
    fn gog_nao_tem_launcher_e_a_biblioteca_abre_pelo_executavel() {
        assert!(matches!(
            fonte(Vec::new()).abrir("1"),
            Err(ErroFonte::SemLauncher)
        ));
    }
}
