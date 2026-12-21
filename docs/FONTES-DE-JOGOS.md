# Fontes de jogos

> **O que é:** como cada loja ou launcher guarda os jogos instalados e como abri-los. É a base para escrever um adaptador novo.
> **Quando usar:** ao implementar ou revisar uma fonte. O contrato que cada fonte segue está em [ARQUITETURA.md](ARQUITETURA.md).
> **Estado:** levantamento feito no Windows. A coluna *Verificação* diz o que foi **conferido de fato** e o que ainda é **a verificar**; não trate "a verificar" como fato.

| Fonte | Como detectar | Como abrir | Sistemas | Verificação |
| --- | --- | --- | --- | --- |
| Steam | `steamapps/libraryfolders.vdf` lista as bibliotecas; cada uma tem `steamapps/appmanifest_<appid>.acf` com `name`, `installdir`, `SizeOnDisk` e `StateFlags` (o bit 4 indica instalação completa) | `steam://rungameid/<appid>` | Windows, Linux, macOS | Detecção implementada e conferida contra uma instalação real no Windows; a abertura (`steam://`) ainda não foi testada de ponta a ponta |
| Epic Games | `%ProgramData%\Epic\EpicGamesLauncher\Data\Manifests\*.item` (JSON em UTF-8, com `DisplayName` e `InstallLocation`) | `com.epicgames.launcher://apps/<AppName>?action=launch&silent=true` | Windows; macOS a verificar | Leitura implementada a partir do formato documentado; **não conferida contra um manifesto real** (este computador não tem jogos instalados pela Epic) e a abertura não foi testada. Os testes usam manifestos fabricados |
| GOG | Registro `HKLM\SOFTWARE\WOW6432Node\GOG.com\Games` e arquivos `goggame-<id>.info` na pasta do jogo | Executável do jogo (a GOG não tem protocolo de abertura) | Windows | Leitura implementada a partir da documentação; **não conferida contra uma instalação real** (sem GOG Galaxy neste computador). Os testes usam chaves de registro fabricadas |
| Riot Games | `%ProgramData%\Riot Games\Metadata\` e a pasta do Riot Client | `RiotClientServices.exe --launch-product=<produto> --launch-patchline=live` | Windows | Pasta de metadados conferida; argumentos a verificar |
| Ubisoft Connect | Registro `HKLM\SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs` | `uplay://launch/<id>/0` | Windows | A verificar |
| Battle.net | `%ProgramData%\Battle.net\Agent\product.db` (formato binário) e entradas de desinstalação | `Battle.net.exe --exec="launch <produto>"` | Windows | A verificar |
| Rockstar | Registro `HKLM\SOFTWARE\WOW6432Node\Rockstar Games` e entradas de desinstalação com `InstallLocation` | Executável do jogo | Windows | Entradas de desinstalação conferidas |
| EA app | `%ProgramData%\EA Desktop` e entradas de desinstalação | `origin2://game/launch/?offerIds=<id>` | Windows | A verificar |
| Microsoft Store e Xbox | Pacotes instalados (`Get-AppxPackage`) e a pasta `XboxGames` | `shell:AppsFolder\<PackageFamilyName>!<AppId>` | Windows | A verificar |
| Minecraft Java | `%APPDATA%\.minecraft` e launchers de terceiros | Launcher escolhido | Windows, Linux, macOS | Caminho conferido no Windows |
| Roblox | `%LOCALAPPDATA%\Roblox\Versions\*\RobloxPlayerBeta.exe` | Executável | Windows | Conferido |
| osu! | `%LOCALAPPDATA%\osu!` (stable) e `%LOCALAPPDATA%\osulazer` (lazer) | Executável | Windows; lazer também em Linux e macOS | Conferido no Windows |
| Jogos avulsos | Pastas indicadas pelo usuário, atalhos do Menu Iniciar (`.lnk`), entradas de desinstalação do registro e marcadores de arquivo | Executável escolhido | Todos | Pastas indicadas: **implementadas e conferidas** em pastas reais do Windows (veja abaixo). Os atalhos do Menu Iniciar e a desinstalação do registro ainda não; os marcadores de arquivo entram com a varredura (Fase 4) |
| Emuladores e ROMs | Pasta de ROMs mais o emulador associado | Linha de comando do emulador | Todos | A verificar |

