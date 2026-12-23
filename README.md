# Fjell lib for Rust

**Source preview · Rust 1.89+ · Apache-2.0**

An in-memory Fjell collection and a domain policy around conditional writes.

A Library wraps a Store. Supply a side-effect-free policy receiving the expected
and proposed full Items. Create has no expected value and removal has no proposed value.
Policy runs before writing. The backing store enforces the snapshot match atomically.
The wrapper only guards writes. Scope reads separately in the application.
MemoryStore implements collection paging in lexical key-token order.

## Try this checkout

```sh
cargo test --locked --all-features
```

Use `Library::new(store, policy)` with the `Reader` and `Store` traits in scope.
[The contract tests](tests/contract.rs) restrict changes to a posted amount and verify
that stale replacements still fail.

## Component boundary

- Cargo crate `fjell-lib` exposes `fjell_lib`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related Fjell dependencies in this language — [types](https://github.com/fjellgrunn/rust-types) · [core](https://github.com/fjellgrunn/rust-core) · [validation](https://github.com/fjellgrunn/rust-validation)
- The [component guide](https://getfjell.com/lib.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-lib)
