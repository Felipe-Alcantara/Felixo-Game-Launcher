//! Fonte de jogos avulsos: jogos instalados à mão, em pastas que o usuário indicou.
//!
//! Não há manifesto nem launcher: cada subpasta com um programa de jogo vira um jogo, e a
//! biblioteca o abre pelo executável (abertura híbrida, decisão 3). Pastas que só guardam outros
//! jogos (`Jogos/Ação/Jogo X`) são contêineres e a procura continua dentro delas.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use crate::pasta_de_jogo::{chave_da_pasta, nome_para_exibir, reconhecer_jogo, tamanho_da_pasta};
use crate::{Aviso, Deteccao, ErroFonte, Fonte, JogoDetectado};

const ID_FONTE: &str = "avulsos";

/// Quantos níveis de contêiner a procura atravessa: pasta indicada → `Piratas` → `Ação` → jogo.
const NIVEIS_DE_CONTEINER: usize = 3;

/// Quantos tamanhos de pasta se calculam ao mesmo tempo. Cada conta lê muitos arquivos; mais
/// que isso só disputa o disco.
const CALCULOS_EM_PARALELO: usize = 8;

pub struct Avulsos {
    pastas: Vec<PathBuf>,
}

impl Avulsos {
    pub fn com_pastas(pastas: Vec<PathBuf>) -> Self {
        Self { pastas }
    }
}

impl Fonte for Avulsos {
    fn id(&self) -> &'static str {
        ID_FONTE
    }

    fn nome(&self) -> &'static str {
        "Jogos avulsos"
    }

    fn generica(&self) -> bool {
        true
    }

    fn detectar(&self) -> Deteccao {
        // Cada pasta costuma estar num disco diferente, e um disco ausente leva segundos para
        // responder: as pastas são lidas ao mesmo tempo, como na Steam.
        let leituras: Vec<Leitura> = thread::scope(|escopo| {
            let tarefas: Vec<_> = self
                .pastas
                .iter()
                .map(|pasta| {
                    escopo.spawn(move || {
                        let inicio = Instant::now();
                        let mut leitura = ler_pasta(pasta);
                        leitura.tempo = Some((pasta.clone(), inicio.elapsed()));
                        leitura
                    })
                })
                .collect();
            tarefas
                .into_iter()
                .map(|tarefa| tarefa.join().unwrap_or_default())
                .collect()
        });

        let mut resultado = Deteccao::default();
        let mut achados: Vec<(PathBuf, PathBuf)> = Vec::new();
        let mut vistos = std::collections::HashSet::new();
        for leitura in leituras {
            resultado.avisos.extend(leitura.avisos);
            resultado.tempos.extend(leitura.tempo);
            for (pasta, executavel) in leitura.jogos {
                // Pastas indicadas que se sobrepõem (`Jogos` e `Jogos/Piratas`) acham o mesmo jogo.
                if vistos.insert(chave_da_pasta(&pasta)) {
                    achados.push((pasta, executavel));
                }
            }
        }

        let pastas: Vec<PathBuf> = achados.iter().map(|(pasta, _)| pasta.clone()).collect();
        let tamanhos = tamanhos_em_paralelo(&pastas);
        resultado.jogos = achados
            .into_iter()
            .zip(tamanhos)
            .map(|((pasta, executavel), tamanho)| JogoDetectado {
                fonte: ID_FONTE.to_owned(),
                id_externo: chave_da_pasta(&pasta),
                nome: nome_para_exibir(&pasta),
                executavel: Some(executavel),
                tamanho_bytes: tamanho.filter(|&bytes| bytes > 0),
                disponivel: true,
                pasta: Some(pasta),
            })
            .collect();
        resultado.jogos.sort_by_key(|jogo| jogo.nome.to_lowercase());
        resultado
    }

    fn abrir(&self, _id_externo: &str) -> Result<(), ErroFonte> {
        Err(ErroFonte::SemLauncher)
    }

    fn pastas_observadas(&self) -> Vec<PathBuf> {
        self.pastas.iter().filter(|p| p.is_dir()).cloned().collect()
    }
}

