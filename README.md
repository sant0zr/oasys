# Oasys

<p align="center">
  <strong>Um editor de código moderno e independente para o terminal.</strong>
</p>

<p align="center">
  Desenvolvido com Rust. Projetado para desenvolvedores.
</p>

---

## Visão Geral

**Oasys** é um editor de código moderno, independente e baseado em terminal (TUI), desenvolvido inteiramente em Rust.

Projetado para proporcionar uma experiência de programação focada, eficiente e personalizável diretamente no terminal, o Oasys busca combinar a simplicidade dos editores tradicionais de terminal com os recursos e a usabilidade dos editores de código modernos.

Sua arquitetura é modular, com um mecanismo de edição independente, projetado para oferecer suporte a recursos futuros, como realce de sintaxe, integração com servidores de linguagem, preenchimento inteligente de código e extensibilidade.

## Visão do Projeto

O objetivo do Oasys é criar um ambiente de desenvolvimento nativo do terminal que seja:

- **Rápido:** otimizado para oferecer alta capacidade de resposta e manipulação eficiente de texto.
- **Moderno:** uma interface de terminal limpa e intuitiva.
- **Independente:** um editor autônomo, sem depender de outro ambiente de desenvolvimento.
- **Extensível:** arquitetura modular preparada para futuras integrações.
- **Personalizavél:** totalmente personalizavel.
- **Confiável:** comportamento previsível durante a edição e gerenciamento robusto de arquivos.

## Tecnologias Utilizadas

| Tecnologia | Finalidade |
|---|---|
| Rust | Linguagem principal de desenvolvimento |
| Ratatui | Interface de usuário no terminal |
| Crossterm | Interação com o terminal e captura de eventos de entrada |
| Ropey | Buffer de texto eficiente |
| Tree-sitter | Análise de código e realce de sintaxe |
| Tokio | Ambiente de execução assíncrono |
| Serde | Serialização de configurações |

## Arquitetura

O Oasys utiliza uma arquitetura modular que separa o mecanismo de edição da interface do usuário e das integrações externas.

```text
oasys/
├── Cargo.toml
├── Cargo.lock
│
├── crates/
│   └── oasys-core/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── buffer.rs
│           └── cursor.rs
│
└── src/
    └── main.rs
```

### Componentes Principais

**oasys-core**

A fundação do editor. Responsável pela manipulação de texto, gerenciamento do cursor, seleção, histórico de edição e operações com buffers.

**oasys-ui**

Responsável pela renderização no terminal, organização dos layouts, componentes, interação com o usuário e apresentação visual.

**oasys-syntax**

Responsável pela análise de código, suporte a linguagens e realce de sintaxe.

**oasys-lsp**

Fornece a comunicação com implementações do Language Server Protocol (LSP).

**oasys-terminal**

Gerencia funcionalidades específicas do terminal e a execução de comandos externos.

## Primeiros Passos

### Requisitos

- Rust Toolchain (versão estável)
- Cargo
- Git
- Kitty Terminal

### Instalação

Clone o repositório:

```bash
git clone <repository-url>
cd oasys
```

Compile o projeto:

```bash
cargo build
```

Execute o projeto:

```bash
cargo run
```

### Desenvolvimento

Verifique o workspace:

```bash
cargo check
```

Execute os testes:

```bash
cargo test
```

Formate o código-fonte:

```bash
cargo fmt
```

Execute o Clippy:

```bash
cargo clippy --all-targets --all-features
```

## Princípios do Projeto

O desenvolvimento do Oasys é guiado por alguns princípios fundamentais:

1. **Independência do núcleo:** o mecanismo de edição não deve depender da interface TUI.
2. **Modularidade:** cada subsistema deve possuir uma responsabilidade claramente definida.
3. **Desempenho:** estruturas de dados e algoritmos devem ser escolhidos considerando a eficiência durante a edição.
4. **Consistência:** as operações de edição devem apresentar comportamentos previsíveis.
5. **Manutenibilidade:** a base de código deve permanecer organizada, compreensível e fácil de expandir.

## Licença

MIT License

---

<p align="center">
  <strong>Oasys</strong>
  <br /> Um ambiente de desenvolvimento focado em desenvolvedores.
</p>
