# Adding a contract

A contract is built as a transport is, against a different base. **`csv` is
the reference implementation**: read `module/core/capability/contract/csv/`
before starting; your module is that module with the format changed.

## The base you implement

`Contract` (`module/core/capability/contract/.src/lib.rs`):

```rust
pub trait Contract: Send + Sync {
    fn descriptor(&self) -> &ContractDescriptor;                       // id, version, representation
    fn identify(&self, stream: &Stream) -> Result<bool, ContractError>;   // is this my format?
    fn validate(&self, stream: &Stream) -> Result<ValidationResult, ContractError>;
}
```

`identify` answers "does this Stream look like mine" (cheaply); `validate`
answers "and is it well-formed", returning `ValidationIssue`s rather than a
bare false so an operator sees *what* failed. An issue is an error, which
refuses, unless the contract marks it as less (`ValidationIssue::marked`), as
`schematron` does where a rule's author said so. Both read text through
`contract::text`, over `XmipStream::text`, decoded once for the two of them, and
bytes through `stream.load()?`: content that could not be read is an `Err`,
never empty content and never an issue, and only content read that is not
UTF-8 is the technology's to report. An issue's code is a `&'static str`
where the technology names it, and its place is a `contract::place::Place`
walked down the content and spelled only when an issue is raised. Whatever
the reference names (a schema, a message type) is read and compiled in
`load`, once; `validate` only walks the Stream.

`ContractFactory` makes the contract a Location names, and declares what a
Location gives it (`fn settings`, ADR-0064, amendment 2026-09-26): the same
`xcore::settings::Settings` a transport declares, its `reference` where it
takes one (a schema, a message type, a copybook) and anything else it
reads, each with its kind, default or requirement and meaning, and
`technology: env!("CARGO_PKG_NAME")`. `open` reads a Location's
`contract_settings` through it and hands the result to `configured`, which
is `load(reference)` unless the technology reads more; `load` keeps the one
string the C ABI (application binary interface) carries (`export.rs`). The
declaration is the contract's form in VS Code and the desktop editor and
what `configure` holds a Location to at start, so a setting is never parsed
by hand and a default never written twice.

## The declaration

What a Location naming the contract is configured with is two `const`s in
the technology's `declaration` module, `src/declaration.rs`, which its
`ContractFactory` reads (ADR-0064, amendments 2026-10-22 and 2026-11-26):
`SETTINGS`, its `xcore::settings::Settings`, and `NAME`, the word a
Validate step's `format` names the contract by.

Built with its `declaration` feature alone (`--no-default-features
--features declaration`), the crate is those two and nothing more: its
code, the capability, the Stream and every parser are behind the default
feature. So the library the surfaces load can carry a contract's
declaration without its code, for the language server and the desktop to
suggest and check a Location's contract settings though no node in their
process loaded the technology. The gathering crate,
[xmip-core-declaration](../../../operation/declaration/README.md), lists
every transport and no contract yet (open problem 217).
`test/Declaration.Test.ps1` in the estate holds that a declaration builds
nothing beyond the contract capability's own build.

## Create, mount, land

As a transport
([Adding a transport](../../transport/doc/adding-a-transport.md)), with
`contract` for `transport`:

- the repository `xmip-core-contract-<name>`, mounted at `<name>` directly
  inside the contract capability's repository;
- `Cargo.toml` depends on `contract` and `stream` (for the `XmipStream` type)
  through the root's `[workspace.dependencies]`, each `optional = true` and
  enabled by the default feature beside `declaration`, and on `xcore`
  always, for the declaration;
- `[xmip.core.contract.<name>]` declared in `architecture.toml`.

How the repository is created, mounted and landed is the estate's:
`doc/architecture/repository-model.md` sections 7, 8 and 10.

## Proving it

A contract is proven in its own tests and in the System Tests, which pair
each contract their `Contract` lists (`test/core/system-test/src/verdict.rs`,
its content in `contracts.rs` beside it) with every transport in RoundTrip;
add the new one there. The toml, toon and yaml contracts are not there yet
(open problem 316). Where a node calls a contract: see
[xmip-core-contract](../README.md#where-a-contract-is-called-today).
