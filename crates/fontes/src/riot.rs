//! Fonte Riot Games: lê os `*.product_settings.yaml` que o Riot Client grava por produto e
//! abre o jogo pelo `RiotClientServices.exe`.
//!
//! Verificado neste computador (Windows): a estrutura `Metadata/<produto>.<patchline>/` com o
//! `product_settings.yaml`, o campo `product_install_full_path` e o `RiotClientInstalls.json`
//! foram conferidos com o League of Legends e o VALORANT instalados. Os argumentos de abertura
//! vêm da documentação e não foram testados com o jogo aberto de verdade.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use crate::pasta_de_jogo::tamanhos_em_paralelo;
use crate::{Deteccao, ErroFonte, Fonte, JogoDetectado};

const ID_FONTE: &str = "riot";

pub struct Riot {
    /// A pasta `Riot Games` dos dados do programa, onde ficam `Metadata/` e o json do cliente.
    dados: Option<PathBuf>,
}

impl Riot {
    pub fn do_sistema() -> Self {
        Self {
            dados: pasta_de_dados(),
        }
    }

    /// Usa uma pasta de dados já conhecida; serve a testes.
    pub fn com_pasta_de_dados(dados: PathBuf) -> Self {
        Self { dados: Some(dados) }
    }
}

#[cfg(windows)]
fn pasta_de_dados() -> Option<PathBuf> {
    std::env::var_os("ProgramData").map(|base| PathBuf::from(base).join("Riot Games"))
}

#[cfg(not(windows))]
fn pasta_de_dados() -> Option<PathBuf> {
    None // o Riot Client só existe no Windows para os jogos que esta fonte conhece
}

impl Fonte for Riot {
    fn id(&self) -> &'static str {
        ID_FONTE
    }

    fn nome(&self) -> &'static str {
        "Riot Games"
    }

    fn detectar(&self) -> Deteccao {
        let mut resultado = Deteccao::default();
        let Some(metadados) = self.dados.as_ref().map(|d| d.join("Metadata")) else {
            return resultado;
        };
        let Ok(entradas) = fs::read_dir(&metadados) else {
            return resultado; // Riot não instalada: lista vazia, não é erro
        };
        let mut jogos: Vec<JogoDetectado> = Vec::new();
        for entrada in entradas.flatten() {
            let Some(id) = entrada.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if !e_produto_com_patchline(&id) {
                continue;
            }
            let yaml = entrada.path().join(format!("{id}.product_settings.yaml"));
            let Ok(texto) = fs::read_to_string(&yaml) else {
                continue; // pasta de metadados sem configuração: produto não instalado
            };
            // Sem pasta própria é um modo de outro produto (o Teamfight Tactics depende do League
            // of Legends): o produto principal já representa a instalação.
            let Some(pasta) = valor_da_raiz(&texto, "product_install_full_path") else {
                continue;
            };
            let pasta = PathBuf::from(pasta);
            let (produto, patchline) = id.split_once('.').unwrap_or((&id, "live"));
            jogos.push(JogoDetectado {
                fonte: ID_FONTE.to_owned(),
                nome: nome_do_produto(produto, patchline),
                executavel: None, // sem o Riot Client o jogo não abre: não há plano B
                tamanho_bytes: None,
                disponivel: pasta.is_dir(),
                pasta: Some(pasta),
                id_externo: id,
            });
        }
        let pastas: Vec<PathBuf> = jogos
            .iter()
            .map(|jogo| jogo.pasta.clone().unwrap_or_default())
            .collect();
        for (jogo, tamanho) in jogos.iter_mut().zip(tamanhos_em_paralelo(&pastas)) {
            jogo.tamanho_bytes = tamanho.filter(|&bytes| bytes > 0);
        }
        jogos.sort_by_key(|jogo| (jogo.nome.to_lowercase(), jogo.id_externo.clone()));
        resultado.jogos = jogos;
        resultado
    }

    fn abrir(&self, id_externo: &str) -> Result<(), ErroFonte> {
        let argumentos = argumentos_de_abertura(id_externo)?;
        let cliente = self
            .dados
            .as_deref()
            .and_then(cliente_do_riot)
            .ok_or(ErroFonte::SemLauncher)?;
        crate::abrir_executavel(&cliente, None, &argumentos)
    }

    fn pastas_observadas(&self) -> Vec<PathBuf> {
        self.dados
            .iter()
            .map(|dados| dados.join("Metadata"))
            .filter(|pasta| pasta.is_dir())
            .collect()
    }
}

