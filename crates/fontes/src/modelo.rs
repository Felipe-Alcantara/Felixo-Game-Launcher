use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};

/// Um jogo encontrado numa fonte, ainda sem identidade na biblioteca.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JogoDetectado {
    /// Identificador da fonte (por exemplo, `steam`).
    pub fonte: String,
    /// Identificador do jogo dentro da fonte (na Steam, o appid).
    pub id_externo: String,
    pub nome: String,
    /// Pasta de instalação, quando a fonte a informa.
    pub pasta: Option<PathBuf>,
    /// Executável do jogo, quando a fonte o conhece. É o plano B da abertura híbrida: usado
    /// quando o launcher original não existe ou não consegue abrir o jogo (decisão 3).
    pub executavel: Option<PathBuf>,
    pub tamanho_bytes: Option<u64>,
    /// `false` quando a pasta não existe agora (disco desconectado, por exemplo).
    pub disponivel: bool,
}

/// Um problema que não impede a detecção. São códigos com os dados da ocorrência: a frase é da
/// interface, que a escreve no idioma da tela.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "codigo", rename_all = "snake_case")]
pub enum Aviso {
    /// Biblioteca de uma loja que não abre (disco desconectado, por exemplo).
    BibliotecaIndisponivel {
        caminho: String,
    },
    /// Pasta de jogos avulsos que não abre.
    PastaIndisponivel {
        caminho: String,
    },
    /// O sistema não deixou ler; `motivo` é a mensagem dele.
    LeituraFalhou {
        arquivo: String,
        motivo: String,
    },
    /// Manifesto que não está no formato esperado.
    ArquivoInvalido {
        arquivo: String,
    },
    /// Manifesto ou registro sem um campo obrigatório.
    CamposAusentes {
        arquivo: String,
    },
    IdInvalido {
        arquivo: String,
    },
    /// A pasta de instalação declarada não é de confiança.
    PastaSuspeita {
        arquivo: String,
    },
    /// Uma leitura quebrou; as outras seguiram.
    FalhaInesperada,
}

/// Resultado de uma detecção: o que foi achado e o que deu errado pelo caminho.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Deteccao {
    pub jogos: Vec<JogoDetectado>,
    /// Problemas que não impedem a detecção (biblioteca ausente, manifesto corrompido).
    pub avisos: Vec<Aviso>,
    /// Quanto levou ler cada biblioteca ou pasta: é o que aponta o disco lento no registro.
    pub tempos: Vec<(PathBuf, Duration)>,
}
