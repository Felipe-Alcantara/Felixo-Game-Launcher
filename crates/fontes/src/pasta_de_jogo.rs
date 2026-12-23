//! Reconhecer um jogo instalado à mão a partir da pasta dele.
//!
//! Jogos sem loja não têm manifesto: o que existe é uma pasta com arquivos. Este módulo decide
//! se uma pasta é um jogo, qual é o executável principal e quanto ela pesa. Serve aos jogos
//! avulsos (pastas que o usuário indica) e à varredura profunda (marcadores de arquivo).

use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::thread;

/// Quantos níveis de subpasta a escolha do executável olha. Jogos guardam o programa na raiz,
/// em `bin/` ou em `Binaries/Win64/`; mais fundo que isso já é material do jogo, não o programa.
const PROFUNDIDADE_DO_EXECUTAVEL: usize = 3;

/// Teto de entradas lidas ao procurar o executável, para uma pasta enorme não travar a detecção.
const ENTRADAS_POR_PASTA: usize = 20_000;

/// Prefixos (já em minúsculas) de programas que acompanham o jogo mas não o abrem.
const PREFIXOS_IGNORADOS: &[&str] = &[
    "unins",
    "vc_redist",
    "dotnet",
    "ndp",
    "oalinst",
    "physx",
    "unitycrashhandler",
    "ue4prereq",
    "ue5prereq",
    "notification_helper",
    "createdump",
    "updater",
];

/// Pedaços (em minúsculas) que, em qualquer ponto do nome, marcam um instalador ou um relator de
/// falha. Só o começo não basta: `TLauncher-Installer-1.9.5.1.exe` foi medido numa pasta real.
const FRAGMENTOS_IGNORADOS: &[&str] = &[
    "installer",
    "uninstall",
    "setup",
    "redist",
    "crashhandler",
    "crashreport",
    "crashpad",
];

/// Pedaços de nome que indicam ferramenta ou servidor em vez do jogo; não excluem, só pesam menos.
const NOMES_SUSPEITOS: &[&str] = &[
    "server",
    "dedicated",
    "editor",
    "config",
    "settings",
    "tool",
];

/// Pastas (em minúsculas) onde não vale procurar o programa do jogo.
const PASTAS_IGNORADAS: &[&str] = &[
    "redist",
    "redistributables",
    "_commonredist",
    "commonredist",
    "directx",
    "dotnet",
    "vcredist",
    "__installer",
    "crashpad",
    "engine",
    "monobleedingedge",
    "mono",
    "streamingassets",
    "plugins",
    "support",
    "tools",
];

/// Subpastas onde um jogo costuma guardar o programa quando a raiz não o tem.
const PASTAS_DO_PROGRAMA: &[&str] = &["bin", "bin32", "bin64", "binaries", "x64", "x86", "game"];

/// O executável que mais provavelmente abre o jogo desta pasta, ou `None` se só há
/// instaladores e utilitários.
pub fn escolher_executavel(pasta: &Path) -> Option<PathBuf> {
    let nome_da_pasta = normalizar(&nome_da_pasta(pasta));
    let mut melhor: Option<(i64, PathBuf)> = None;
    percorrer(pasta, 0, &mut |caminho, profundidade| {
        let Some(pontos) = pontuar(caminho, profundidade, &nome_da_pasta) else {
            return;
        };
        let melhor_que_o_atual = match &melhor {
            None => true,
            // Empate: o caminho mais curto, e por fim a ordem alfabética, para o resultado não
            // depender da ordem em que o disco lista os arquivos.
            Some((atuais, atual)) => {
                pontos > *atuais
                    || (pontos == *atuais
                        && (caminho.as_os_str().len(), caminho)
                            < (atual.as_os_str().len(), atual.as_path()))
            }
        };
        if melhor_que_o_atual {
            melhor = Some((pontos, caminho.to_path_buf()));
        }
    });
    melhor.map(|(_, caminho)| caminho)
}

