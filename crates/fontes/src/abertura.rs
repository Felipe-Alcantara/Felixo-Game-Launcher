//! Abrir um programa a partir do caminho dele: o plano B da abertura híbrida e o que as
//! fontes sem launcher (jogos avulsos, emuladores) usam sempre.

use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;

use crate::ErroFonte;

/// Erro do Windows para "a operação pede elevação" (o executável exige administrador).
#[cfg(windows)]
const ELEVACAO_NECESSARIA: i32 = 740;

/// Inicia `executavel` sem esperar por ele.
///
/// A pasta de trabalho importa: muitos jogos procuram os próprios arquivos a partir dela. Sem
/// `pasta_de_trabalho`, usa a pasta do executável.
pub fn abrir_executavel(
    executavel: &Path,
    pasta_de_trabalho: Option<&Path>,
    argumentos: &[OsString],
) -> Result<(), ErroFonte> {
    if !existe_como_programa(executavel) {
        return Err(ErroFonte::ExecutavelAusente(executavel.to_path_buf()));
    }
    let pasta = pasta_de_trabalho
        .filter(|pasta| pasta.is_dir())
        .or_else(|| executavel.parent().filter(|pasta| pasta.is_dir()));

    // Pacote `.app` do macOS é uma pasta, e quem sabe abri-lo é o próprio sistema.
    if executavel.is_dir() {
        return open::that_detached(executavel).map_err(ErroFonte::Abrir);
    }

    let mut comando = Command::new(executavel);
    comando
        .args(argumentos)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(pasta) = pasta {
        comando.current_dir(pasta);
    }
    match comando.spawn() {
        Ok(mut filho) => {
            // Sem alguém esperando, no Linux e no macOS o jogo encerrado viraria um processo zumbi
            // até o aplicativo fechar.
            thread::spawn(move || {
                let _ = filho.wait();
            });
            Ok(())
        }
        #[cfg(windows)]
        Err(erro) if erro.raw_os_error() == Some(ELEVACAO_NECESSARIA) => {
            // Jogo que exige administrador: o `ShellExecute` mostra o aviso do UAC, o
            // `CreateProcess` só devolve erro.
            open::that_detached(executavel).map_err(ErroFonte::Abrir)
        }
        Err(erro) => Err(ErroFonte::Abrir(erro)),
    }
}

/// Inicia `executavel` com um único argumento repassado **literalmente** ao Windows, sem o
/// escape que a biblioteca padrão aplicaria. A Battle.net só entende `--exec="launch Pro"` com
/// as aspas dentro do argumento; o escape normal as trocaria por `\"`.
#[cfg(windows)]
pub fn abrir_com_argumento_literal(executavel: &Path, argumento: &str) -> Result<(), ErroFonte> {
    use std::os::windows::process::CommandExt;

    if !executavel.is_file() {
        return Err(ErroFonte::ExecutavelAusente(executavel.to_path_buf()));
    }
    let mut comando = Command::new(executavel);
    comando
        .raw_arg(argumento)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(pasta) = executavel.parent().filter(|pasta| pasta.is_dir()) {
        comando.current_dir(pasta);
    }
    let mut filho = comando.spawn().map_err(ErroFonte::Abrir)?;
    thread::spawn(move || {
        let _ = filho.wait();
    });
    Ok(())
}

/// Só o Windows tem esse jeito de repassar argumentos; nos outros sistemas não há launcher que o exija.
#[cfg(not(windows))]
pub fn abrir_com_argumento_literal(_executavel: &Path, _argumento: &str) -> Result<(), ErroFonte> {
    Err(ErroFonte::SemLauncher)
}

/// Existe e dá para tentar iniciar: arquivo comum ou pacote `.app` no macOS.
fn existe_como_programa(caminho: &Path) -> bool {
    if cfg!(target_os = "macos") && caminho.is_dir() {
        return caminho.extension().is_some_and(|ext| ext == "app");
    }
    if !caminho.is_file() {
        return false;
    }
    e_executavel(caminho)
}

#[cfg(unix)]
fn e_executavel(caminho: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    caminho
        .metadata()
        .is_ok_and(|meta| meta.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn e_executavel(_caminho: &Path) -> bool {
    true // no Windows quem decide é o sistema, na hora de iniciar
}

#[cfg(test)]
mod testes {
    use std::fs;
    use std::time::{Duration, Instant};

    use tempfile::TempDir;

    use super::*;

    /// Cria um programa inofensivo que só grava `marcador.txt` ao lado de si.
    pub(crate) fn programa_que_deixa_um_marcador(pasta: &Path) -> std::path::PathBuf {
        let (nome, texto) = if cfg!(windows) {
            ("jogo.cmd", "@echo ok> \"%~dp0marcador.txt\"\r\n")
        } else {
            (
                "jogo.sh",
                "#!/bin/sh\necho ok > \"$(dirname \"$0\")/marcador.txt\"\n",
            )
        };
        let caminho = pasta.join(nome);
        fs::write(&caminho, texto).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&caminho, fs::Permissions::from_mode(0o755)).unwrap();
        }
        caminho
    }

    fn esperar(marcador: &Path) -> bool {
        let limite = Instant::now() + Duration::from_secs(10);
        while Instant::now() < limite {
            if marcador.exists() {
                return true;
            }
            thread::sleep(Duration::from_millis(50));
        }
        false
    }

    #[test]
    fn abre_o_programa_com_a_pasta_do_jogo_como_pasta_de_trabalho() {
        let tmp = TempDir::new().unwrap();
        let programa = programa_que_deixa_um_marcador(tmp.path());

        abrir_executavel(&programa, None, &[]).unwrap();

        assert!(esperar(&tmp.path().join("marcador.txt")));
    }

    #[test]
    fn executavel_que_nao_existe_e_recusado_sem_tentar_iniciar() {
        let tmp = TempDir::new().unwrap();

        let erro = abrir_executavel(&tmp.path().join("sumiu.exe"), None, &[]).unwrap_err();

        assert!(matches!(erro, ErroFonte::ExecutavelAusente(_)));
    }

    #[test]
    fn pasta_comum_nao_e_um_programa() {
        let tmp = TempDir::new().unwrap();

        let erro = abrir_executavel(tmp.path(), None, &[]).unwrap_err();

        assert!(matches!(erro, ErroFonte::ExecutavelAusente(_)));
    }

    #[cfg(unix)]
    #[test]
    fn arquivo_sem_permissao_de_execucao_e_recusado() {
        let tmp = TempDir::new().unwrap();
        let arquivo = tmp.path().join("texto");
        fs::write(&arquivo, "não é programa").unwrap();

        let erro = abrir_executavel(&arquivo, None, &[]).unwrap_err();

        assert!(matches!(erro, ErroFonte::ExecutavelAusente(_)));
    }
}
