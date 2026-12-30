//! Shell do aplicativo: liga a interface (webview) ao núcleo.
//!
//! Só cola: cada comando chama `felixo-fontes` ou `felixo-biblioteca` e devolve os tipos de
//! `felixo-ipc`. Não tem regra de negócio nem testes de unidade (o executável de teste de um
//! crate Tauri não abre no Windows); o que dá para testar mora nos outros crates.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use felixo_biblioteca::{Biblioteca, Filtro, Jogo, Ordem};
use felixo_fontes::{detectar_todas, fontes_do_sistema};
use felixo_ipc::registro::{self, registrar, Nivel};
use felixo_ipc::{
    limitar, listar_fontes, Atualizacao, ErroApp, InfoDaFonte, LIMITE_DA_BUSCA, LIMITE_DO_CAMINHO,
};
use tauri::{Manager, State};

struct Estado {
    biblioteca: Mutex<Biblioteca>,
}

impl Estado {
    fn biblioteca(&self) -> MutexGuard<'_, Biblioteca> {
        // Um pânico em outra thread não corrompe o banco; segue com o que há.
        self.biblioteca
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// Variável que troca a pasta dos dados do aplicativo (a biblioteca fica nela). Serve a testes e
/// a quem quer uma cópia portátil. O Tauri não obedece a `APPDATA` no Windows, então sem ela um
/// teste grava na biblioteca de verdade (medido).
const VARIAVEL_DA_PASTA_DE_DADOS: &str = "FELIXO_GAME_LAUNCHER_DADOS";

fn pasta_de_dados(app: &tauri::App) -> Result<PathBuf, Box<dyn Error>> {
    match std::env::var_os(VARIAVEL_DA_PASTA_DE_DADOS).filter(|valor| !valor.is_empty()) {
        Some(pasta) => Ok(PathBuf::from(pasta)),
        None => Ok(app.path().app_data_dir()?),
    }
}

fn agora() -> i64 {
    let segundos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duracao| duracao.as_secs());
    i64::try_from(segundos).unwrap_or(i64::MAX)
}

#[tauri::command]
async fn atualizar_biblioteca(estado: State<'_, Estado>) -> Result<Atualizacao, ErroApp> {
    registrar(Nivel::Info, "atualização iniciada");
    let inicio = Instant::now();
    let configuracao = estado.biblioteca().configuracao()?;
    // A detecção lê muitos arquivos e discos: roda fora da thread da tela e sem segurar o banco.
    let resultados = tauri::async_runtime::spawn_blocking(move || {
        detectar_todas(&fontes_do_sistema(&configuracao))
    })
    .await
    .map_err(|erro| {
        registrar(Nivel::Erro, &format!("a detecção não terminou: {erro}"));
        ErroApp::Interno(erro.to_string())
    })?;

    let mut total = Atualizacao::default();
    let mut biblioteca = estado.biblioteca();
    let instante = agora();
    for resultado in &resultados {
        if let Some(registro) = registro::atual() {
            let duracao = resultado.duracao.as_millis();
            registro.deteccao(resultado.nome, &resultado.deteccao, duracao);
        }
        let resumo = biblioteca.sincronizar(resultado.id, &resultado.deteccao.jogos, instante)?;
        total.somar(resultado.nome, &resultado.deteccao, &resumo);
    }
    registrar(
        Nivel::Info,
        &format!(
            "atualização concluída em {} ms: {} detectado(s), {} novo(s), {} indisponível(is)",
            inicio.elapsed().as_millis(),
            total.detectados,
            total.novos,
            total.indisponiveis
        ),
    );
    Ok(total)
}

#[tauri::command]
async fn listar_jogos(
    estado: State<'_, Estado>,
    busca: Option<String>,
    ordem: Option<Ordem>,
) -> Result<Vec<Jogo>, ErroApp> {
    if let Some(busca) = &busca {
        limitar(busca, LIMITE_DA_BUSCA)?;
    }
    let filtro = Filtro {
        busca,
        ordem: ordem.unwrap_or_default(),
    };
    Ok(estado.biblioteca().listar(&filtro)?)
}

#[tauri::command]
async fn abrir_jogo(estado: State<'_, Estado>, id: i64) -> Result<(), ErroApp> {
    let configuracao = estado.biblioteca().configuracao()?;
    Ok(estado
        .biblioteca()
        .abrir_jogo(id, &fontes_do_sistema(&configuracao))?)
}