/// Uma pasta dentro de uma pasta de jogos do usuário é um jogo quando tem o programa na raiz
/// ou numa subpasta típica (`bin`, `Binaries`). Se não, é só um contêiner de outros jogos, e o
/// chamador deve olhar dentro dela. Devolve o executável principal quando é um jogo.
pub fn reconhecer_jogo(pasta: &Path) -> Option<PathBuf> {
    if !tem_programa_na_raiz_ou_em_pasta_tipica(pasta) {
        return None;
    }
    escolher_executavel(pasta)
}

fn tem_programa_na_raiz_ou_em_pasta_tipica(pasta: &Path) -> bool {
    let Ok(entradas) = fs::read_dir(pasta) else {
        return false;
    };
    for entrada in entradas.flatten().take(ENTRADAS_POR_PASTA) {
        let caminho = entrada.path();
        let Ok(tipo) = entrada.file_type() else {
            continue;
        };
        if tipo.is_file() && e_programa(&caminho) && !e_ignorado(&caminho) {
            return true;
        }
        if tipo.is_dir() && e_pasta_do_programa(&caminho) && tem_programa_dentro(&caminho, 0) {
            return true;
        }
        // Jogo Unreal sem programa na raiz: o programa mora em `<Projeto>/Binaries/<Plataforma>`.
        // Sem esta regra a raiz seria tomada por contêiner e o projeto e a `Engine`, por dois jogos.
        let binaries = caminho.join("Binaries");
        if tipo.is_dir() && !pasta_a_ignorar(&caminho) && tem_programa_dentro(&binaries, 1) {
            return true;
        }
    }
    false
}

/// Há um programa utilizável em `pasta` ou nas subpastas dela, até a profundidade limite.
fn tem_programa_dentro(pasta: &Path, profundidade: usize) -> bool {
    let mut achou = false;
    percorrer(pasta, profundidade, &mut |caminho, _| {
        if !e_ignorado(caminho) {
            achou = true;
        }
    });
    achou
}

fn e_pasta_do_programa(pasta: &Path) -> bool {
    pasta
        .file_name()
        .and_then(OsStr::to_str)
        .is_some_and(|nome| PASTAS_DO_PROGRAMA.contains(&nome.to_lowercase().as_str()))
}

/// Chama `ao_achar` com cada programa encontrado em `pasta`, descendo até o limite e pulando
/// pastas de redistribuíveis e de material do jogo.
fn percorrer(pasta: &Path, profundidade: usize, ao_achar: &mut dyn FnMut(&Path, usize)) {
    let Ok(entradas) = fs::read_dir(pasta) else {
        return;
    };
    for entrada in entradas.flatten().take(ENTRADAS_POR_PASTA) {
        let caminho = entrada.path();
        let Ok(tipo) = entrada.file_type() else {
            continue;
        };
        if tipo.is_file() {
            if e_programa(&caminho) {
                ao_achar(&caminho, profundidade);
            }
        } else if tipo.is_dir()
            && profundidade < PROFUNDIDADE_DO_EXECUTAVEL
            && !pasta_a_ignorar(&caminho)
        {
            percorrer(&caminho, profundidade + 1, ao_achar);
        }
    }
}

fn pasta_a_ignorar(pasta: &Path) -> bool {
    let Some(nome) = pasta.file_name().and_then(OsStr::to_str) else {
        return false;
    };
    let nome = nome.to_lowercase();
    // `Jogo_Data` é o material de um jogo Unity: grande, e sem programa útil.
    PASTAS_IGNORADAS.contains(&nome.as_str()) || nome.ends_with("_data")
}

