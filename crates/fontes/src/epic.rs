//! Fonte Epic Games: lê os manifestos `*.item` que o Epic Games Launcher grava por jogo.
//!
//! Estado da verificação (`docs/FONTES-DE-JOGOS.md`): o formato abaixo vem da documentação do
//! launcher e de relatos da comunidade. Este computador não tem jogos instalados pela Epic, então
//! a leitura **não foi conferida contra um manifesto real**; os testes usam manifestos fabricados.

use std::fs;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

use crate::pasta_de_jogo::dentro_da_pasta;
use crate::{Aviso, Deteccao, ErroFonte, Fonte, JogoDetectado};

const ID_FONTE: &str = "epic";

pub struct Epic {
    pastas: Vec<PathBuf>,
}

impl Epic {
    /// Procura os manifestos onde o launcher os grava neste sistema.
    pub fn do_sistema() -> Self {
        Self {
            pastas: pastas_de_manifestos(),
        }
    }

    /// Usa pastas de manifestos já conhecidas; serve a testes.
    pub fn com_pastas(pastas: Vec<PathBuf>) -> Self {
        Self { pastas }
    }
}

/// Os campos do `.item` que interessam. O arquivo tem dezenas de outros; ignorá-los mantém a
/// leitura imune a campos novos.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Item {
    app_name: Option<String>,
    display_name: Option<String>,
    install_location: Option<String>,
    install_size: Option<u64>,
    launch_executable: Option<String>,
    main_game_app_name: Option<String>,
    #[serde(rename = "bIsIncompleteInstall")]
    instalacao_incompleta: Option<bool>,
}

impl Fonte for Epic {
    fn id(&self) -> &'static str {
        ID_FONTE
    }

    fn nome(&self) -> &'static str {
        "Epic Games"
    }

    fn detectar(&self) -> Deteccao {
        let mut resultado = Deteccao::default();
        for pasta in &self.pastas {
            ler_pasta(pasta, &mut resultado);
        }
        // O mesmo jogo não aparece duas vezes, mesmo que duas pastas de manifestos o listem.
        resultado.jogos.sort_by(|a, b| {
            (a.nome.to_lowercase(), &a.id_externo).cmp(&(b.nome.to_lowercase(), &b.id_externo))
        });
        resultado
            .jogos
            .dedup_by(|a, b| a.id_externo == b.id_externo);
        resultado
    }

    fn abrir(&self, id_externo: &str) -> Result<(), ErroFonte> {
        let url = url_de_abertura(id_externo)?;
        open::that_detached(url).map_err(ErroFonte::Abrir)
    }

    fn pastas_observadas(&self) -> Vec<PathBuf> {
        self.pastas.iter().filter(|p| p.is_dir()).cloned().collect()
    }
}

/// O id vira parte de uma URL: só caracteres de um nome interno da Epic, para ninguém injetar
/// outro destino nem parâmetros.
fn url_de_abertura(id: &str) -> Result<String, ErroFonte> {
    let valido = !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'));
    if !valido {
        return Err(ErroFonte::IdInvalido(id.to_owned()));
    }
    Ok(format!(
        "com.epicgames.launcher://apps/{id}?action=launch&silent=true"
    ))
}

fn ler_pasta(pasta: &Path, resultado: &mut Deteccao) {
    let entradas = match fs::read_dir(pasta) {
        Ok(entradas) => entradas,
        Err(erro) if erro.kind() == ErrorKind::NotFound => return, // Epic não instalada
        Err(erro) => {
            resultado.avisos.push(Aviso::LeituraFalhou {
                arquivo: pasta.display().to_string(),
                motivo: erro.to_string(),
            });
            return;
        }
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        if caminho.extension().is_none_or(|ext| ext != "item") {
            continue;
        }
        match ler_manifesto(&caminho) {
            Ok(Some(jogo)) => resultado.jogos.push(jogo),
            Ok(None) => {}
            Err(aviso) => resultado.avisos.push(aviso),
        }
    }
}

/// `Ok(None)` quando o item existe mas não é um jogo instalado (DLC, instalação incompleta).
fn ler_manifesto(arquivo: &Path) -> Result<Option<JogoDetectado>, Aviso> {
    let rotulo = arquivo
        .file_name()
        .map(|nome| nome.to_string_lossy().into_owned())
        .unwrap_or_default();
    // Os manifestos são UTF-8; ler em outra codificação corromperia os acentos dos nomes.
    let texto = fs::read_to_string(arquivo).map_err(|erro| Aviso::LeituraFalhou {
        arquivo: rotulo.clone(),
        motivo: erro.to_string(),
    })?;
    // O erro do JSON pode citar um trecho do manifesto: só o nome do arquivo segue adiante.
    let item: Item = serde_json::from_str(texto.trim_start_matches('\u{feff}')).map_err(|_| {
        Aviso::ArquivoInvalido {
            arquivo: rotulo.clone(),
        }
    })?;
    jogo_do_item(item, &rotulo)
}

