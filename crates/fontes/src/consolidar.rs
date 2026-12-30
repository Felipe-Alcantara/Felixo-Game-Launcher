//! Detectar em todas as fontes e juntar o resultado sem jogos repetidos.
//!
//! Uma pasta de jogos da Steam indicada como "avulsa" acharia todos os jogos da Steam de novo.
//! Fontes de loja sabem exatamente o que têm; as genéricas (avulsos, varredura, emuladores) só
//! adivinham pela pasta. Por isso, quando as duas acham a mesma pasta, vale a de loja.

use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use crate::pasta_de_jogo::esta_dentro;
use crate::{Deteccao, Fonte};

/// O resultado de uma fonte, com o que a biblioteca precisa saber para guardá-lo.
#[derive(Debug)]
pub struct ResultadoDaFonte {
    pub id: &'static str,
    pub nome: &'static str,
    pub deteccao: Deteccao,
    /// Quanto a fonte levou para detectar.
    pub duracao: Duration,
}

/// Detecta em todas as fontes ao mesmo tempo (cada uma lê discos diferentes) e remove os jogos
/// das fontes genéricas que ficam dentro da pasta de um jogo de loja. A ordem das fontes é
/// mantida.
pub fn detectar_todas(fontes: &[Box<dyn Fonte>]) -> Vec<ResultadoDaFonte> {
    let mut resultados: Vec<(bool, ResultadoDaFonte)> = thread::scope(|escopo| {
        let tarefas: Vec<_> = fontes
            .iter()
            .map(|fonte| {
                escopo.spawn(move || {
                    let inicio = Instant::now();
                    let deteccao = fonte.detectar();
                    (
                        fonte.generica(),
                        ResultadoDaFonte {
                            id: fonte.id(),
                            nome: fonte.nome(),
                            deteccao,
                            duracao: inicio.elapsed(),
                        },
                    )
                })
            })
            .collect();
        tarefas
            .into_iter()
            .zip(fontes)
            .map(|(tarefa, fonte)| {
                tarefa.join().unwrap_or_else(|_| {
                    // Uma fonte que quebrou não derruba as outras: vira um aviso dela.
                    let deteccao = Deteccao {
                        avisos: vec!["falha inesperada ao detectar".to_owned()],
                        ..Deteccao::default()
                    };
                    (
                        fonte.generica(),
                        ResultadoDaFonte {
                            id: fonte.id(),
                            nome: fonte.nome(),
                            deteccao,
                            duracao: Duration::ZERO,
                        },
                    )
                })
            })
            .collect()
    });

    let de_loja: Vec<PathBuf> = resultados
        .iter()
        .filter(|(generica, _)| !generica)
        .flat_map(|(_, resultado)| resultado.deteccao.jogos.iter())
        .filter_map(|jogo| jogo.pasta.clone())
        .collect();
    for (generica, resultado) in &mut resultados {
        if *generica {
            resultado.deteccao.jogos.retain(|jogo| {
                jogo.pasta
                    .as_ref()
                    .is_none_or(|pasta| !de_loja.iter().any(|loja| esta_dentro(pasta, loja)))
            });
        }
    }
    resultados
        .into_iter()
        .map(|(_, resultado)| resultado)
        .collect()
}

#[cfg(test)]
mod testes {
    use crate::{ErroFonte, JogoDetectado};

    use super::*;

    struct Falsa {
        id: &'static str,
        generica: bool,
        pastas: Vec<&'static str>,
        quebra: bool,
    }

    impl Fonte for Falsa {
        fn id(&self) -> &'static str {
            self.id
        }
        fn nome(&self) -> &'static str {
            "Falsa"
        }
        fn generica(&self) -> bool {
            self.generica
        }
        fn detectar(&self) -> Deteccao {
            assert!(!self.quebra, "a fonte quebrou");
            Deteccao {
                jogos: self
                    .pastas
                    .iter()
                    .map(|pasta| JogoDetectado {
                        fonte: self.id.to_owned(),
                        id_externo: (*pasta).to_owned(),
                        nome: (*pasta).to_owned(),
                        pasta: Some(PathBuf::from(pasta)),
                        executavel: None,
                        tamanho_bytes: None,
                        disponivel: true,
                    })
                    .collect(),
                avisos: Vec::new(),
                tempos: Vec::new(),
            }
        }
        fn abrir(&self, _id: &str) -> Result<(), ErroFonte> {
            Ok(())
        }
    }

    fn falsa(id: &'static str, generica: bool, pastas: &[&'static str]) -> Box<dyn Fonte> {
        Box::new(Falsa {
            id,
            generica,
            pastas: pastas.to_vec(),
            quebra: false,
        })
    }

    fn pastas_de(resultados: &[ResultadoDaFonte], id: &str) -> Vec<String> {
        resultados
            .iter()
            .find(|r| r.id == id)
            .unwrap()
            .deteccao
            .jogos
            .iter()
            .map(|j| j.nome.clone())
            .collect()
    }

    #[test]
    fn jogo_generico_dentro_da_pasta_de_um_jogo_de_loja_e_descartado() {
        let fontes = vec![
            falsa(
                "steam",
                false,
                &["/steam/common/Alfa", "/steam/common/Beta"],
            ),
            falsa(
                "avulsos",
                true,
                &[
                    "/steam/common/Alfa",
                    "/steam/common/Alfa/bin",
                    "/outro/Gama",
                ],
            ),
        ];

        let resultados = detectar_todas(&fontes);

        assert_eq!(
            pastas_de(&resultados, "steam").len(),
            2,
            "loja nunca é filtrada"
        );
        assert_eq!(pastas_de(&resultados, "avulsos"), ["/outro/Gama"]);
    }

    #[test]
    fn mantem_a_ordem_das_fontes() {
        let fontes = vec![
            falsa("a", false, &[]),
            falsa("b", true, &[]),
            falsa("c", false, &[]),
        ];

        let ids: Vec<_> = detectar_todas(&fontes).iter().map(|r| r.id).collect();

        assert_eq!(ids, ["a", "b", "c"]);
    }

    #[test]
    fn duas_fontes_genericas_nao_se_filtram_entre_si() {
        let fontes = vec![
            falsa("avulsos", true, &["/jogos/X"]),
            falsa("varredura", true, &["/jogos/X"]),
        ];

        let resultados = detectar_todas(&fontes);

        assert_eq!(pastas_de(&resultados, "avulsos").len(), 1);
        assert_eq!(pastas_de(&resultados, "varredura").len(), 1);
    }

    #[test]
    fn fonte_que_quebra_vira_aviso_e_as_outras_seguem() {
        let fontes: Vec<Box<dyn Fonte>> = vec![
            Box::new(Falsa {
                id: "ruim",
                generica: false,
                pastas: vec![],
                quebra: true,
            }),
            falsa("boa", false, &["/x"]),
        ];

        let resultados = detectar_todas(&fontes);

        assert_eq!(
            resultados[0].deteccao.avisos,
            ["falha inesperada ao detectar"]
        );
        assert_eq!(pastas_de(&resultados, "boa"), ["/x"]);
    }
}