/// `valorant.live`: produto e patchline, só letras minúsculas, dígitos e `_`. Os dois vão para a
/// linha de comando, então nada além disso passa.
fn e_produto_com_patchline(id: &str) -> bool {
    let Some((produto, patchline)) = id.split_once('.') else {
        return false;
    };
    let simples = |parte: &str| {
        !parte.is_empty()
            && parte
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    };
    simples(produto) && simples(patchline)
}

fn argumentos_de_abertura(id: &str) -> Result<Vec<OsString>, ErroFonte> {
    if !e_produto_com_patchline(id) {
        return Err(ErroFonte::IdInvalido(id.to_owned()));
    }
    let (produto, patchline) = id.split_once('.').unwrap_or((id, "live"));
    Ok(vec![
        format!("--launch-product={produto}").into(),
        format!("--launch-patchline={patchline}").into(),
    ])
}

/// O `RiotClientServices.exe`, pelo `RiotClientInstalls.json` que o próprio cliente mantém.
fn cliente_do_riot(dados: &Path) -> Option<PathBuf> {
    let texto = fs::read_to_string(dados.join("RiotClientInstalls.json")).ok()?;
    let json: serde_json::Value = serde_json::from_str(texto.trim_start_matches('\u{feff}')).ok()?;
    ["rc_live", "rc_default"]
        .iter()
        .filter_map(|chave| json.get(chave)?.as_str())
        .map(PathBuf::from)
        .find(|caminho| caminho.is_file())
}

/// O valor de uma chave na raiz do YAML (sem indentação), sem aspas. O arquivo da Riot é simples
/// o bastante para dispensar um leitor de YAML: só duas chaves de texto interessam.
fn valor_da_raiz(yaml: &str, chave: &str) -> Option<String> {
    yaml.lines().find_map(|linha| {
        let resto = linha.strip_prefix(chave)?.strip_prefix(':')?;
        let valor = resto.trim().trim_matches('"').trim();
        (!valor.is_empty()).then(|| valor.to_owned())
    })
}

fn nome_do_produto(produto: &str, patchline: &str) -> String {
    let base = match produto {
        "league_of_legends" => "League of Legends".to_owned(),
        "valorant" => "VALORANT".to_owned(),
        "teamfighttactics" => "Teamfight Tactics".to_owned(),
        "bacon" => "Legends of Runeterra".to_owned(),
        "lion" => "2XKO".to_owned(),
        outro => outro
            .split('_')
            .filter(|palavra| !palavra.is_empty())
            .map(|palavra| {
                let mut letras = palavra.chars();
                letras.next().map_or_else(String::new, |primeira| {
                    primeira.to_uppercase().chain(letras).collect()
                })
            })
            .collect::<Vec<_>>()
            .join(" "),
    };
    if patchline == "live" {
        base
    } else {
        format!("{base} ({})", patchline.to_uppercase())
    }
}

#[cfg(test)]
mod testes {
    use tempfile::TempDir;

    use super::*;

    /// Monta `Metadata/<id>/<id>.product_settings.yaml` como o Riot Client faz.
    fn produto(dados: &Path, id: &str, yaml: &str) {
        let pasta = dados.join("Metadata").join(id);
        fs::create_dir_all(&pasta).unwrap();
        fs::write(pasta.join(format!("{id}.product_settings.yaml")), yaml).unwrap();
    }

    fn yaml_com_pasta(pasta: &Path) -> String {
        // Formato medido neste computador: a chave de interesse fica na raiz, entre aspas, com
        // barras normais, rodeada de blocos indentados.
        format!(
            "auto_patching_enabled_by_player: false\ndependencies:\n    vanguard: true\n\
             locale_data:\n    default_locale: \"pt_BR\"\n\
             product_install_full_path: \"{}\"\nproduct_install_root: \"/x\"\n\
             settings:\n    locale: \"pt_BR\"\nshould_repair: false\n",
            pasta.to_string_lossy().replace('\\', "/")
        )
    }

