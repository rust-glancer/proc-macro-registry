# Write and test an expander

An expander describes the editor-visible result of one procedural macro export. Find the Cargo
package that defines the macro, even if callers import it through another crate or rename it.
Use the [expander language guide](language.md) for the rules themselves.

## Add a bundle

Each directory under [expanders/](../expanders/) contains a `bundle.toml`, one or more `.rge` rule
files, and a `test_cases.toml`. List the directory under the defining package in [index.toml](../index.toml).

`[applies]` in the manifest identifies the package, its source, and the Cargo versions the bundle
covers. The source can be `crates-io`, an exact Cargo source ID, or `path:` followed by a path from
the workspace root. Each `[[macros]]` entry names the kind, export, and rule file for one macro.
An export can narrow the version range and require Cargo features or target cfg values.
The [thiserror bundle manifest](../expanders/thiserror-impl/bundle.toml) shows these tables.

When later stable versions can use the same rule, a lower bound such as `>=1.2.0` covers them.
If different versions need different rules for the same export, give their bundles disjoint
applicability ranges. Each registry can supply one applicable rule for a given export, and
Rust Glancer selects rules separately for each resolved package version. To drop support for
a version, narrow the applicable range or remove the export.

The rule language defaults to `1.0`. To set it explicitly, put `expander-language = "1.0"` at
the top level in `bundle.toml`, before any table header. The optional `id` and `release` fields
are labels. Rust Glancer selects rules by the package and export requirements.

## Write test cases

`test_cases.toml` records what the expander should generate and which reads and hover notes it
should report. Each export needs a case whose package, version, features, and target select it.
The top-level `version`, `source`, and `features` are defaults that individual cases can override.
A case can supply a target such as `target = { target_os = "none", target_arch = "arm" }`.
Explicit targets are independent of the machine running the test.

A function-like case defaults to an expression. Set `position` to `"items"`, `"statements"`,
`"type"`, or `"pattern"` to test another Rust position.

For behavior of the real macro, use a Cargo caller with locked dependencies under
[upstream/](../upstream/), with the same relative path as the bundle under `expanders/`. If a
bundle provides only editor-specific behavior, give its `test_cases.toml` an `editor_only_reason`.

## Run the tests

From the registry root, check the expander rules and compile the upstream caller for the bundle.

```sh
rust-glancer registry check . expanders/thiserror-impl
python3 tools/verify.py --bundles thiserror-impl
```

A targeted `registry check` runs the selected bundles' test cases and checks other bundles for
those packages for overlapping rules. `rust-glancer registry check` with no arguments checks
the whole registry and runs every expander test.

`python3 tools/verify.py --all` checks all the recorded Cargo callers.
`python3 tools/verify.py --latest --bundles thiserror-impl` tries newer dependencies in a temporary
copy. To query real callers through LSP with the rules from this checkout, run the smoke check
with a Rust Glancer checkout and its built binary.

```sh
python3 tools/lsp_smoke.py --engine /path/to/rust-glancer /path/to/rust-glancer/target/debug/rust-glancer
```

## Existing bundles

| Bundle | Behavior covered by the test cases |
| --- | --- |
| derive_more-impl | Named, tuple and unit constructors, selected enum conversions, Debug and Display signatures on nongeneric types |
| thiserror-impl | Single-source conversions, including `Option` and the difference between `from` and `source` |
| ajika_macros | Keyed input handles, getters, setters, and interned ID methods |
| tracing-attributes | Written functions and methods, skip lists, explicit field expressions, and option help |
| serde_derive | Module references in field-level `with` options |
| clap_derive | Rust expressions in `value_parser` |
| futures-macro | Join tuple types and fallible join input expressions |
| sqlx-macros | Row types and bind expressions from SQLx query wrappers |