/// O que se achou numa pasta indicada pelo usuário.
#[derive(Default)]
struct Leitura {
    /// `(pasta do jogo, executável principal)`.
    jogos: Vec<(PathBuf, PathBuf)>,
    avisos: Vec<Aviso>,
    tempo: Option<(PathBuf, Duration)>,
}

fn ler_pasta(pasta: &Path) -> Leitura {
    let mut leitura = Leitura::default();
    // Uma única sondagem do disco: se a pasta não abre, nada mais é consultado nela.
    if fs::read_dir(pasta).is_err() {
        leitura.avisos.push(Aviso::PastaIndisponivel {
            caminho: pasta.display().to_string(),
        });
        return leitura;
    }
    // Quem indica a pasta de um jogo em vez da pasta que guarda jogos também é atendido.
    if let Some(executavel) = reconhecer_jogo(pasta) {
        leitura.jogos.push((pasta.to_path_buf(), executavel));
        return leitura;
    }
    procurar(pasta, NIVEIS_DE_CONTEINER, &mut leitura);
    leitura
}

fn procurar(pasta: &Path, niveis: usize, leitura: &mut Leitura) {
    let Ok(entradas) = fs::read_dir(pasta) else {
        return;
    };
    let mut subpastas: Vec<PathBuf> = entradas
        .flatten()
        .filter(|entrada| {
            // `file_type` não segue links simbólicos: um atalho para outra pasta não é seguido.
            entrada.file_type().is_ok_and(|tipo| tipo.is_dir())
                && !e_pasta_do_sistema(&entrada.path())
        })
        .map(|entrada| entrada.path())
        .collect();
    subpastas.sort();
    for subpasta in subpastas {
        if let Some(executavel) = reconhecer_jogo(&subpasta) {
            leitura.jogos.push((subpasta, executavel));
        } else if niveis > 1 {
            procurar(&subpasta, niveis - 1, leitura);
        }
    }
}

/// Lixeira, metadados do volume e pastas ocultas: nunca guardam jogos.
fn e_pasta_do_sistema(pasta: &Path) -> bool {
    pasta
        .file_name()
        .map(|nome| nome.to_string_lossy().to_lowercase())
        .is_some_and(|nome| {
            nome.starts_with('$') || nome.starts_with('.') || nome == "system volume information"
        })
}

/// Calcula o tamanho de cada pasta com poucas threads, mantendo a ordem da entrada.
fn tamanhos_em_paralelo(pastas: &[PathBuf]) -> Vec<Option<u64>> {
    let proximo = AtomicUsize::new(0);
    let resultados = Mutex::new(vec![None; pastas.len()]);
    thread::scope(|escopo| {
        for _ in 0..CALCULOS_EM_PARALELO.min(pastas.len()) {
            escopo.spawn(|| loop {
                let indice = proximo.fetch_add(1, Ordering::Relaxed);
                let Some(pasta) = pastas.get(indice) else {
                    break;
                };
                let tamanho = tamanho_da_pasta(pasta, &|| false);
                if let Ok(mut resultados) = resultados.lock() {
                    resultados[indice] = tamanho;
                }
            });
        }
    });
    resultados.into_inner().unwrap_or_default()
}

#[cfg(test)]
mod testes {
    use tempfile::TempDir;

    use super::*;