#[tauri::command]
fn listar_fontes_do_aplicativo() -> Vec<InfoDaFonte> {
    listar_fontes()
}

#[tauri::command]
async fn listar_pastas_avulsas(estado: State<'_, Estado>) -> Result<Vec<String>, ErroApp> {
    Ok(estado
        .biblioteca()
        .pastas_avulsas()?
        .iter()
        .map(|pasta| pasta.to_string_lossy().into_owned())
        .collect())
}

#[tauri::command]
async fn adicionar_pasta_avulsa(estado: State<'_, Estado>, pasta: String) -> Result<bool, ErroApp> {
    Ok(estado
        .biblioteca()
        .adicionar_pasta_avulsa(Path::new(limitar(pasta.trim(), LIMITE_DO_CAMINHO)?))?)
}

#[tauri::command]
async fn remover_pasta_avulsa(estado: State<'_, Estado>, pasta: String) -> Result<usize, ErroApp> {
    Ok(estado
        .biblioteca()
        .remover_pasta_avulsa(Path::new(limitar(pasta.trim(), LIMITE_DO_CAMINHO)?))?)
}

#[tauri::command]
async fn ignorar_jogo(estado: State<'_, Estado>, id: i64) -> Result<(), ErroApp> {
    Ok(estado.biblioteca().ignorar_jogo(id)?)
}

#[tauri::command]
async fn listar_pastas_ignoradas(estado: State<'_, Estado>) -> Result<Vec<String>, ErroApp> {
    Ok(estado
        .biblioteca()
        .pastas_ignoradas()?
        .iter()
        .map(|pasta| pasta.to_string_lossy().into_owned())
        .collect())
}

#[tauri::command]
async fn deixar_de_ignorar(estado: State<'_, Estado>, pasta: String) -> Result<bool, ErroApp> {
    // Sem `trim`: o caminho vem da própria lista, como foi gravado.
    Ok(estado
        .biblioteca()
        .deixar_de_ignorar(Path::new(limitar(&pasta, LIMITE_DO_CAMINHO)?))?)
}

/// Onde ficam os registros. Com a pasta de dados trocada (teste, cópia portátil), ficam nela.
fn pasta_dos_registros(app: &tauri::App, dados: &Path) -> Result<PathBuf, Box<dyn Error>> {
    if std::env::var_os(VARIAVEL_DA_PASTA_DE_DADOS).is_some_and(|valor| !valor.is_empty()) {
        return Ok(dados.join("logs"));
    }
    Ok(app.path().app_log_dir()?)
}

#[tauri::command]
fn pasta_de_logs() -> Option<String> {
    registro::atual().map(|registro| registro.pasta().to_string_lossy().into_owned())
}

#[tauri::command]
fn abrir_pasta_de_logs() -> Result<(), ErroApp> {
    // A pasta é a que o próprio aplicativo escolheu: a tela não passa caminho nenhum.
    let registro = registro::atual().ok_or_else(|| ErroApp::Interno("sem registro".into()))?;
    open::that_detached(registro.pasta()).map_err(|erro| {
        registrar(
            Nivel::Erro,
            &format!("não abri a pasta dos registros: {erro}"),
        );
        ErroApp::Interno(erro.to_string())
    })
}

pub fn run() {
    tauri::Builder::default()
        // Só o seletor de pasta, para escolher onde ficam os jogos avulsos.
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let pasta = pasta_de_dados(app)?;
            let registro = registro::iniciar(pasta_dos_registros(app, &pasta)?);
            registro.escrever(
                Nivel::Info,
                concat!("aplicativo iniciado, versão ", env!("CARGO_PKG_VERSION")),
            );
            let biblioteca =
                Biblioteca::abrir(&pasta.join("biblioteca.db")).inspect_err(|erro| {
                    registro.escrever(Nivel::Erro, &format!("não abri a biblioteca: {erro}"));
                })?;
            app.manage(Estado {
                biblioteca: Mutex::new(biblioteca),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            atualizar_biblioteca,
            listar_jogos,
            abrir_jogo,
            listar_fontes_do_aplicativo,
            listar_pastas_avulsas,
            adicionar_pasta_avulsa,
            remover_pasta_avulsa,
            ignorar_jogo,
            listar_pastas_ignoradas,
            deixar_de_ignorar,
            pasta_de_logs,
            abrir_pasta_de_logs
        ])
        .run(tauri::generate_context!())
        .expect("não foi possível iniciar o aplicativo");
}