/// Pontua um programa candidato; `None` descarta (instalador, utilitário).
fn pontuar(caminho: &Path, profundidade: usize, nome_da_pasta: &str) -> Option<i64> {
    if e_ignorado(caminho) {
        return None;
    }
    let nome = caminho.file_stem()?.to_string_lossy().to_lowercase();
    let normalizado = normalizar(&nome);
    let mut pontos = -10 * i64::try_from(profundidade).unwrap_or(0);

    if !nome_da_pasta.is_empty() {
        if normalizado == nome_da_pasta {
            pontos += 100;
        } else if normalizado.len() >= 3
            && (normalizado.contains(nome_da_pasta) || nome_da_pasta.contains(&normalizado))
        {
            pontos += 60;
        }
    }
    if nome.ends_with("-shipping") {
        pontos += 40; // o programa de verdade de um jogo Unreal
    }
    if tem_pasta_de_dados_ao_lado(caminho, &nome) {
        pontos += 80; // `Jogo.exe` com `Jogo_Data` ao lado: é o jogo Unity
    }
    if NOMES_SUSPEITOS
        .iter()
        .any(|suspeito| nome.contains(suspeito))
    {
        pontos -= 30;
    }
    // Desempate por tamanho: o programa do jogo costuma ser o maior. Limitado para não vencer
    // os critérios acima.
    let megabytes = caminho
        .metadata()
        .map_or(0, |meta| meta.len() / (5 * 1024 * 1024));
    pontos += i64::try_from(megabytes.min(30)).unwrap_or(30);
    Some(pontos)
}

fn tem_pasta_de_dados_ao_lado(caminho: &Path, nome_em_minusculas: &str) -> bool {
    let Some(irma) = caminho.parent() else {
        return false;
    };
    let procurada = format!("{nome_em_minusculas}_data");
    fs::read_dir(irma).is_ok_and(|entradas| {
        entradas.flatten().any(|entrada| {
            entrada.file_type().is_ok_and(|tipo| tipo.is_dir())
                && entrada.file_name().to_string_lossy().to_lowercase() == procurada
        })
    })
}

/// Instaladores, redistribuíveis e relatores de falha: acompanham o jogo, não o abrem.
fn e_ignorado(caminho: &Path) -> bool {
    let Some(nome) = caminho.file_stem() else {
        return true;
    };
    let nome = nome.to_string_lossy().to_lowercase();
    PREFIXOS_IGNORADOS
        .iter()
        .any(|prefixo| nome.starts_with(prefixo))
        || FRAGMENTOS_IGNORADOS
            .iter()
            .any(|fragmento| nome.contains(fragmento))
}

/// Este arquivo é um programa que dá para iniciar neste sistema?
fn e_programa(caminho: &Path) -> bool {
    let extensao = caminho
        .extension()
        .map(|ext| ext.to_string_lossy().to_lowercase());
    if cfg!(windows) {
        return extensao.as_deref() == Some("exe");
    }
    match extensao.as_deref() {
        Some("sh" | "appimage" | "x86_64" | "command") => true,
        Some(_) => false,
        None => tem_permissao_de_execucao(caminho),
    }
}

#[cfg(unix)]
fn tem_permissao_de_execucao(caminho: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    caminho
        .metadata()
        .is_ok_and(|meta| meta.permissions().mode() & 0o111 != 0)
}

#[cfg(not(unix))]
fn tem_permissao_de_execucao(_caminho: &Path) -> bool {
    false
}

