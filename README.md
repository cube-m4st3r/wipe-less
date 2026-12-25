# wipe-less

A Discord bot that explains Destiny 2 raid and dungeon encounters, written in Rust.

> **Work in progress.** This is my first Rust project. I'm building it while working through [the Rust Book](https://doc.rust-lang.org/book/), so the commit history also shows how I learn the language.

## Status

There is no working bot yet. I'm currently modelling the data, starting with the roles players take on in an encounter.

## Roadmap

- **v1:** `/encounter` command with autocomplete, data from TOML files, answer as an embed
- **v1.1:** same commands, with the data in a database
- **v2:** recommended weapons and builds per encounter
- **v3:** Bungie API data at reset, and events through the Raid-Helper API

## Planned stack

[poise](https://github.com/serenity-rs/poise), [serenity](https://github.com/serenity-rs/serenity), [tokio](https://tokio.rs) and [serde](https://serde.rs)

## Run it

With [Rust installed](https://www.rust-lang.org/tools/install):

```sh
cargo run
```

For now, this only prints example roles to the terminal.

---

Not affiliated with or endorsed by Bungie.