fn jogo_do_item(item: Item, rotulo: &str) -> Result<Option<JogoDetectado>, Aviso> {
    if item.instalacao_incompleta == Some(true) {
        return Ok(None);
    }
    let (Some(app_name), Some(nome), Some(local)) =
        (item.app_name, item.display_name, item.install_location)
    else {
        return Err(Aviso::CamposAusentes {
            arquivo: rotulo.to_owned(),
        });
    };
    // Conteúdo extra (DLC) aponta para o jogo principal por outro AppName.
    if item
        .main_game_app_name
        .as_deref()
        .is_some_and(|principal| !principal.is_empty() && principal != app_name)
    {
        return Ok(None);
    }
    let pasta = PathBuf::from(local);
    // Vem de um arquivo de terceiros e vira a raiz do que pode ser aberto: nada de caminho
    // relativo, com `..` ou um disco inteiro.
    if !pasta.is_absolute()
        || pasta.parent().is_none()
        || pasta
            .components()
            .any(|parte| parte == Component::ParentDir)
    {
        return Err(Aviso::PastaSuspeita {
            arquivo: rotulo.to_owned(),
        });
    }
    let executavel = item
        .launch_executable
        .as_deref()
        .and_then(|relativo| dentro_da_pasta(&pasta, relativo));
    Ok(Some(JogoDetectado {
        fonte: ID_FONTE.to_owned(),
        id_externo: app_name,
        nome,
        executavel,
        tamanho_bytes: item.install_size.filter(|&bytes| bytes > 0),
        disponivel: pasta.is_dir(),
        pasta: Some(pasta),
    }))
}

#[cfg(windows)]
fn pastas_de_manifestos() -> Vec<PathBuf> {
    std::env::var_os("ProgramData")
        .map(|dados| vec![PathBuf::from(dados).join(r"Epic\EpicGamesLauncher\Data\Manifests")])
        .unwrap_or_default()
}

#[cfg(target_os = "macos")]
fn pastas_de_manifestos() -> Vec<PathBuf> {
    // Caminho do launcher no macOS segundo a documentação; não conferido neste projeto.
    std::env::var_os("HOME")
        .map(|casa| {
            vec![PathBuf::from(casa)
                .join("Library/Application Support/Epic/EpicGamesLauncher/Data/Manifests")]
        })
        .unwrap_or_default()
}

#[cfg(all(unix, not(target_os = "macos")))]
fn pastas_de_manifestos() -> Vec<PathBuf> {
    Vec::new() // a Epic não tem launcher oficial no Linux
}

#[cfg(test)]
mod testes {
    use tempfile::TempDir;

    use super::*;

    fn item(app: &str, nome: &str, local: &Path, extras: &str) -> String {
        let local = local.to_string_lossy().replace('\\', "\\\\");
        format!(
            "{{\"FormatVersion\":0,\"AppName\":\"{app}\",\"DisplayName\":\"{nome}\",\
             \"InstallLocation\":\"{local}\",\"InstallSize\":1234{extras}}}"
        )
    }

    fn gravar(pasta: &Path, arquivo: &str, texto: &str) {
        fs::create_dir_all(pasta).unwrap();
        fs::write(pasta.join(arquivo), texto).unwrap();
    }

    #[test]
    fn detecta_jogos_com_nome_pasta_tamanho_e_disponibilidade() {
        let tmp = TempDir::new().unwrap();
        let manifestos = tmp.path().join("Manifests");
        let instalado = tmp.path().join("Jogos/Foguete");
        fs::create_dir_all(&instalado).unwrap();
        gravar(
            &manifestos,
            "A1.item",
            &item("Foguete", "Foguete Espacial", &instalado, ""),
        );
        let ausente = tmp.path().join("Disco/Sumido");
        gravar(
            &manifestos,
            "B2.item",
            &item("abc123", "Ação Épica", &ausente, ""),
        );

        let resultado = Epic::com_pastas(vec![manifestos]).detectar();

        assert!(resultado.avisos.is_empty(), "{:?}", resultado.avisos);
        let nomes: Vec<_> = resultado.jogos.iter().map(|j| j.nome.as_str()).collect();
        assert_eq!(nomes, ["Ação Épica", "Foguete Espacial"]);
        let foguete = &resultado.jogos[1];
        assert_eq!(foguete.fonte, "epic");
        assert_eq!(foguete.id_externo, "Foguete");
        assert_eq!(foguete.tamanho_bytes, Some(1234));
        assert!(foguete.disponivel);
        assert_eq!(foguete.pasta.as_deref(), Some(instalado.as_path()));
        assert!(
            !resultado.jogos[0].disponivel,
            "disco ausente = indisponível"
        );
    }

