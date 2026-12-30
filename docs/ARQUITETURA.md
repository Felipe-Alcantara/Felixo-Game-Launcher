# Arquitetura-alvo

> **O que é:** a organização em camadas proposta para o aplicativo.
> **Status:** em implementação. Já existem `crates/fontes`, `crates/biblioteca`, `crates/ipc`, `src-tauri` e `ui/`; `varredura` e `acoes` ainda não. O contrato mudou na Fase 2, quando surgiram as fontes sem launcher (veja abaixo); qualquer mudança vira uma entrada nova no `IA.md`.
> **Quando usar:** antes de criar um módulo, uma fonte nova ou qualquer ação que altere arquivos. As decisões de base estão em [DECISOES.md](DECISOES.md) e as fontes em [FONTES-DE-JOGOS.md](FONTES-DE-JOGOS.md).

## Camadas

| Camada | Responsabilidade | Não faz |
| --- | --- | --- |
| `crates/fontes` | Um módulo por loja ou launcher, cada um implementando o contrato `Fonte` | Não conhece interface, banco nem ações destrutivas |
| `crates/biblioteca` | Persistência em SQLite: jogos, tamanhos, tags, histórico; e a regra de só abrir jogo disponível | Não lê arquivos de lojas |
| `crates/varredura` | Varredura em segundo plano e observador de pastas | Não grava direto: entrega resultados à biblioteca |
| `crates/acoes` | Mover e apagar arquivos, isolado e com as travas abaixo | Não decide o que apagar: recebe um pedido já confirmado |
| `crates/ipc` | Contrato com a interface: os erros e o resultado de atualizar que atravessam a ponte do Tauri | Não conhece o Tauri, para ser testável em qualquer sistema |
| `src-tauri` | Borda: comandos entre a interface e o núcleo | **Sem regra de negócio** e sem testes de unidade (o executável de teste de um crate Tauri não abre no Windows; medido com o toolchain GNU) |
| `ui/` | Interface web em TypeScript, com pt-BR e en | Não acessa o disco |

Só `fontes` lê arquivos de lojas. Só `acoes` altera arquivos. Só a borda fala com a interface.

A interface é tratada como fronteira de confiança. Todo texto que um comando recebe tem limite (`felixo_ipc::limitar`: 256 bytes na busca, 4096 num caminho) e o que passa é recusado. Erro de banco ou de disco chega à tela só como o código `biblioteca`; o detalhe vai para a saída de erro até existir um registro em arquivo. A janela só tem a permissão `dialog:allow-open`, sem `core:default`; usar uma API nova do Tauri na tela exige acrescentar a permissão dela em `src-tauri/capabilities/default.json`.

## Contrato de uma fonte

```rust
pub trait Fonte {
    fn id(&self) -> &'static str;
    fn nome(&self) -> &'static str;
    fn detectar(&self) -> Deteccao;
    fn abrir(&self, id_externo: &str) -> Result<(), ErroFonte>;
}
```

Uma fonte nova — inclusive de quem contribui — implementa só isto (passo a passo em [CRIANDO-UMA-FONTE.md](CRIANDO-UMA-FONTE.md)). `detectar` nunca falha: devolve `Deteccao { jogos, avisos }`. Loja não instalada dá lista vazia, e problemas parciais (disco ausente, manifesto corrompido) vão em `avisos`, sem derrubar os demais jogos. Cada aviso é um código com os dados da ocorrência (`felixo_fontes::Aviso`), e a frase é escrita pela interface no idioma da tela. A lista de plataformas por fonte entra quando houver a segunda fonte.

Três pontos do contrato nasceram na Fase 2, com métodos que têm implementação padrão para não quebrar quem já escreveu uma fonte:

- **`JogoDetectado.executavel`** é o plano B da abertura híbrida (decisão 3). A biblioteca chama `abrir` da fonte; se ela responde `ErroFonte::SemLauncher` (a fonte não tem launcher, como os jogos avulsos e a GOG) ou falha ao abrir, e o jogo tem executável, abre por ele, desde que o arquivo fique dentro da pasta do jogo depois de resolvidos no disco os links, o `..`, as maiúsculas e as barras (`exigir_dentro_da_pasta`). Um `IdInvalido` nunca cai no plano B: é defeito dos dados, não do launcher. Cada falha ao abrir chega à tela como um código (`executavel_ausente`, `executavel_fora_da_pasta`, `sem_permissao`, `bloqueado_pelo_sistema`, `sem_launcher`, `abrir`), traduzido pela interface.
- **`generica()`** (padrão `false`) marca as fontes que adivinham pelas pastas em vez de ler o que uma loja registrou. Quando uma fonte de loja e uma genérica acham a mesma pasta, `detectar_todas` mantém só a da loja.
- **`pastas_observadas()`** (padrão: nenhuma) diz ao observador de pastas da Fase 4 o que vigiar.

`detectar_todas` roda todas as fontes ao mesmo tempo (cada uma lê discos diferentes) e faz essa consolidação; o shell só chama e grava. A configuração do usuário (`Configuracao`, por ora as pastas de jogos avulsos) é guardada pela biblioteca (SQLite, esquema v4) e entregue às fontes por `fontes_do_sistema`. Uma pasta achada por engano pode ser ignorada (`pastas_ignoradas`): quem a descarta é a biblioteca, em `sincronizar`, e só nos jogos avulsos; a ação se desfaz na tela.

O registro em arquivo (`felixo_ipc::registro`) mora fora do shell para poder ser testado; o shell só o liga e o chama.

## Travas das ações no disco

Mover e apagar são a parte de maior risco do projeto.

**Decididas** (veja [DECISOES.md](DECISOES.md), itens 1 e 5):

1. Confirmação dupla na interface, mostrando o caminho completo e o tamanho.
2. Lixeira por padrão. Onde ela não existe ou não comporta o tamanho, o aplicativo avisa e pede uma confirmação extra antes de apagar de forma permanente.

**Adotadas** (propostas do projeto, aprovadas em 05/11/2026; veja [DECISOES.md](DECISOES.md)):

3. Só agir dentro da pasta de instalação conhecida do jogo, resolvendo links simbólicos; nunca na raiz de um disco nem em pasta do sistema.
4. Bloquear a ação em disco ausente ou com alerta de saúde.
5. Testar sempre em pastas temporárias, nunca em jogos reais.
