# Procedural macro registry

A **proc-macro export** is a macro provided by a Rust crate, such as the `Constructor` derive from `derive_more-impl`. A **declarative proc-macro expander** describes what the editor can learn from a call to one export. For `Constructor`, that includes the signature of the generated `new` method.

An **expander bundle** releases the rules for one or more exports of the same package together. Rust Glancer selects an expander for each export using its defining Cargo package, source and version. A caller can import the macro through a facade or rename it.

## Use the central registry

Rust Glancer includes a verified snapshot from this repository. Opening a Cargo workspace uses it offline. A new Rust Glancer build can ship newer rules. To try a fix with the same binary, point the workspace at a checkout of this repository or a local snapshot.

## Use a workspace override

Create `.rust-glancer/proc-macros.toml` at the Cargo workspace root. Paths are relative to that root. If several sources provide an expander for the same export, the server checks local bundles, then each additional registry in order, then the bundled registry.

```toml
bundles = ["editor-expanders/my-fix"]
registries = ["../proc-macro-registry", ".rust-glancer/company.rgpack"]

[[disable]]
package = "derive_more-impl"
source = "crates-io"
version = "=2.2.0"
kind = "derive"
export = "Constructor"
```

Each registry path names a directory with an index or a local `.rgpack` file. You supply and update those files. Reopen the workspace to pick up changes to a sibling checkout.

If you previously used `central = "..."`, move the path into `registries`. To keep using an earlier download, list `".rust-glancer/central.rgpack"` there. Change any pin or release-specific disable intended for that file to use its configured path as the registry name.

A bundle can target `crates-io`, an exact Cargo source ID, or `path:relative/to/workspace`. Version requirements use Cargo syntax. Use `>=1.2.0` when later stable releases should use the same expander. An export can narrow the bundle range and require features or target cfg values. Multiple versions of the same package get separate selections.

To disable only one faulty release, add `bundle = { registry = "central", id = "derive_more-impl", release = "0.1.0" }` to the disable. A newer matching release becomes available automatically. A `[[pin]]` uses the same fields and requires a `bundle` with an additional `sha256` string. Use `workspace` for individual workspace bundles, `central` for the embedded snapshot, or the configured path for a local registry. For a local directory named `central` or `workspace`, use `./central` or `./workspace` in the selector. If verification fails, that export has no selected expander. Other exports keep their own rules. Use the checker to obtain a bundle digest.

```sh
check-registry --digest expanders/derive_more-impl
```

## Publish a snapshot

Edit the bundle under `expanders/` and list its directory in the root `index.toml` under the defining Cargo package. A `[[withdraw]]` entry can suppress a known-bad version range for one export. Workspace overrides still take precedence.

Build the checker in a Rust Glancer checkout with `cargo build -p rg_proc_macro_expander --bin check-registry` and put the resulting binary on your PATH. From the registry root run:

```sh
check-registry .
check-registry --pack . registry.rgpack > registry.sha256
```

Commit the source changes, `registry.rgpack`, and `registry.sha256` together. When updating the snapshot shipped by Rust Glancer, copy `registry.rgpack` into the expander crate’s `central/` directory and record the same commit and checksum in `central/registry.lock`. The server build verifies the checksum before embedding the rules.

## Write and test an expander

[The language guide](docs/language.md) explains matching, item replacement, structured selection and input roles. Each directory under [expanders/](expanders/) contains a `bundle.toml`, one or more `.rge` rule files and examples in `fixtures.toml`. The matching directory under [upstream/](upstream/) holds a Cargo caller with locked dependencies. The scripts in [tools/](tools/) run those callers and the editor checks.

You can declare the rule language near the top of `bundle.toml`, before any table header.

```toml
expander-language = "1.0"
```

Existing bundles use 1.0 by default. The major number chooses the meaning of the rules. The minor number is the lowest language level they need within that major. This is separate from the upstream crate version, the bundle release, and the Rust edition. A workspace skips a release whose language it cannot read and can select an older compatible release. An exact pin to an unreadable release leaves that export without an expander. The publishing checker must understand every release in a snapshot before it can validate or pack it.

```sh
check-registry . expanders/thiserror-impl
python3 tools/verify.py --bundles thiserror-impl
```

A fixture sets its default package `version`, `source` and `features` at the top of the file. A case may override these values and supply a target such as `target = { target_os = "none", target_arch = "arm" }`. Explicit targets are independent of the machine running the test. A function-like case defaults to an expression. Set `position` to `"items"`, `"statements"`, `"type"` or `"pattern"` to test another Rust position. Each export needs a case whose package, version, features and target select it.

Use `python3 tools/verify.py --all` to exercise all recorded Cargo callers and `python3 tools/verify.py --latest --bundles thiserror-impl` to try newer dependencies in a temporary copy. To open the real callers through LSP, run `python3 tools/lsp_smoke.py --engine /path/to/rust-glancer /path/to/rust-glancer/target/debug/rust-glancer`.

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

## License

The registry is available under either the [MIT License](LICENSE-MIT) or the [Apache License, Version 2.0](LICENSE-APACHE), at your option.
