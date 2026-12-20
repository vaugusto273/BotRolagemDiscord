# BotRolagemDiscord

Boilerplate modular para um bot do Discord em Rust com Tokio, Serenity e Poise.

## Estrutura

```text
.
├── Cargo.toml
├── .env.example
└── src/
    ├── main.rs
    ├── config.rs
    ├── data.rs
    ├── error.rs
    ├── events.rs
    └── commands/
        ├── mod.rs
        ├── ping.rs
        └── info.rs
```

`Data` é compartilhado pelo Poise entre os comandos e mantém a configuração em um
`Arc`, pronto para receber estado compartilhado adicional, como um pool de banco de
dados. Os módulos `/ping` e `/info` estão registrados para slash e prefixo (por padrão,
`!ping` e `!info`), mas seus handlers estão intencionalmente vazios para você adicionar
a lógica específica do seu bot.

## Configuração e execução

1. Instale o Rust (Edition 2021 ou superior) e crie uma aplicação de bot no
   [Discord Developer Portal](https://discord.com/developers/applications).
2. Copie `.env.example` para `.env` e preencha `DISCORD_TOKEN` com o token do bot.
   Nunca compartilhe ou versione o arquivo `.env`.
3. Convide o bot para o servidor com os escopos `bot` e `applications.commands`.
   Para comandos de prefixo, habilite também o intent privilegiado **Message Content
   Intent** no Developer Portal.
4. Execute `cargo run`.

`COMMAND_PREFIX` configura o prefixo das mensagens. `RUST_LOG` controla o nível dos
logs (por exemplo, `debug`).

## Registro de comandos

Configure `DISCORD_GUILD_ID` no `.env` para registrar os slash commands somente no
servidor de desenvolvimento; as alterações ficam disponíveis rapidamente. Deixe essa
variável vazia ou remova-a para registrar os comandos globalmente, adequado para
produção (a propagação global pode levar algum tempo). O registro acontece ao iniciar
o bot.

## Testes

```sh
cargo test
```