    #[test]
    fn ignora_instalacao_incompleta_e_conteudo_extra() {
        let tmp = TempDir::new().unwrap();
        let m = tmp.path().join("Manifests");
        let l = tmp.path().join("x");
        gravar(
            &m,
            "1.item",
            &item("Meio", "Meio Baixado", &l, ",\"bIsIncompleteInstall\":true"),
        );
        gravar(
            &m,
            "2.item",
            &item(
                "Extra",
                "Pacote de Skins",
                &l,
                ",\"MainGameAppName\":\"Principal\"",
            ),
        );
        gravar(
            &m,
            "3.item",
            &item(
                "Principal",
                "Jogo Principal",
                &l,
                ",\"MainGameAppName\":\"Principal\"",
            ),
        );

        let resultado = Epic::com_pastas(vec![m]).detectar();

        let nomes: Vec<_> = resultado.jogos.iter().map(|j| j.nome.as_str()).collect();
        assert_eq!(nomes, ["Jogo Principal"]);
    }

    #[test]
    fn manifesto_corrompido_vira_aviso_e_nao_derruba_os_outros() {
        let tmp = TempDir::new().unwrap();
        let m = tmp.path().join("Manifests");
        gravar(&m, "ruim.item", "{ isto não é json");
        gravar(&m, "incompleto.item", "{\"AppName\":\"X\"}");
        gravar(
            &m,
            "bom.item",
            &item("Bom", "Jogo Bom", &tmp.path().join("b"), ""),
        );
        gravar(&m, "leia-me.txt", "não é manifesto");

        let resultado = Epic::com_pastas(vec![m]).detectar();

        assert_eq!(resultado.jogos.len(), 1);
        assert_eq!(resultado.avisos.len(), 2);
        assert!(resultado.avisos.contains(&Aviso::ArquivoInvalido {
            arquivo: "ruim.item".to_owned()
        }));
        assert!(resultado.avisos.contains(&Aviso::CamposAusentes {
            arquivo: "incompleto.item".to_owned()
        }));
    }

    #[test]
    fn aceita_manifesto_com_marca_de_ordem_de_bytes() {
        let tmp = TempDir::new().unwrap();
        let m = tmp.path().join("Manifests");
        let texto = format!(
            "\u{feff}{}",
            item("Bom", "Jogo Bom", &tmp.path().join("b"), "")
        );
        gravar(&m, "bom.item", &texto);

        assert_eq!(Epic::com_pastas(vec![m]).detectar().jogos.len(), 1);
    }

    #[test]
    fn epic_nao_instalada_e_lista_vazia_sem_aviso() {
        let tmp = TempDir::new().unwrap();

        let resultado = Epic::com_pastas(vec![tmp.path().join("nao/existe")]).detectar();

        assert!(resultado.jogos.is_empty());
        assert!(resultado.avisos.is_empty());
    }

    #[test]
    fn mesmo_jogo_em_duas_pastas_de_manifestos_nao_duplica() {
        let tmp = TempDir::new().unwrap();
        let (a, b) = (tmp.path().join("a"), tmp.path().join("b"));
        let jogo = item("Igual", "Jogo Igual", &tmp.path().join("j"), "");
        gravar(&a, "1.item", &jogo);
        gravar(&b, "1.item", &jogo);

        assert_eq!(Epic::com_pastas(vec![a, b]).detectar().jogos.len(), 1);
    }

