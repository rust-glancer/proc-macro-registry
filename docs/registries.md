# Create and use a registry

Rust Glancer ships a snapshot of the central registry for offline use. A workspace can also use
a checkout of the central registry, a private registry, or individual bundles.

## Create a registry

Put an `index.toml` at the registry root. Its `[packages]` table maps each defining Cargo package
to one or more bundle directories. Paths in the index are relative to the registry root.

```toml
format = 1

[packages]
my_macros = ["expanders/my_macros"]
```

Each listed directory contains a `bundle.toml` and the `.rge` rules it names. The package in
`[applies]` must match the package that indexes the bundle. For the manifest layout and test
files, see [Write and test an expander](expanders.md).

From the registry root, run `rust-glancer registry check` to validate the bundles and run their
expander tests. To distribute the registry as one file, run `rust-glancer registry pack . registry.rgpack`.
Packing validates the bundles and writes the index, manifests, and rules into the snapshot.

## Configure a workspace or editor

Shared settings go under `[proc-macros]` in `.rust-glancer/config.toml` at the Cargo workspace root.
In VS Code the setting is `rust-glancer.procMacros`. Other LSP clients can use
`initializationOptions.procMacros`. [Rust Glancer configuration](https://rust-glancer.github.io/docs/usage/CONFIGURE.html)

- `bundles` lists directories containing `bundle.toml`. A workspace can use a single bundle directly.
- `registries` lists directories containing `index.toml` or local `.rgpack` files.
- `disable` lists exports to skip across all sources. Each entry has `package`, `source`, `version`,
  `kind`, and `export` fields. In TOML, entries can be written as `[[proc-macros.disable]]` tables.
  Editor settings use objects in the `disable` list.

Relative paths in these settings use the Cargo workspace root. Each list supplied by the editor
replaces the corresponding shared list. An omitted list inherits the shared value, and `[]` clears
that list.

Rust Glancer checks direct bundles first, then configured registries in list order, then the
bundled registry. Reindex the workspace after changes to the shared file or local expander
sources. Restart the language server after changing editor settings.

Use a Rust Glancer binary that supports the registry format and rule language. An incompatible
registry can prevent indexing. If a problem is limited to an individual rule whose bundle
metadata can still be read, disable that export and reindex.
