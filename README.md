# Procedural macro registry

A bundle describes facts an editor can know about a procedural macro. Rust Glancer ships the indexed rules with the server. Opening a project never runs a bundle as code or builds its upstream macro. A rule is selected by the defining Cargo package, source, export and version. Imports and facade crate names can change without affecting selection.

## Use the central registry

A Rust Glancer build with proc-macro support includes a snapshot from this repository. Open a Cargo project to use it offline. To try the latest published rules, run this from the project:

```sh
rust-glancer registry update
```

The command verifies the published SHA-256 and installs the snapshot at `.rust-glancer/central.rgpack` in the Cargo workspace root. The editor picks it up automatically. Pass `--revision <full-git-commit>` to select a particular registry revision. A failed update leaves the previous snapshot available.

## Use a workspace override

Create `.rust-glancer/proc-macros.toml` at the Cargo workspace root. Paths are relative to that root. If several sources provide an export, the server checks local bundles, then each additional registry in order, then the bundled registry.

```toml
bundles = ["editor-models/my-fix"]
registries = [".rust-glancer/company.rgpack"]

[[disable]]
package = "derive_more-impl"
source = "crates-io"
version = "=2.2.0"
kind = "derive"
export = "Constructor"
```

A directory containing an index also works as a registry. Set `central = "path/to/snapshot.rgpack"` to use a different file as the central tier. A central pin or revision-specific disable then follows releases of that snapshot. A bundle can target `crates-io`, an exact Cargo source ID, or `path:relative/to/workspace`. Version requirements use Cargo syntax. Use `>=1.2.0` when later stable releases should inherit a model. An export can narrow the bundle range and require features or target cfg values. Multiple versions of the same package get separate selections.

To disable only one faulty release, add `bundle = { registry = "central", id = "derive_more-impl", release = "0.1.0" }` to the disable. A newer matching release becomes available automatically. A `[[pin]]` uses the same fields and requires a `bundle` with an additional `sha256` string. Registry names are `workspace`, `central`, or the configured additional registry path. If verification fails, the export stays unmodeled. Other exports keep their own rules. Use the checker to obtain a bundle digest.

```sh
check-registry --digest derive_more-impl
```

## Publish a snapshot

Edit the bundle sources and `index.toml` in this repository. The index lists active bundle directories by package. A `[[withdraw]]` entry can suppress a known-bad version range for one export. Workspace overrides still take precedence.

Build the checker in a Rust Glancer checkout with `cargo build -p rg_proc_macro_model --bin check-registry` and put the resulting binary on your PATH. From the registry root run:

```sh
check-registry .
check-registry --pack . registry.rgpack > registry.sha256
```

Commit the source changes, `registry.rgpack`, and `registry.sha256` together. The published files on `main` serve explicit updates. Each commit also has an immutable download URL. Rust Glancer pins one such commit for its built-in copy.

## Write and test a model

[The language guide](LANGUAGE.md) explains matching, item replacement, structured selection and input roles. Each bundle contains its manifest, rule files and observable examples in `fixtures.toml`. The `upstream` directory contains separately built Cargo callers with pinned dependencies.

```sh
check-registry . thiserror-impl
python3 verify.py --bundles thiserror-impl
```

A fixture sets its default package `version`, `source` and `features` at the top of the file. A case may override these values and supply a target such as `target = { target_os = "none", target_arch = "arm" }`. Explicit targets are independent of the machine running the test. A function-like case defaults to an expression. Set `position` to `"items"`, `"statements"`, `"type"` or `"pattern"` to test another Rust position. Each export needs a case whose package, version, features and target select it.

Use `python3 verify.py --all` to exercise all recorded Cargo callers and `python3 verify.py --latest --bundles thiserror-impl` to try newer dependencies in a temporary copy. To open the real callers through LSP, run `python3 lsp_smoke.py --engine /path/to/rust-glancer /path/to/rust-glancer/target/debug/rust-glancer`.

| Bundle | Promises exercised by the examples |
| --- | --- |
| derive_more-impl | Named, tuple and unit constructors, selected enum conversions, Debug and Display signatures on nongeneric types |
| thiserror-impl | Single-source conversions, including Option and the difference between from and source |
| ajika_macros | Keyed input handles, getters, setters, and interned ID methods |
| tracing-attributes | Written functions and methods, skip lists, explicit field expressions, and option help |
| serde_derive | Module references in field-level with options |
| clap_derive | Rust expressions in value_parser |
| futures-macro | Join tuple types and fallible join input expressions |
| sqlx-macros | Row types and bind expressions from SQLx query wrappers |