    #[test]
    fn executavel_do_manifesto_so_vale_dentro_da_pasta_do_jogo() {
        let tmp = TempDir::new().unwrap();
        let m = tmp.path().join("Manifests");
        let pasta = tmp.path().join("jogo");
        gravar(
            &m,
            "ok.item",
            &item(
                "Ok",
                "Jogo Ok",
                &pasta,
                ",\"LaunchExecutable\":\"Binaries/Win64/Jogo.exe\"",
            ),
        );
        gravar(
            &m,
            "fuga.item",
            &item(
                "Fuga",
                "Jogo Fuga",
                &pasta,
                ",\"LaunchExecutable\":\"../../Windows/System32/cmd.exe\"",
            ),
        );
        // Caminho absoluto de cada sistema: `C:/...` só é absoluto no Windows. No Linux e no macOS
        // ele é uma sequência de nomes comuns e fica dentro da pasta do jogo, o que também é seguro.
        let absoluto = if cfg!(windows) {
            "C:/Windows/notepad.exe"
        } else {
            "/usr/bin/env"
        };
        gravar(
            &m,
            "abs.item",
            &item(
                "Abs",
                "Jogo Abs",
                &pasta,
                &format!(",\"LaunchExecutable\":\"{absoluto}\""),
            ),
        );

        let resultado = Epic::com_pastas(vec![m]).detectar();

        let por_id = |id: &str| resultado.jogos.iter().find(|j| j.id_externo == id).unwrap();
        assert_eq!(
            por_id("Ok").executavel,
            Some(pasta.join("Binaries/Win64/Jogo.exe"))
        );
        assert_eq!(por_id("Fuga").executavel, None);
        assert_eq!(por_id("Abs").executavel, None);
    }

    #[test]
    fn install_location_suspeito_vira_aviso_e_nao_jogo() {
        let tmp = TempDir::new().unwrap();
        let manifestos = tmp.path().join("m");
        let raiz_do_disco = tmp.path().ancestors().last().unwrap().to_path_buf();
        let ruins = [
            PathBuf::new(),
            PathBuf::from("relativa/Jogo"),
            tmp.path().join("Jogo").join(".."),
            raiz_do_disco,
        ];
        for (i, local) in ruins.iter().enumerate() {
            let id = format!("Ruim{i}");
            gravar(
                &manifestos,
                &format!("{id}.item"),
                &item(&id, "X", local, ""),
            );
        }

        let resultado = Epic::com_pastas(vec![manifestos]).detectar();

        assert!(resultado.jogos.is_empty(), "{:?}", resultado.jogos);
        assert_eq!(resultado.avisos.len(), ruins.len());
        assert!(resultado
            .avisos
            .iter()
            .all(|a| matches!(a, Aviso::PastaSuspeita { .. })));
    }

    #[test]
    fn amostras_da_epic_mantem_o_resultado() {
        let tmp = TempDir::new().unwrap();
        let (manifestos, instalacao) = (tmp.path().join("m"), tmp.path().join("jogo"));
        fs::create_dir_all(&instalacao).unwrap();
        let caminho = instalacao.to_string_lossy().replace('\\', "\\\\");
        for (nome, texto) in [
            ("base.item", include_str!("../amostras/epic/base.item")),
            (
                "simples.item",
                include_str!("../amostras/epic/simples.item"),
            ),
        ] {
            gravar(&manifestos, nome, &texto.replace("{INSTALACAO}", &caminho));
        }

        let resultado = Epic::com_pastas(vec![manifestos]).detectar();

        assert!(resultado.avisos.is_empty(), "{:?}", resultado.avisos);
        let lidos: Vec<_> = resultado
            .jogos
            .iter()
            .map(|j| {
                (
                    j.id_externo.as_str(),
                    j.nome.as_str(),
                    j.executavel.clone(),
                    j.tamanho_bytes,
                    j.disponivel,
                )
            })
            .collect();
        #[rustfmt::skip]
        let esperados = [
            ("a1b2c3d4e5", "Estação Órbita", Some(instalacao.join("Orbita.exe")), Some(750_000_000), true),
            ("AmostraBase", "Ilha de Cobre™", Some(instalacao.join("Binaries/Win64/Ilha.exe")), Some(5_000_000_000), true),
        ];
        assert_eq!(lidos, esperados);
    }

    #[test]
    fn so_aceita_ids_de_jogo_na_url_de_abertura() {
        assert_eq!(
            url_de_abertura("Fortnite").unwrap(),
            "com.epicgames.launcher://apps/Fortnite?action=launch&silent=true"
        );
        assert!(url_de_abertura("a1b2c3d4e5.f-g_h").is_ok());
        for ruim in ["", "a/b", "a?b=c", "a b", "a&b", "..\\x", "ação", "a#b"] {
            assert!(
                matches!(url_de_abertura(ruim), Err(ErroFonte::IdInvalido(_))),
                "{ruim:?}"
            );
        }
    }
}
