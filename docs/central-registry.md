# Update the central registry

Rust Glancer embeds a snapshot from this repository. The registry revision and the checksum in
the Rust Glancer checkout identify the exact snapshot shipped with the binary.

## Generate a registry snapshot

After [writing and testing the changed expanders](expanders.md), use a clean checkout of the
registry commit you want to ship. Run the full check and pack the snapshot from the registry root
with Python 3.11 or later and a Rust Glancer binary that supports the registry format and rule
language. The check validates the directory layout and requires adjacent version ranges, with
the newest bundle open-ended.

```sh
python3 tools/check.py --pack registry.rgpack
```

After the checks pass, Rust Glancer writes `registry.rgpack` and prints its SHA-256.

## Update the Rust Glancer checkout

1. Copy the generated `registry.rgpack` into `crates/engine/proc-macro-expander/central/` in the
   Rust Glancer checkout.
2. In that directory's `registry.lock`, set `revision` to the registry commit and `sha256` to
   the checksum printed by the pack command.
3. Build Rust Glancer. The expander crate verifies the checksum before embedding the rules.
   Commit the snapshot and lockfile together in the Rust Glancer checkout.
