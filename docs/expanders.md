# Write and test an expander

An expander describes the editor-visible result of one procedural macro export. Find the Cargo
package that defines the macro, even if callers import it through another crate or rename it.
Use the [expander language guide](language.md) for the rules themselves.

## Add a bundle

Put each bundle under `expanders/<prefix>/<package>/<version>/`. The prefix is the first two
characters of the Cargo package name in lowercase. Use one character for a one-character package
name. Keep the exact package name in the next directory. The version directory is the first
upstream release covered by the bundle. For example, SQLx 0.9 starts at
[`expanders/sq/sqlx-macros/0.9.0/`](../expanders/sq/sqlx-macros/0.9.0/).

A bundle contains `bundle.toml`, the `.rge` rules for that range, and `test_cases.toml`. List all
of the package's bundle paths in [index.toml](../index.toml), oldest first. Keep each bundle
self-contained so all the rules for a release can be read and tested in one place.

### Add support for a new release

The version range in `[applies]` tells Rust Glancer which releases use a bundle. Use a lower
bound such as `>=0.9.0` for the newest bundle. Leaving the upper bound open gives newer stable
releases an expander until they are reviewed.

When a release needs different rules, create a bundle starting at that release and close the
previous bundle at the same version. For SQLx, the older bundle uses `>=0.8.6, <0.9.0` and
the newest uses `>=0.9.0`. If a release uses the existing rules, add a test case for it when
needed and keep it in the same bundle.

The `[applies]` table also identifies the package and its source. The source can be `crates-io`,
an exact Cargo source ID, or `path:` followed by a path from the workspace root. Each
`[[macros]]` entry names the kind, export, and rule file for one macro. An export can narrow
the bundle's version range and require Cargo features or target cfg values.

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

From the registry root, use Python 3.11 or later to check the bundle and its caller.

```sh
python3 tools/check.py expanders/th/thiserror-impl/1.0.69
python3 tools/verify.py --bundles th/thiserror-impl/1.0.69
```

`tools/check.py` validates the directory layout and version sequence for the whole registry.
With bundle paths, it runs only the selected bundles' expander tests. Omit the paths to run
every case. See the [write-expander skill](../.agents/skills/write-expander/SKILL.md) for how to
review and isolate the native caller before running it.

`python3 tools/verify.py --all` checks all the recorded Cargo callers.
`python3 tools/verify.py --latest --bundles th/thiserror-impl/1.0.69` tries newer dependencies in a temporary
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