    /// Cria um "programa" do sistema atual (`.exe` no Windows; `.sh` executável nos demais).
    fn programa(pasta: &Path, base: &str, bytes: usize) {
        fs::create_dir_all(pasta).unwrap();
        let nome = if cfg!(windows) {
            format!("{base}.exe")
        } else {
            format!("{base}.sh")
        };
        let caminho = pasta.join(nome);
        fs::write(&caminho, vec![b'x'; bytes]).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&caminho, fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    fn nomes(resultado: &Deteccao) -> Vec<&str> {
        resultado.jogos.iter().map(|j| j.nome.as_str()).collect()
    }

    #[test]
    fn acha_jogos_dentro_de_conteineres_e_ignora_pastas_sem_programa() {
        let tmp = TempDir::new().unwrap();
        let jogos = tmp.path().join("Jogos");
        programa(&jogos.join("Piratas/Zumbi Total"), "zumbitotal", 100);
        programa(&jogos.join("Piratas/Ação/Corrida X/bin"), "corrida", 100);
        programa(&jogos.join("Aventura"), "aventura", 100);
        fs::create_dir_all(jogos.join("Vazia")).unwrap();
        programa(&jogos.join("Só Instalador"), "setup", 100);

        let resultado = Avulsos::com_pastas(vec![jogos]).detectar();

        assert!(resultado.avisos.is_empty(), "{:?}", resultado.avisos);
        assert_eq!(nomes(&resultado), ["Aventura", "Corrida X", "Zumbi Total"]);
    }

    #[test]
    fn cada_jogo_leva_executavel_pasta_tamanho_e_id_estavel() {
        let tmp = TempDir::new().unwrap();
        let jogos = tmp.path().join("Jogos");
        programa(&jogos.join("Meu Jogo"), "MeuJogo", 500);
        fs::write(jogos.join("Meu Jogo/dados.bin"), vec![0; 1500]).unwrap();

        let primeira = Avulsos::com_pastas(vec![jogos.clone()]).detectar();
        let segunda = Avulsos::com_pastas(vec![jogos.clone()]).detectar();

        let jogo = &primeira.jogos[0];
        assert_eq!(jogo.fonte, "avulsos");
        assert_eq!(
            jogo.pasta.as_deref(),
            Some(jogos.join("Meu Jogo").as_path())
        );
        assert!(jogo
            .executavel
            .as_ref()
            .unwrap()
            .starts_with(jogos.join("Meu Jogo")));
        assert_eq!(jogo.tamanho_bytes, Some(2000));
        assert!(jogo.disponivel);
        assert_eq!(
            jogo.id_externo, segunda.jogos[0].id_externo,
            "o id não pode mudar"
        );
    }

    #[test]
    fn jogo_unreal_aparece_uma_vez_com_o_nome_da_raiz_e_sem_a_engine() {
        // Estrutura medida no Fortnite instalado pela Epic neste computador.
        let tmp = TempDir::new().unwrap();
        let epic = tmp.path().join("Epic Games");
        programa(
            &epic.join("Fortnite/FortniteGame/Binaries/Win64"),
            "Cliente-Shipping",
            10,
        );
        programa(
            &epic.join("Fortnite/Engine/Binaries/Win64"),
            "EpicWebHelper",
            10,
        );

        let resultado = Avulsos::com_pastas(vec![epic]).detectar();

        assert_eq!(nomes(&resultado), ["Fortnite"]);
    }

    #[test]
    fn pasta_generica_ganha_o_nome_do_jogo_que_a_contem() {
        let tmp = TempDir::new().unwrap();
        let riot = tmp.path().join("Riot");
        programa(&riot.join("VALORANT/live"), "valorant", 10);

        let resultado = Avulsos::com_pastas(vec![riot]).detectar();

        assert_eq!(nomes(&resultado), ["VALORANT"]);
    }

    #[test]
    fn pasta_indicada_que_ja_e_um_jogo_vira_um_jogo() {
        let tmp = TempDir::new().unwrap();
        let jogo = tmp.path().join("Jogo Solto");
        programa(&jogo, "jogosolto", 100);

        let resultado = Avulsos::com_pastas(vec![jogo]).detectar();

        assert_eq!(nomes(&resultado), ["Jogo Solto"]);
    }

    #[test]
    fn pasta_ausente_vira_aviso_e_nao_derruba_as_outras() {
        let tmp = TempDir::new().unwrap();
        let boa = tmp.path().join("Boa");
        programa(&boa.join("Herói Pixel"), "heroi", 10);
        let ausente = tmp.path().join("Disco Solto/Jogos");

        let resultado = Avulsos::com_pastas(vec![ausente.clone(), boa]).detectar();

        assert_eq!(nomes(&resultado), ["Herói Pixel"]);
        assert_eq!(resultado.avisos.len(), 1);
        assert!(
            matches!(&resultado.avisos[0], Aviso::PastaIndisponivel { caminho } if caminho.contains("Disco Solto"))
        );
    }

    #[test]
    fn pastas_que_se_sobrepoem_nao_duplicam_o_jogo() {
        let tmp = TempDir::new().unwrap();
        let jogos = tmp.path().join("Jogos");
        programa(&jogos.join("Piratas/Jogo"), "jogo", 10);

        let resultado = Avulsos::com_pastas(vec![jogos.clone(), jogos.join("Piratas")]).detectar();

        assert_eq!(resultado.jogos.len(), 1);
    }

    #[test]
    fn pastas_de_sistema_e_ocultas_nao_sao_visitadas() {
        let tmp = TempDir::new().unwrap();
        let jogos = tmp.path().join("Jogos");
        programa(&jogos.join("$RECYCLE.BIN/Jogo"), "jogo", 10);
        programa(&jogos.join(".oculta/Jogo"), "jogo", 10);
        programa(&jogos.join("Real"), "real", 10);

        let resultado = Avulsos::com_pastas(vec![jogos]).detectar();

        assert_eq!(nomes(&resultado), ["Real"]);
    }

    #[test]
    fn jogos_demais_para_uma_rodada_de_threads_mantem_ordem_e_tamanhos() {
        let tmp = TempDir::new().unwrap();
        let jogos = tmp.path().join("Jogos");
        for n in 0..20 {
            let pasta = jogos.join(format!("Jogo {n:02}"));
            programa(&pasta, "jogo", 100);
            fs::write(pasta.join("extra.bin"), vec![0; n * 10]).unwrap();
        }

        let resultado = Avulsos::com_pastas(vec![jogos]).detectar();

        assert_eq!(resultado.jogos.len(), 20);
        for (n, jogo) in resultado.jogos.iter().enumerate() {
            assert_eq!(jogo.nome, format!("Jogo {n:02}"));
            assert_eq!(
                jogo.tamanho_bytes,
                Some(100 + (n as u64) * 10),
                "{}",
                jogo.nome
            );
        }
    }

    #[test]
    fn sem_pastas_configuradas_nao_ha_jogos() {
        let resultado = Avulsos::com_pastas(Vec::new()).detectar();

        assert!(resultado.jogos.is_empty() && resultado.avisos.is_empty());
    }

    /// Atalho de pasta que não exige privilégio: junção no Windows, link simbólico nos demais.
    fn ligar_pasta(alvo: &Path, ligacao: &Path) {
        #[cfg(unix)]
        std::os::unix::fs::symlink(alvo, ligacao).unwrap();
        #[cfg(windows)]
        assert!(std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .args([ligacao, alvo])
            .output()
            .unwrap()
            .status
            .success());
    }

    #[test]
    fn nada_fora_das_pastas_indicadas_e_lido_nem_por_link() {
        let tmp = TempDir::new().unwrap();
        let (jogos, fora) = (tmp.path().join("Jogos"), tmp.path().join("Fora"));
        programa(&fora.join("Secreto"), "Secreto", 5_000);
        programa(&jogos.join("Real"), "Real", 10);
        fs::create_dir_all(jogos.join("SoAtalho")).unwrap();
        // Link no nível dos jogos, dentro de um jogo e como único caminho até um programa.
        ligar_pasta(&fora, &jogos.join("Atalho"));
        ligar_pasta(&fora.join("Secreto"), &jogos.join("Real").join("bin"));
        ligar_pasta(&fora.join("Secreto"), &jogos.join("SoAtalho").join("bin"));

        let resultado = Avulsos::com_pastas(vec![jogos.clone()]).detectar();

        assert_eq!(nomes(&resultado), ["Real"], "{:?}", resultado.jogos);
        let jogo = &resultado.jogos[0];
        assert!(jogo.executavel.as_ref().unwrap().starts_with(&jogos));
        assert_eq!(jogo.tamanho_bytes, Some(10));
    }

    #[test]
    fn avulsos_nao_tem_launcher_e_so_observa_pastas_que_existem() {
        let tmp = TempDir::new().unwrap();
        let existe = tmp.path().to_path_buf();
        let fonte = Avulsos::com_pastas(vec![existe.clone(), tmp.path().join("nao/existe")]);

        assert!(matches!(fonte.abrir("x"), Err(ErroFonte::SemLauncher)));
        assert_eq!(fonte.pastas_observadas(), [existe]);
        assert!(fonte.generica());
    }
}
