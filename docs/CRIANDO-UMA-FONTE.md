# Criando uma fonte

> **O que é:** o passo a passo para o launcher passar a reconhecer os jogos de uma loja ou launcher novo.
> **Quando usar:** ao escrever uma fonte. Como cada loja guarda os jogos está em [FONTES-DE-JOGOS.md](FONTES-DE-JOGOS.md); as camadas, em [ARQUITETURA.md](ARQUITETURA.md).

## O contrato

Uma fonte implementa a trait `Fonte`, de [`crates/fontes/src/lib.rs`](../crates/fontes/src/lib.rs):

| Método | O que faz |
| --- | --- |
| `id` | Identificador estável, gravado na biblioteca. Não mude depois de publicado |
| `nome` | Nome mostrado na tela |
| `detectar` | Devolve `Deteccao { jogos, avisos }`. Nunca falha. Cada aviso é um `Aviso` (código e dados), nunca uma frase |
| `abrir` | Abre pelo launcher original. Sem launcher, devolve `ErroFonte::SemLauncher` |
| `generica` | Opcional. `true` só para fonte que adivinha pelas pastas |
| `pastas_observadas` | Opcional. Pastas que um observador deve vigiar |

Cada jogo é um `JogoDetectado`:

- `fonte` e `id_externo`: quem achou e o identificador do jogo dentro da loja;
- `nome`;
- `pasta`, `executavel` e `tamanho_bytes`: `None` quando a loja não informa. `executavel` é o plano B da abertura;
- `disponivel`: `false` quando a pasta não existe agora (disco desconectado).

Na abertura, se `abrir` falhar e houver `executavel`, a biblioteca abre por ele. A exceção é `ErroFonte::IdInvalido`: indica dado defeituoso e não cai no plano B.

## Exemplo mínimo

[`crates/fontes/examples/fonte_exemplo.rs`](../crates/fontes/examples/fonte_exemplo.rs) é uma fonte de brinquedo completa: lê um `<id>.json` por jogo, valida o que recebe e devolve avisos. Para experimentar, crie uma pasta com um arquivo `1.json`:

```json
{ "nome": "Jogo de teste", "pasta": "/caminho/absoluto/do/jogo", "executavel": "jogo.exe" }
```

No Windows, use `/` ou `\\` no caminho. Depois rode:

```bash
cargo run -p felixo-fontes --example fonte_exemplo -- <pasta com o 1.json>
```

Para fontes reais, compare com [`gog.rs`](../crates/fontes/src/gog.rs) (registro do Windows, sem launcher) e [`epic.rs`](../crates/fontes/src/epic.rs) (manifestos JSON e abertura por protocolo).

## Passo a passo

1. **Descubra onde a loja guarda os jogos** numa instalação real e anote em [FONTES-DE-JOGOS.md](FONTES-DE-JOGOS.md) o que você viu e o que ainda é suposição.
2. **Crie o módulo** `crates/fontes/src/<loja>.rs`, partindo do exemplo. Deixe a origem dos dados (pasta ou leitor do registro) entrar pelo construtor e crie um `do_sistema()` com o local real.
3. **Registre a fonte** em `crates/fontes/src/lib.rs`: `pub mod <loja>;` e uma linha em `fontes_do_sistema()`. A interface usa o `nome()` e não precisa mudar.
4. **Teste com pastas temporárias** (`tempfile`) ou dados fabricados, nunca com jogos reais. Cubra: loja não instalada, arquivo corrompido, disco ausente, identificador ou caminho malicioso.
5. **Confira no seu computador** com `cargo run -p felixo-fontes --example detectar`.
6. **Atualize a documentação** (tabela de fontes, README e [IA.md](../IA.md)) no mesmo commit.

## Checklist antes de enviar

- [ ] Tudo o que vira URL, comando ou caminho é validado.
- [ ] Programa é iniciado sem passar por shell (`abrir_executavel` já faz isso).
- [ ] Loja não instalada devolve lista vazia, sem aviso.
- [ ] Problema parcial vira aviso e não derruba os outros jogos.
- [ ] Jogo em disco ausente continua na lista, com `disponivel: false`.
- [ ] Amostras de teste sem caminho pessoal, nome de usuário ou dado de conta.
- [ ] Só está marcado como "conferido" o que foi visto numa instalação real.
- [ ] Passam `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings` e `cargo test --workspace`.