    #[test]
    fn detecta_produtos_com_pasta_propria_e_ignora_os_demais() {
        let tmp = TempDir::new().unwrap();
        let dados = tmp.path().join("Riot Games");
        let valorant = tmp.path().join("Jogos/VALORANT/live");
        let lol = tmp.path().join("Jogos/League of Legends");
        fs::create_dir_all(&valorant).unwrap();
        fs::write(valorant.join("dados.bin"), vec![0; 100]).unwrap();
        produto(&dados, "valorant.live", &yaml_com_pasta(&valorant));
        produto(&dados, "league_of_legends.live", &yaml_com_pasta(&lol)); // pasta ausente
        // Medido: o Teamfight Tactics só tem product_dependency, sem pasta própria.
        produto(
            &dados,
            "teamfighttactics.live",
            "product_dependency: \"league_of_legends.live\"\nproduct_install_root: \"/x\"\n",
        );
        // Medido: pastas de metadados sem yaml (produto nunca instalado) e de manutenção.
        fs::create_dir_all(dados.join("Metadata/lion.live")).unwrap();
        fs::create_dir_all(dados.join("Metadata/league_of_legends.live.game_patch")).unwrap();
        fs::create_dir_all(dados.join("Metadata/Riot Client")).unwrap();

        let resultado = Riot::com_pasta_de_dados(dados).detectar();

        let nomes: Vec<_> = resultado.jogos.iter().map(|j| j.nome.as_str()).collect();
        assert_eq!(nomes, ["League of Legends", "VALORANT"]);
        let valorant = &resultado.jogos[1];
        assert_eq!(valorant.id_externo, "valorant.live");
        assert_eq!(valorant.tamanho_bytes, Some(100));
        assert!(valorant.disponivel);
        assert!(!resultado.jogos[0].disponivel, "pasta ausente = indisponível");
        assert_eq!(valorant.executavel, None);
    }

    #[test]
    fn patchline_diferente_de_live_aparece_no_nome() {
        let tmp = TempDir::new().unwrap();
        let dados = tmp.path().join("Riot Games");
        produto(&dados, "valorant.pbe", &yaml_com_pasta(&tmp.path().join("v")));

        let resultado = Riot::com_pasta_de_dados(dados).detectar();

        assert_eq!(resultado.jogos[0].nome, "VALORANT (PBE)");
        assert_eq!(resultado.jogos[0].id_externo, "valorant.pbe");
    }

    #[test]
    fn riot_nao_instalada_e_lista_vazia() {
        let tmp = TempDir::new().unwrap();

        assert!(Riot::com_pasta_de_dados(tmp.path().join("nao/existe"))
            .detectar()
            .jogos
            .is_empty());
    }

    #[test]
    fn produto_desconhecido_ganha_nome_legivel() {
        assert_eq!(nome_do_produto("hytale_game", "live"), "Hytale Game");
        assert_eq!(nome_do_produto("lion", "live"), "2XKO");
    }

    #[test]
    fn abertura_so_aceita_produto_e_patchline_simples() {
        let args = argumentos_de_abertura("valorant.live").unwrap();
        assert_eq!(
            args,
            [
                OsString::from("--launch-product=valorant"),
                OsString::from("--launch-patchline=live")
            ]
        );
        for ruim in ["", "valorant", "a.b.c", "val orant.live", "x.live --extra", "Val.live", "a/b.live", "a.b;c"] {
            assert!(
                matches!(argumentos_de_abertura(ruim), Err(ErroFonte::IdInvalido(_))),
                "{ruim:?}"
            );
        }
    }

    #[test]
    fn sem_o_riot_client_a_abertura_diz_que_nao_ha_launcher() {
        let tmp = TempDir::new().unwrap();
        let dados = tmp.path().join("Riot Games");
        fs::create_dir_all(&dados).unwrap();

        assert!(matches!(
            Riot::com_pasta_de_dados(dados).abrir("valorant.live"),
            Err(ErroFonte::SemLauncher)
        ));
    }

    #[test]
    fn o_cliente_vem_do_json_do_proprio_riot_client() {
        let tmp = TempDir::new().unwrap();
        let cliente = tmp.path().join("Riot Client/RiotClientServices.exe");
        fs::create_dir_all(cliente.parent().unwrap()).unwrap();
        fs::write(&cliente, "x").unwrap();
        // Formato medido neste computador.
        let json = format!(
            "{{\"associated_client\":{{\"/x/\":\"/x/y.exe\"}},\"patchlines\":{{}},\
             \"rc_default\":\"{0}\",\"rc_live\":\"{0}\"}}",
            cliente.to_string_lossy().replace('\\', "/")
        );
        fs::write(tmp.path().join("RiotClientInstalls.json"), json).unwrap();

        assert_eq!(cliente_do_riot(tmp.path()), Some(cliente));
        assert_eq!(cliente_do_riot(&tmp.path().join("outra")), None);
    }

    #[test]
    fn le_a_chave_da_raiz_sem_confundir_com_blocos_indentados() {
        let yaml = "    product_install_full_path: \"/errado\"\nproduct_install_full_path: \"/certo\"\n";

        assert_eq!(
            valor_da_raiz(yaml, "product_install_full_path").as_deref(),
            Some("/certo")
        );
        assert_eq!(valor_da_raiz("outra: 1\n", "product_install_full_path"), None);
        assert_eq!(valor_da_raiz("product_install_full_path: \"\"\n", "product_install_full_path"), None);
    }
}
