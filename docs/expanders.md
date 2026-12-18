# Write and test an expander

An expander describes the editor-visible result of one procedural macro export. Find the Cargo
package that defines the macro, even if callers import it through another crate or rename it.
Start with the [expander language guide](language.md) or look up a particular operation
in the [language reference](language-reference.md).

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

If several exports use the same logic, point their `rules` entries to the
same file and [list the exports in the file](language-reference.md#sharing-a-rule-between-exports).
The [assignment operators](../expanders/de/derive_more-impl/2.0.0/binary_assign.rge)
share a rule that varies the trait and method names. The
[Spring routes](../expanders/sp/spring-macros/0.4.11/routes.rge) share one body
without any substitutions.

## Updating older rules

The manifest still uses `expander-language = "1.0"`. There is no switch for the older
syntax. Use the same Rust Glancer build for checking a local rule and trying it in the editor.

| If the rule meant to… | Write |
| --- | --- |
| Leave an attributed function and its body intact | `=> keep` in place of `=> { $f }` |
| Leave the item and add declarations | `=> keep { … }` with only the extra declarations in the template |
| Delete the item | `=> remove` in place of `=> {}` on an attribute |
| Inspect the whole argument list with `args.entries(…)` | Capture `$args:tokens` in place of `$($args:tt)*` |
| Process each captured element separately | Keep the repetition and use its operators at the corresponding levels in the template |

Check the intent before editing a replacement. A rule that adds an attribute to
`$f` and emits the result really does replace the function. Likewise, repeated
captures such as arguments paired with their types need to stay together.
See [captures and repetitions](language-reference.md#captures-and-repetitions).

## Write test cases

`test_cases.toml` records what the expander should generate and which reads and hover notes it
should report. Each export needs a case whose package, version, features, and target select it.
The top-level `version`, `source`, and `features` are defaults that individual cases can override.
A case can supply a target such as `target = { target_os = "none", target_arch = "arm" }`.
Explicit targets are independent of the machine running the test.

In a function-like case, `input` is the contents of the call's delimiters. In a derive
or attribute case it is the annotated item. Supply the active attribute's arguments
separately in `args`. Here is a case from the
[tracing bundle](../expanders/tr/tracing-attributes/0.1.31/test_cases.toml).

```toml
version = "0.1.31"

[[case]]
export = "instrument"
name = "skip names parameters"
input = "fn run(id: u32, size: usize) {}"
args = "skip(id, size)"
forward = true
reads = ["parameter id", "parameter size"]
notes = ["skip skip"]
```

`forward = true` checks that the expander keeps the written item. It is the test for
both `keep` and `keep { … }`. In the second form, use `contains` for the extra
items. The original function is absent from the generated text in both cases.
Use `forward = false` to check that the expander requests replacement or removal.
Omitting `forward` skips this check. A check for missing text alone cannot
distinguish `keep` from `remove`. The [Announce cases](../expanders/an/announce-macros/0.3.1/test_cases.toml)
exercise different outcomes on the same export.

| Field | What it checks |
| --- | --- |
| `contains`, `excludes` | Substrings of the generated Rust after whitespace is removed. Write the expected strings without spaces. |
| `reads` | The ordered list of read kinds and caller spellings. For string paths the kinds are `module`, `type_path` and `value`. |
| `notes` | The ordered list of description names and written tokens. In `"skip skip"` the description and token have the same spelling. |
| `miss = true` | No arm matches. The case ends here. |
| `unknown = true` | An arm matched with `unknown`. Reads and notes are still checked. |
| `opaque = true` | The result is an opaque type. Text checks apply to that type. |

Omitted `reads` and `notes` each mean an empty list. A function-like case defaults
to `position = "expression"`. Use `"items"`, `"statements"`, `"type"` or `"pattern"`
for other positions. Derives and attributes default to `"items"`.

Use [editor cases](#test-editor-behavior) to check the result after several attributes
run, or to verify where an input reference resolves. The token checker exercises
one invocation at a time.

For behavior of the real macro, use a Cargo caller with locked dependencies under
[upstream/](../upstream/), with the same relative path as the bundle under `expanders/`. If a
bundle provides only editor-specific behavior, give its `test_cases.toml` an `editor_only_reason`.

## Run the tests

From the registry root, use Python 3.11 or later. The first command checks the bundle.
The second builds the native caller. Review and isolate the caller before running it
as described in the [write-expander skill](../.agents/skills/write-expander/SKILL.md).

```sh
python3 tools/check.py expanders/th/thiserror-impl/1.0.40
python3 tools/verify.py --bundles th/thiserror-impl/1.0.40
```

`tools/check.py` validates the directory layout and version sequence for the whole registry.
With bundle paths, it runs only the selected bundles' expander tests. Omit the paths to run
every case. If you are developing the language locally, pass
`--rust-glancer /path/to/rust-glancer` to `tools/check.py` to use your build.

`python3 tools/verify.py --all` checks all the recorded Cargo callers.
`python3 tools/verify.py --latest --bundles th/thiserror-impl/1.0.40` tries newer dependencies in a temporary
copy.

## Test editor behavior

Add `editor_cases.toml` to a bundle when an editor query checks something the token tests
cannot show. Good cases include navigation from a macro argument, hover on a field rewritten
by an attribute, and completion while the user is typing inside a macro call.

Editor tests are heavier than token tests because Rust Glancer indexes a Cargo workspace for
each bundle tested. That is a cost per crate, and per release bundle when a crate has more than
one suite. The queries share the indexed workspace and are usually quick. Add editor tests
primarily for Tier 1 crates. A focused case for another crate can also be useful when it
reproduces a distinct editor regression. [Coverage tiers](tiers.md)

The runner indexes a temporary copy of the bundle's locked Cargo caller under `upstream/`.
It checks which bundle Rust Glancer selected, then sends all queries for the caller over the
same LSP session. It uses Cargo metadata to load the caller and leaves build diagnostics
disabled. The native procedural macros do not run.

### Run editor tests for one crate

From the registry root, pass `--package` with the name of the crate that defines the macro.
For `tracing::instrument`, that is `tracing-attributes`. Use a Rust Glancer checkout and a binary
built from it.

```sh
rust_glancer=/path/to/rust-glancer
python3 tools/lsp_smoke.py --engine "$rust_glancer" "$rust_glancer/target/debug/rust-glancer" \
  --package tracing-attributes
```

This runs every release bundle for `tracing-attributes` that has editor cases. To run a single
release bundle, use `--bundles expanders/tr/tracing-attributes/0.1.31` in place of `--package`.
Omit the selector to run every editor suite in the registry. The runner reports how long each
workspace took to become ready for queries.

### Add an editor case

Put `editor_cases.toml` next to `bundle.toml`. Write queries against the matching Cargo caller
under `upstream/`. Use the public spelling of the macro that a caller would use.

```toml
exports = ["instrument"]

[[case]]
name = "Skip entry goes to the parameter declaration"
kind = "definition"
marker = "skip(request)"
delta = 6
target_marker = "request: &Request"
```

The top-level `exports` list names the macro exports the suite depends on. The runner requires
the checkout to supply those exports. The top-level `file` defaults to `lib.rs` and applies
to all cases. Optional `append` text is added only to the editor buffer. Use it for incomplete
code that would make the caller invalid on disk.

Each `[[case]]` has a `name`, a `kind`, and a unique source `marker`. Set `delta` to move the
cursor from the start of the marker. In the Tracing case, `6` places the cursor inside
`request`. The default is zero. The query kind determines the expectation.

| Kind | Expectation |
| --- | --- |
| `hover` | `contains` matches a signature or a short documentation fragment. `absent = true` expects no hover. |
| `definition` | `target_marker` starts at the expected destination. Use `target_delta` to move within that marker, or `target_file` to name a different file in the caller. |
| `completion` | `label` is the expected item. Set `trigger` when reproducing a trigger character such as `.`. |

See the [Tracing suite](../expanders/tr/tracing-attributes/0.1.31/editor_cases.toml) for cases
covering arguments and the function body, and the [SQLx suite](../expanders/sq/sqlx-macros/0.8.6/editor_cases.toml)
for completion in an unsaved buffer.

## Existing bundles

| Bundle | Behavior covered by the test cases |
| --- | --- |
| derive_more-impl | Named, tuple and unit constructors, selected enum conversions, Debug and Display signatures on nongeneric types |
| thiserror-impl | Single-source conversions, including `Option` and the difference between `from` and `source` |
| ajika_macros | Keyed input handles, getters, setters, and interned ID methods |
| tracing-attributes | Written functions and methods, skip lists, explicit field expressions, and option help |
| serde_derive | Module references in field-level `with` options and predicates in `bound` strings |
| clap_derive | Rust expressions in `value_parser` |
| futures-macro | Join tuple types and fallible join input expressions |
| sqlx-macros | Row types and bind expressions from SQLx query wrappers |