fn nome_da_pasta(pasta: &Path) -> String {
    pasta
        .file_name()
        .map(|nome| nome.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Só letras e dígitos, em minúsculas: `Half-Life 2` e `half_life2` viram a mesma coisa.
fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Junta `relativo` à pasta do jogo só se ele ficar dentro dela. Lojas guardam o programa
/// principal como caminho relativo no manifesto; um manifesto adulterado ou corrompido não pode
/// apontá-lo para fora da instalação, porque esse caminho será o plano B da abertura.
pub(crate) fn dentro_da_pasta(pasta: &Path, relativo: &str) -> Option<PathBuf> {
    let relativo = Path::new(relativo);
    let seguro = !relativo.as_os_str().is_empty()
        && relativo
            .components()
            .all(|parte| matches!(parte, Component::Normal(_)));
    seguro.then(|| pasta.join(relativo))
}

/// Chave para reconhecer a mesma pasta escrita de jeitos diferentes (o registro do Windows
/// guarda `c:/steam` e o VDF guarda `C:\Steam`). É só texto, de propósito: perguntar ao disco
/// (`canonicalize`) custa segundos por consulta quando a unidade está ausente.
// shortcut: não resolve links simbólicos; dois links para a mesma pasta só repetem avisos.
pub fn chave_da_pasta(pasta: &Path) -> String {
    let texto = pasta.to_string_lossy();
    if cfg!(windows) {
        texto
            .replace('\\', "/")
            .trim_end_matches('/')
            .to_lowercase()
    } else {
        texto.trim_end_matches('/').to_owned()
    }
}

/// `pasta` é a própria `base` ou fica dentro dela? Compara pela [`chave_da_pasta`], sem tocar o
/// disco, e só em fronteira de nome: `/jogos/abc` não está dentro de `/jogos/ab`.
pub fn esta_dentro(pasta: &Path, base: &Path) -> bool {
    let (pasta, base) = (chave_da_pasta(pasta), chave_da_pasta(base));
    pasta == base || pasta.starts_with(&format!("{base}/"))
}

/// Nomes de pasta que dizem o tipo de conteúdo, não o jogo (medidos em pastas reais: a Riot
/// instala o VALORANT em `VALORANT/live`). Neles vale o nome da pasta de cima.
const NOMES_GENERICOS: &[&str] = &[
    "live",
    "game",
    "bin",
    "release",
    "build",
    "windows",
    "win64",
    "win32",
    "x64",
    "x86",
    "app",
    "installed",
    "install",
    "jogo instalado",
    "jogo",
];

/// Nome que a biblioteca mostra para a pasta de um jogo avulso.
pub fn nome_para_exibir(pasta: &Path) -> String {
    let nome = nome_da_pasta(pasta);
    let aparado = nome.trim();
    if aparado.is_empty() {
        return pasta.display().to_string();
    }
    if NOMES_GENERICOS.contains(&aparado.to_lowercase().as_str()) {
        let de_cima = pasta.parent().map(nome_da_pasta).unwrap_or_default();
        if !de_cima.trim().is_empty() {
            return de_cima.trim().to_owned();
        }
    }
    aparado.to_owned()
}

/// Soma o tamanho dos arquivos de `pasta`. Não segue links simbólicos, para não contar duas
/// vezes nem sair da pasta. `cancelar` é consultado a cada pasta; se devolver `true`, a conta
/// para e o resultado é `None`, porque um número parcial seria enganoso.
pub fn tamanho_da_pasta(pasta: &Path, cancelar: &dyn Fn() -> bool) -> Option<u64> {
    let mut total: u64 = 0;
    let mut pendentes = vec![pasta.to_path_buf()];
    while let Some(atual) = pendentes.pop() {
        if cancelar() {
            return None;
        }
        // shortcut: pasta ilegível (permissão, disco que saiu) conta como vazia em vez de abortar.
        let Ok(entradas) = fs::read_dir(&atual) else {
            continue;
        };
        for entrada in entradas.flatten() {
            let Ok(tipo) = entrada.file_type() else {
                continue;
            };
            if tipo.is_symlink() {
                continue;
            }
            if tipo.is_dir() {
                pendentes.push(entrada.path());
            } else if let Ok(meta) = entrada.metadata() {
                total = total.saturating_add(meta.len());
            }
        }
    }
    Some(total)
}

/// Quantos tamanhos de pasta se calculam ao mesmo tempo. Cada conta lê muitos arquivos; mais
/// que isso só disputa o disco.
const CALCULOS_EM_PARALELO: usize = 8;

/// Calcula o tamanho de cada pasta com poucas threads, mantendo a ordem da entrada.
pub fn tamanhos_em_paralelo(pastas: &[PathBuf]) -> Vec<Option<u64>> {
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

/// Este nome de arquivo denuncia um jogo instalado à mão? (marcadores de `FONTES-DE-JOGOS.md`)
pub fn e_marcador_de_jogo(nome_do_arquivo: &OsStr) -> bool {
    let nome = nome_do_arquivo.to_string_lossy().to_lowercase();
    matches!(
        nome.as_str(),
        "unityplayer.dll" | "gameassembly.dll" | "steam_api.dll" | "steam_api64.dll"
    ) || nome.ends_with("-shipping.exe")
        || (nome.starts_with("goggame-") && nome.ends_with(".info"))
}

/// A pasta do jogo a partir do arquivo marcador. Num jogo Unreal o marcador mora em
/// `<Jogo>/<Projeto>/Binaries/<Plataforma>/`, e a pasta do jogo é `<Jogo>`; nos demais é a
/// própria pasta do marcador.
pub fn raiz_do_jogo_pelo_marcador(marcador: &Path) -> Option<PathBuf> {
    let pasta = marcador.parent()?;
    let binaries = pasta.parent();
    let e_binaries = binaries
        .and_then(Path::file_name)
        .is_some_and(|nome| nome.to_string_lossy().eq_ignore_ascii_case("binaries"));
    if e_binaries {
        // `<Jogo>/<Projeto>/Binaries/<Plataforma>`: sobe do Binaries para o projeto e dele para o jogo.
        let raiz = binaries?.parent()?.parent()?;
        return Some(raiz.to_path_buf());
    }
    Some(pasta.to_path_buf())
}

#[cfg(test)]
mod testes {
    use tempfile::TempDir;

    use super::*;

    /// Cria um "programa" do sistema atual (`.exe` no Windows; `.sh` executável nos demais).
    fn programa(pasta: &Path, base: &str, bytes: usize) -> PathBuf {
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
        caminho
    }

    fn nome_do(caminho: &Path) -> String {
        caminho.file_stem().unwrap().to_string_lossy().into_owned()
    }

    #[test]
    fn prefere_o_programa_com_o_nome_da_pasta_a_um_maior() {
        let tmp = TempDir::new().unwrap();
        let jogo = tmp.path().join("Super Aventura");
        programa(&jogo, "SuperAventura", 10);
        programa(&jogo, "ferramenta", 9_000_000);

        let escolhido = escolher_executavel(&jogo).unwrap();

        assert_eq!(nome_do(&escolhido), "SuperAventura");
    }

    #[test]
    fn ignora_instaladores_e_relatores_de_falha() {
        let tmp = TempDir::new().unwrap();
        let jogo = tmp.path().join("Jogo");
        programa(&jogo, "unins000", 5_000_000);
        programa(&jogo, "vcredist_x64", 5_000_000);
        programa(&jogo, "UnityCrashHandler64", 5_000_000);
        programa(&jogo, "Jogo", 10);

        assert_eq!(nome_do(&escolher_executavel(&jogo).unwrap()), "Jogo");
    }

    #[test]
    fn pasta_so_com_instaladores_nao_tem_executavel() {
        let tmp = TempDir::new().unwrap();
        let pasta = tmp.path().join("Instalador");
        programa(&pasta, "setup", 100);
        programa(&pasta, "uninstall", 100);

        assert_eq!(escolher_executavel(&pasta), None);
        assert_eq!(reconhecer_jogo(&pasta), None);
    }

    #[test]
    fn jogo_unity_e_reconhecido_pela_pasta_de_dados_ao_lado() {
        let tmp = TempDir::new().unwrap();
        let jogo = tmp.path().join("Pasta Qualquer");
        let programa_unity = programa(&jogo, "Aventura", 10);
        fs::create_dir_all(jogo.join("Aventura_Data")).unwrap();
        programa(&jogo, "Outro", 40_000_000);

        assert_eq!(escolher_executavel(&jogo).unwrap(), programa_unity);
    }

    #[test]
    fn jogo_unreal_abre_pelo_programa_da_raiz_e_nao_pelo_shipping() {
        let tmp = TempDir::new().unwrap();
        let jogo = tmp.path().join("Arena");
        let da_raiz = programa(&jogo, "Arena", 10);
        programa(
            &jogo.join("Arena/Binaries/Win64"),
            "Arena-Win64-Shipping",
            50_000_000,
        );

        assert_eq!(escolher_executavel(&jogo).unwrap(), da_raiz);
    }

    #[test]
    fn sem_programa_na_raiz_o_shipping_do_unreal_serve() {
        let tmp = TempDir::new().unwrap();
        let jogo = tmp.path().join("Arena");
        let shipping = programa(
            &jogo.join("Arena/Binaries/Win64"),
            "Arena-Win64-Shipping",
            10,
        );

        assert_eq!(escolher_executavel(&jogo).unwrap(), shipping);
    }

    #[test]
    fn executavel_dentro_de_pasta_de_redistribuiveis_e_ignorado() {
        let tmp = TempDir::new().unwrap();
        let jogo = tmp.path().join("Jogo");
        programa(&jogo.join("_CommonRedist/DirectX"), "instalar_dx", 100);
        let real = programa(&jogo.join("bin"), "motor", 10);

        assert_eq!(escolher_executavel(&jogo).unwrap(), real);
    }

    #[test]
    fn servidor_dedicado_perde_para_o_jogo() {
        let tmp = TempDir::new().unwrap();
        let jogo = tmp.path().join("Mundo");
        programa(&jogo, "DedicatedServer", 80_000_000);
        let cliente = programa(&jogo, "cliente", 10);

        assert_eq!(escolher_executavel(&jogo).unwrap(), cliente);
    }

    #[test]
    fn escolha_e_deterministica_em_caso_de_empate() {
        let tmp = TempDir::new().unwrap();
        let jogo = tmp.path().join("Xis");
        programa(&jogo, "beta", 10);
        programa(&jogo, "alfa", 10);

        assert_eq!(nome_do(&escolher_executavel(&jogo).unwrap()), "alfa");
    }

    #[test]
    fn pasta_com_programa_na_raiz_ou_em_bin_e_jogo_e_conteiner_nao_e() {
        let tmp = TempDir::new().unwrap();
        let na_raiz = tmp.path().join("NaRaiz");
        programa(&na_raiz, "NaRaiz", 10);
        let em_bin = tmp.path().join("EmBin");
        programa(&em_bin.join("bin"), "EmBin", 10);
        // `Contêiner` guarda jogos dentro de pastas próprias e não tem programa seu. O instalador
        // solto na raiz é um caso real medido: o nome não começa por "install".
        let conteiner = tmp.path().join("Jogos piratas");
        programa(&conteiner.join("Filho/Filho"), "Neto", 10);
        programa(&conteiner, "TLauncher-Installer-1.9.5.1", 26_000_000);
        fs::create_dir_all(conteiner.join("Vazio")).unwrap();

        assert!(reconhecer_jogo(&na_raiz).is_some());
        assert!(reconhecer_jogo(&em_bin).is_some());
        assert_eq!(reconhecer_jogo(&conteiner), None);
    }

    #[test]
    fn jogo_unreal_sem_programa_na_raiz_e_um_jogo_so_e_a_engine_nao_conta() {
        let tmp = TempDir::new().unwrap();
        let jogo = tmp.path().join("Fortnite");
        let shipping = programa(
            &jogo.join("FortniteGame/Binaries/Win64"),
            "FortniteClient-Win64-Shipping",
            10,
        );
        programa(&jogo.join("Engine/Binaries/Win64"), "EpicWebHelper", 10);

        assert_eq!(reconhecer_jogo(&jogo), Some(shipping));
    }

    #[test]
    fn pasta_que_nao_existe_nao_e_jogo() {
        let tmp = TempDir::new().unwrap();

        assert_eq!(reconhecer_jogo(&tmp.path().join("fantasma")), None);
        assert_eq!(escolher_executavel(&tmp.path().join("fantasma")), None);
    }

    #[test]
    fn tamanho_soma_os_arquivos_de_todas_as_subpastas() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join("a/b")).unwrap();
        fs::write(tmp.path().join("raiz.bin"), vec![0; 10]).unwrap();
        fs::write(tmp.path().join("a/um.bin"), vec![0; 20]).unwrap();
        fs::write(tmp.path().join("a/b/dois.bin"), vec![0; 30]).unwrap();

        assert_eq!(tamanho_da_pasta(tmp.path(), &|| false), Some(60));
    }

    #[test]
    fn tamanho_cancelado_nao_devolve_numero_parcial() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("x.bin"), vec![0; 10]).unwrap();

        assert_eq!(tamanho_da_pasta(tmp.path(), &|| true), None);
    }

    #[test]
    fn tamanho_de_pasta_ausente_e_zero_e_nao_erro() {
        let tmp = TempDir::new().unwrap();

        assert_eq!(
            tamanho_da_pasta(&tmp.path().join("sumiu"), &|| false),
            Some(0)
        );
    }

    #[test]
    fn marcadores_conhecidos_sao_reconhecidos_sem_diferenciar_maiusculas() {
        for nome in [
            "UnityPlayer.dll",
            "GameAssembly.dll",
            "steam_api64.dll",
            "Steam_Api.dll",
            "Arena-Win64-Shipping.exe",
            "goggame-1207658930.info",
        ] {
            assert!(e_marcador_de_jogo(OsStr::new(nome)), "{nome}");
        }
        for nome in ["readme.txt", "game.exe", "steam.dll", "goggame.info"] {
            assert!(!e_marcador_de_jogo(OsStr::new(nome)), "{nome}");
        }
    }

    #[test]
    fn raiz_do_jogo_unreal_sobe_de_binaries_para_a_pasta_do_jogo() {
        let marcador = Path::new("/jogos/Arena/Arena/Binaries/Win64/Arena-Win64-Shipping.exe");

        assert_eq!(
            raiz_do_jogo_pelo_marcador(marcador),
            Some(PathBuf::from("/jogos/Arena"))
        );
    }

    #[test]
    fn raiz_do_jogo_comum_e_a_pasta_do_marcador() {
        let marcador = Path::new("/jogos/Aventura/UnityPlayer.dll");

        assert_eq!(
            raiz_do_jogo_pelo_marcador(marcador),
            Some(PathBuf::from("/jogos/Aventura"))
        );
    }

    #[test]
    fn esta_dentro_respeita_a_fronteira_do_nome_da_pasta() {
        let dentro = |a: &str, b: &str| esta_dentro(Path::new(a), Path::new(b));

        assert!(dentro("/jogos/abc", "/jogos/abc"));
        assert!(dentro("/jogos/abc/bin", "/jogos/abc"));
        assert!(dentro("/jogos/abc/bin", "/jogos/abc/"));
        assert!(!dentro("/jogos/abcd", "/jogos/abc"));
        assert!(!dentro("/jogos", "/jogos/abc"));
    }

    #[cfg(windows)]
    #[test]
    fn no_windows_a_comparacao_ignora_caixa_e_tipo_de_barra() {
        assert!(esta_dentro(
            Path::new("C:\\Steam\\jogo"),
            Path::new("c:/steam")
        ));
    }

    #[test]
    fn nome_generico_de_pasta_usa_o_nome_da_pasta_de_cima() {
        let nome = |caminho: &str| nome_para_exibir(Path::new(caminho));

        assert_eq!(nome("/riot/VALORANT/live"), "VALORANT");
        assert_eq!(nome("/riot/Teamfight Tactics/Live"), "Teamfight Tactics");
        assert_eq!(nome("/gta/01. GTA 3 DE/Jogo instalado"), "01. GTA 3 DE");
        assert_eq!(nome("/jogos/Celeste"), "Celeste", "nome próprio não muda");
        assert_eq!(nome("/live"), "live", "sem pasta de cima, fica como está");
    }

    #[test]
    fn nome_para_exibir_usa_o_nome_da_pasta_e_nunca_fica_vazio() {
        assert_eq!(
            nome_para_exibir(Path::new("/jogos/  Half-Life 2 ")),
            "Half-Life 2"
        );
        assert_eq!(nome_para_exibir(Path::new("/")), "/");
    }
}