## Jogos avulsos: como uma pasta vira jogo

O usuário indica uma pasta; cada subpasta que tem um programa de jogo vira um jogo, e uma pasta que só guarda outros jogos (`Jogos/Piratas/Ação/Jogo X`) é um **contêiner**: a procura segue dentro dela, até 3 níveis. A abertura é sempre pelo executável (decisão 3, plano B), com a pasta do jogo como pasta de trabalho.

O executável principal é escolhido por pontuação: nome igual ao da pasta, pasta `<nome>_Data` ao lado (Unity) e `-Shipping.exe` (Unreal) pesam a favor; instaladores, redistribuíveis, relatores de falha, servidores e ferramentas pesam contra ou são descartados. O desempate é determinístico (caminho mais curto, depois ordem alfabética).

Medido em pastas reais (Windows, 6 discos), cada item abaixo foi um defeito que os testes sintéticos não pegaram e hoje tem teste:

- **Instalador solto na raiz de um contêiner.** `TLauncher-Installer-1.9.5.1.exe` fez a pasta `Jogos piratas` virar *um* jogo, porque a lista só olhava o **começo** do nome. Agora procura `installer`, `setup`, `uninstall`, `redist` e relatores de falha em qualquer ponto do nome.
- **Jogo Unreal sem programa na raiz.** O Fortnite da Epic guarda o programa em `FortniteGame/Binaries/Win64`, e a raiz só tem pastas. Sem regra própria, a raiz virava contêiner e o projeto e a pasta `Engine` viravam dois jogos falsos. Uma subpasta com `Binaries` agora marca a pasta como jogo.
- **Nomes de pasta que não dizem o jogo.** A Riot instala o VALORANT em `VALORANT/live`. Nomes como `live`, `game`, `bin`, `x64` e `Jogo instalado` usam o nome da pasta de cima.
- **Resultado:** os 8 jogos de uma série na pasta de um disco saem separados, cada um com o executável certo, em cerca de 2 s para todas as pastas de jogos do computador testado.

**Limites conhecidos.** Launchers e ferramentas que ficam numa pasta de jogos (o Riot Client, emuladores) aparecem como jogos; ainda não há como ocultá-los. Quando a mesma pasta é achada por uma loja e por uma fonte genérica, vale a da loja (`detectar_todas`).

## Marcadores de arquivo

Jogos instalados à mão não aparecem em nenhum launcher. A varredura profunda os acha por arquivos típicos:

- `UnityPlayer.dll` e `GameAssembly.dll` (Unity);
- `*-Shipping.exe` (Unreal Engine);
- `steam_api.dll` e `steam_api64.dll` (jogos com Steamworks);
- `goggame-*.info` (GOG).

Varrer vários discos com milhões de arquivos leva **minutos**. Por isso a varredura roda em segundo plano, com progresso visível, e a primeira execução é obrigatória.

## Armadilhas já medidas

- **Disco ausente ou com defeito.** As bibliotecas da Steam e o registro podem apontar para unidades que não estão montadas. O jogo aparece como *indisponível*; ele **nunca** é removido da biblioteca sozinho.
- **Restos de instalação.** Pastas em `steamapps/common` sem `appmanifest` correspondente existem e não são jogos instalados.
- **Disco ausente é lento.** Cada acesso a uma unidade ausente (leitor de cartão vazio, disco USB solto) leva vários segundos para falhar; foram medidos cerca de 4,7 s por consulta. A fonte sonda cada biblioteca uma única vez e lê todas ao mesmo tempo: com 8 bibliotecas, a detecção caiu de 28,9 s para 2,2 s.
- **Caminhos.** No VDF a barra invertida vem escapada (`C:\\Steam`), e o registro do Windows guarda `c:/steam`. Compare pastas pelo caminho real, senão a mesma biblioteca é lida duas vezes.
- **Codificação.** Os manifestos da Epic são UTF-8; lê-los em outra codificação corrompe os acentos dos nomes.
- **Estado parcial.** O `StateFlags` da Steam pode indicar instalação completa com atualização pendente; o tamanho informado pode mudar depois da atualização.
- **Registro do Windows.** Só existe no Windows; em Linux e macOS cada fonte precisa do seu equivalente.
