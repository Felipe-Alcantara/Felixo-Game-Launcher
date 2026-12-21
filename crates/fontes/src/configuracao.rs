//! O que o usuário configurou e as fontes precisam para detectar jogos.
//!
//! Vive neste crate para `fontes_do_sistema` receber a configuração sem depender da biblioteca;
//! quem a guarda no disco é `felixo-biblioteca`.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Configuracao {
    /// Pastas onde o usuário guarda jogos instalados à mão (fonte `avulsos`).
    #[serde(default)]
    pub pastas_avulsas: Vec<PathBuf>,
}
